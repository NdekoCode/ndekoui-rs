use std::cell::RefCell;
use std::rc::{Rc, Weak};

use leptos::prelude::{AnimationFrameRequestHandle, request_animation_frame_with_handle};
use leptos::wasm_bindgen::JsCast;
use leptos::wasm_bindgen::closure::Closure;
use leptos::web_sys::{
    AddEventListenerOptions, Element, HtmlCanvasElement, PointerEvent, ResizeObserver,
};

use crate::components::background::parts::frame_loop::clock_now;
use crate::components::illustration::parts::canvas::{ThemeWatch, watch_theme};

use super::glyph_paint::{Lens, REST_ALPHA, RIPPLE_MS, Ripple, Surface};
use super::session::Point;

const POINTER_EASE_S: f64 = 0.12;

const DEMO_EASE_S: f64 = 0.38;

const FADE_EASE_S: f64 = 0.25;

/// A frame that comes late, after a hidden tab, moves the lens no further
/// than this long would.
const MAX_STEP_S: f64 = 0.05;

const REST_PX: f64 = 0.4;

/// A press on one of these is a press on the interface, not on the empty
/// field behind it.
const SOLID: &str = "[data-solid], button, a, input, textarea, select, label";

type Shared = Rc<RefCell<FieldState>>;

type Handler = fn(&mut FieldState, &PointerEvent);

struct FieldState {
    me: Weak<RefCell<FieldState>>,
    surface: Surface,
    lens: Lens,
    target: Lens,
    ease_seconds: f64,
    demo: Option<Point>,
    has_pointer: bool,
    is_live: bool,
    ripples: Vec<Ripple>,
    frame: Option<AnimationFrameRequestHandle>,
    last_tick: f64,
}

/// How much of the way left is covered in `seconds`: the same glide
/// whatever the frame rate.
fn share_of(seconds: f64, ease_seconds: f64) -> f64 {
    let ratio = seconds / ease_seconds;
    let decay = (-ratio).exp();
    1.0 - decay
}

fn towards(from: f64, to: f64, share: f64) -> f64 {
    let gap = to - from;
    let step = gap * share;
    from + step
}

fn is_alive(ripple: &Ripple, now: f64) -> bool {
    let age = now - ripple.started_at;
    age < RIPPLE_MS
}

fn is_on_empty_space(event: &PointerEvent) -> bool {
    let target = event.target();
    let element = target.and_then(|target| target.dyn_into::<Element>().ok());
    let Some(element) = element else {
        return false;
    };
    let solid = element.closest(SOLID).ok().flatten();
    solid.is_none()
}

fn tick_of(me: &Weak<RefCell<FieldState>>) {
    let Some(shared) = me.upgrade() else {
        return;
    };
    let now = clock_now();
    shared.borrow_mut().tick(now);
}

impl FieldState {
    fn draw(&mut self) {
        let now = clock_now();
        let lens = self.lens;
        self.surface.paint(lens, &self.ripples, now);
    }

    /// The still frame: the lens where it is aimed, no ripple. It is what
    /// shows at rest and under reduced motion.
    fn settle(&mut self) {
        self.lens = self.target;
        self.ripples.clear();
        self.draw();
    }

    fn is_at_rest(&self) -> bool {
        let offset_x = self.target.x - self.lens.x;
        let offset_y = self.target.y - self.lens.y;
        let distance = offset_x.hypot(offset_y);
        let alpha_gap = (self.target.alpha - self.lens.alpha).abs();
        let is_still = distance < REST_PX;
        let is_faded = alpha_gap < REST_ALPHA;
        let is_settled = is_still && is_faded;
        is_settled && self.ripples.is_empty()
    }

    fn glide(&mut self, seconds: f64) {
        let movement = share_of(seconds, self.ease_seconds);
        let fade = share_of(seconds, FADE_EASE_S);
        self.lens.x = towards(self.lens.x, self.target.x, movement);
        self.lens.y = towards(self.lens.y, self.target.y, movement);
        self.lens.alpha = towards(self.lens.alpha, self.target.alpha, fade);
    }

    /// Frames are asked for only while something moves. Once the lens has
    /// arrived and no ripple is left, the loop ends.
    fn tick(&mut self, now: f64) {
        self.frame = None;
        let since_last = now - self.last_tick;
        let elapsed = since_last / 1000.0;
        let seconds = elapsed.min(MAX_STEP_S);
        self.last_tick = now;
        self.glide(seconds);
        self.ripples.retain(|ripple| is_alive(ripple, now));
        if self.is_at_rest() {
            self.settle();
            return;
        }
        let lens = self.lens;
        self.surface.paint(lens, &self.ripples, now);
        self.ask_for_frame();
    }

    fn ask_for_frame(&mut self) {
        let me = self.me.clone();
        let requested = request_animation_frame_with_handle(move || tick_of(&me));
        self.frame = requested.ok();
    }

    fn cancel_frame(&mut self) {
        let Some(frame) = self.frame.take() else {
            return;
        };
        frame.cancel();
    }

    fn wake(&mut self) {
        let is_asleep = self.frame.is_none();
        if !self.is_live || !is_asleep {
            return;
        }
        self.last_tick = clock_now();
        self.ask_for_frame();
    }

    /// A lens that was away fades in where it is aimed: it does not glide
    /// in from where it left.
    fn aim_at(&mut self, x: f64, y: f64, ease_seconds: f64) {
        let was_away = self.lens.alpha <= REST_ALPHA;
        self.target = Lens { x, y, alpha: 1.0 };
        self.ease_seconds = ease_seconds;
        if was_away {
            self.lens.x = x;
            self.lens.y = y;
        }
    }

    /// Without a pointer on the field the lens goes where the
    /// demonstration holds it, or away.
    fn aim_at_demo(&mut self) {
        let Some(demo) = self.demo else {
            self.target.alpha = 0.0;
            return;
        };
        let x = demo.x * self.surface.width;
        let y = demo.y * self.surface.height;
        self.aim_at(x, y, DEMO_EASE_S);
    }

    fn place_of(&self, event: &PointerEvent) -> Point {
        let rect = self.surface.canvas().get_bounding_client_rect();
        let client_x = f64::from(event.client_x());
        let client_y = f64::from(event.client_y());
        let x = client_x - rect.left();
        let y = client_y - rect.top();
        Point { x, y }
    }

    fn follow_pointer(&mut self, event: &PointerEvent) {
        if !self.is_live {
            return;
        }
        let place = self.place_of(event);
        self.has_pointer = true;
        self.aim_at(place.x, place.y, POINTER_EASE_S);
        self.wake();
    }

    fn release_pointer(&mut self) {
        self.has_pointer = false;
        if !self.is_live {
            return;
        }
        self.aim_at_demo();
        self.wake();
    }

    fn start_ripple(&mut self, x: f64, y: f64) {
        let started_at = clock_now();
        self.ripples.push(Ripple { x, y, started_at });
        self.wake();
    }

    fn press_field(&mut self, event: &PointerEvent) {
        if !self.is_live {
            return;
        }
        self.follow_pointer(event);
        if !is_on_empty_space(event) {
            return;
        }
        let place = self.place_of(event);
        self.start_ripple(place.x, place.y);
    }

    /// A new theme: the glyphs take the new colour and the frame is drawn
    /// again as it stands.
    fn reink(&mut self) {
        self.surface.ink_glyphs();
        self.draw();
    }

    /// A new size: the field is measured again and drawn where it stands,
    /// without a glide.
    fn refit(&mut self) {
        self.surface.measure();
        if !self.has_pointer {
            self.aim_at_demo();
        }
        self.settle();
    }

    fn set_live(&mut self, is_live: bool) {
        self.is_live = is_live;
        if is_live {
            self.wake();
            return;
        }
        self.cancel_frame();
        self.settle();
    }

    fn aim_demo(&mut self, point: Option<Point>) {
        self.demo = point;
        if self.has_pointer {
            return;
        }
        self.aim_at_demo();
        if !self.is_live {
            self.settle();
            return;
        }
        self.wake();
    }

    fn ripple_demo(&mut self) {
        if !self.is_live {
            return;
        }
        let x = self.target.x;
        let y = self.target.y;
        self.start_ripple(x, y);
    }
}

/// One passive listener on the host, removed when it is dropped.
struct HostListener {
    host: Element,
    kind: &'static str,
    handler: Closure<dyn FnMut(PointerEvent)>,
}

impl Drop for HostListener {
    fn drop(&mut self) {
        let function = self.handler.as_ref().unchecked_ref();
        let _ = self
            .host
            .remove_event_listener_with_callback(self.kind, function);
    }
}

fn listen(host: &Element, kind: &'static str, state: &Shared, on_event: Handler) -> HostListener {
    let weak = Rc::downgrade(state);
    let handler = Closure::<dyn FnMut(PointerEvent)>::new(move |event: PointerEvent| {
        let Some(shared) = weak.upgrade() else {
            return;
        };
        let mut field = shared.borrow_mut();
        on_event(&mut field, &event);
    });
    let options = AddEventListenerOptions::new();
    options.set_passive(true);
    let function = handler.as_ref().unchecked_ref();
    let _ = host
        .add_event_listener_with_callback_and_add_event_listener_options(kind, function, &options);
    HostListener {
        host: host.clone(),
        kind,
        handler,
    }
}

/// The size of the canvas, watched until it is dropped.
struct SizeWatch {
    observer: ResizeObserver,
    _on_size: Closure<dyn FnMut()>,
}

impl Drop for SizeWatch {
    fn drop(&mut self) {
        self.observer.disconnect();
    }
}

fn watch_size(canvas: &HtmlCanvasElement, state: &Shared) -> Option<SizeWatch> {
    let weak = Rc::downgrade(state);
    let on_size = Closure::<dyn FnMut()>::new(move || {
        let Some(shared) = weak.upgrade() else {
            return;
        };
        shared.borrow_mut().refit();
    });
    let handler = on_size.as_ref().unchecked_ref();
    let observer = ResizeObserver::new(handler).ok()?;
    observer.observe(canvas);
    Some(SizeWatch {
        observer,
        _on_size: on_size,
    })
}

/// One canvas behind the content of its host. The lens follows the pointer
/// over the host, a press on empty space sends a ripple, and nothing is
/// drawn while nothing moves. Dropping it stops all of it.
pub struct GlyphFieldEngine {
    state: Shared,
    _size: Option<SizeWatch>,
    _theme: Option<ThemeWatch>,
    _listeners: [HostListener; 3],
}

impl GlyphFieldEngine {
    pub fn aim_demo(&self, point: Option<Point>) {
        self.state.borrow_mut().aim_demo(point);
    }

    pub fn ripple_demo(&self) {
        self.state.borrow_mut().ripple_demo();
    }

    pub fn set_live(&self, is_live: bool) {
        self.state.borrow_mut().set_live(is_live);
    }
}

impl Drop for GlyphFieldEngine {
    fn drop(&mut self) {
        self.state.borrow_mut().cancel_frame();
    }
}

fn field_of(me: &Weak<RefCell<FieldState>>, surface: Surface) -> RefCell<FieldState> {
    let field = FieldState {
        me: me.clone(),
        surface,
        lens: Lens::default(),
        target: Lens::default(),
        ease_seconds: DEMO_EASE_S,
        demo: None,
        has_pointer: false,
        is_live: false,
        ripples: Vec::new(),
        frame: None,
        last_tick: 0.0,
    };
    RefCell::new(field)
}

pub fn create_glyph_field(canvas: HtmlCanvasElement, host: Element) -> Option<GlyphFieldEngine> {
    let observed = canvas.clone();
    // The glyphs are inked before anything can ask for a frame.
    let surface = Surface::of(canvas)?;
    let state: Shared = Rc::new_cyclic(|me| field_of(me, surface));
    let size = watch_size(&observed, &state);
    let themed = Rc::downgrade(&state);
    let theme = watch_theme(move || {
        let Some(shared) = themed.upgrade() else {
            return;
        };
        shared.borrow_mut().reink();
    });
    let on_move: Handler = |field, event| field.follow_pointer(event);
    let on_leave: Handler = |field, _event| field.release_pointer();
    let on_press: Handler = |field, event| field.press_field(event);
    let listeners = [
        listen(&host, "pointermove", &state, on_move),
        listen(&host, "pointerleave", &state, on_leave),
        listen(&host, "pointerdown", &state, on_press),
    ];
    Some(GlyphFieldEngine {
        state,
        _size: size,
        _theme: theme,
        _listeners: listeners,
    })
}
