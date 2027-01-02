//! A scene drawn by hand on each frame, as a `canvas` is on the web. It runs while it can be seen.

use gpui::prelude::*;
use gpui::{
    App, Background, Bounds, ContentMask, Corners, Hsla, MouseExitEvent, MouseMoveEvent,
    PathBuilder, Pixels, Point, RenderOnce, Size, Window, canvas, div, fill, point, px, size,
};

use crate::component;
use crate::component::Key;
use crate::look::{Curve, Look, Looked, cn};
use crate::motion::prefers_reduced_motion;
use crate::paint::RadialGradient;
use crate::paint::picture::paint_light;
use crate::state::{CopyValue, Signal, Task, spawn, use_hook, use_signal};
use crate::time::{now_ms, wait_ms};
use crate::visibility::use_document_visible;

/// Thirty frames in a second, less what the screen adds before it shows one.
const FRAME_MS: f64 = 28.0;
const LONGEST_STEP_S: f64 = 0.05;
const MS_PER_SECOND: f64 = 1000.0;

/// When the scene wants its next step. A redraw of the view that comes first gives one too.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Pace {
    /// Not before something happens: the pointer, or a redraw.
    Rest,
    /// After that many milliseconds.
    In(f64),
    /// Thirty times in a second.
    Frame,
    /// On each frame of the screen, for what follows a hand or passes fast.
    Smooth,
}

pub trait Scene: 'static {
    /// The first room, then each change of it, or of the wish for less motion.
    fn fit(&mut self, room: Size<f64>, is_still: bool);

    /// The part of the page that can be seen, from the corner of the scene, on each draw.
    fn seen_through(&mut self, _view: Bounds<f64>) {}

    /// Moves on by `seconds`. `now` is the clock of `now_ms`.
    fn step(&mut self, seconds: f64, now: f64) -> Pace;

    fn paint(&mut self, pen: &mut Pen<'_>);

    /// From the corner of the scene.
    fn pointer_moved(&mut self, _at: Point<f64>) {}

    fn pointer_left(&mut self) {}
}

/// What a scene paints with. Places are in pixels from the corner of the scene.
pub struct Pen<'a> {
    pub window: &'a mut Window,
    pub cx: &'a mut App,
    pub bounds: Bounds<Pixels>,
    /// The text colour around the scene.
    pub ink: Hsla,
}

fn pixels(value: f64) -> Pixels {
    px(value as f32)
}

impl Pen<'_> {
    pub fn at(&self, x: f64, y: f64) -> Point<Pixels> {
        let origin = self.bounds.origin;
        point(origin.x + pixels(x), origin.y + pixels(y))
    }

    /// One pixel of the screen.
    pub fn hairline(&self) -> Pixels {
        px(1.0 / self.window.scale_factor())
    }

    pub fn path(&mut self, path: PathBuilder, color: impl Into<Background>) {
        if let Ok(path) = path.build() {
            self.window.paint_path(path, color);
        }
    }

    pub fn rect(&mut self, corner: Point<f64>, size: Size<f64>, radius: f64, color: Hsla) {
        let bounds = self.box_of(corner, size);
        let rect = fill(bounds, color).corner_radii(pixels(radius));
        self.window.paint_quad(rect);
    }

    /// A soft light that costs the same at any size: it is drawn once, then stretched.
    pub fn light(
        &mut self,
        light: &RadialGradient,
        corner: Point<f64>,
        size: Size<f64>,
        radius: f64,
    ) {
        let bounds = self.box_of(corner, size);
        let corners = Corners::all(pixels(radius));
        paint_light(light, bounds, corners, self.window, self.cx);
    }

    /// For many pieces that never cover one another: they share one place in the drawing order.
    pub fn together(&mut self, paint: impl FnOnce(&mut Pen<'_>)) {
        let bounds = self.bounds;
        let ink = self.ink;
        let cx = &mut *self.cx;
        self.window.paint_layer(|window| {
            let mut pen = Pen {
                window,
                cx,
                bounds,
                ink,
            };
            paint(&mut pen);
        });
    }

    fn box_of(&self, corner: Point<f64>, room: Size<f64>) -> Bounds<Pixels> {
        let origin = self.at(corner.x, corner.y);
        let room = size(pixels(room.width), pixels(room.height));
        Bounds::new(origin, room)
    }
}

/// Adds a whole circle to a path.
pub fn add_circle(path: &mut PathBuilder, center: Point<Pixels>, radius: Pixels) {
    let left = point(center.x - radius, center.y);
    let right = point(center.x + radius, center.y);
    let radii = point(radius, radius);
    path.move_to(left);
    path.arc_to(radii, px(0.0), false, true, right);
    path.arc_to(radii, px(0.0), false, true, left);
    path.close();
}

/// A number that moves to its goal at the pace of a curve.
#[derive(Clone, Copy, Debug)]
pub struct Glide {
    from: f64,
    to: f64,
    started_at: f64,
    ms: f64,
    curve: Curve,
}

impl Glide {
    pub fn resting_at(value: f64) -> Self {
        Self {
            from: value,
            to: value,
            started_at: 0.0,
            ms: 0.0,
            curve: Curve::Linear,
        }
    }

    /// Leaves from where the number is now, even in the middle of a move.
    pub fn aim(&mut self, to: f64, ms: f64, curve: Curve, now: f64) {
        let from = self.at(now);
        *self = Self {
            from,
            to,
            started_at: now,
            ms,
            curve,
        };
    }

    pub fn goal(&self) -> f64 {
        self.to
    }

    pub fn is_moving(&self, now: f64) -> bool {
        let elapsed = now - self.started_at;
        elapsed < self.ms
    }

    pub fn at(&self, now: f64) -> f64 {
        if !self.is_moving(now) {
            return self.to;
        }
        let elapsed = now - self.started_at;
        let progress = elapsed / self.ms;
        let share = self.curve.ease(progress as f32);
        let gap = self.to - self.from;
        self.from + gap * f64::from(share)
    }
}

#[derive(Clone, Copy, Default)]
struct Clock {
    room: Option<Size<f64>>,
    is_still: bool,
    last_step_at: Option<f64>,
    is_smooth: bool,
    is_pointed_at: bool,
    waiting: Option<Task>,
}

struct Run<S: 'static> {
    scene: CopyValue<S>,
    clock: CopyValue<Clock>,
    beat: Signal<u32>,
    is_still: bool,
    is_window_seen: bool,
    is_interactive: bool,
    is_window_wide: bool,
}

impl<S> Clone for Run<S> {
    fn clone(&self) -> Self {
        *self
    }
}

impl<S> Copy for Run<S> {}

fn view_from(scene: Bounds<Pixels>, view: Bounds<Pixels>) -> Bounds<f64> {
    let corner = view.origin - scene.origin;
    let corner = point(f64::from(corner.x), f64::from(corner.y));
    let width = f64::from(view.size.width);
    let height = f64::from(view.size.height);
    Bounds::new(corner, size(width, height))
}

impl<S: Scene> Run<S> {
    fn redraw(self) {
        self.beat.with_mut(|beat| *beat = beat.wrapping_add(1));
    }

    fn fit(self, room: Size<f64>) {
        let clock = self.clock.get();
        let is_same_room = clock.room == Some(room);
        let is_same_wish = clock.is_still == self.is_still;
        if is_same_room && is_same_wish {
            return;
        }
        self.scene.with_mut(|scene| scene.fit(room, self.is_still));
        self.clock.with_mut(|clock| {
            clock.room = Some(room);
            clock.is_still = self.is_still;
        });
    }

    fn stop_waiting(self) {
        let waiting = self.clock.with_mut(|clock| clock.waiting.take());
        if let Some(waiting) = waiting {
            waiting.cancel();
        }
    }

    fn redraw_in(self, delay_ms: f64) {
        self.stop_waiting();
        let waiting = spawn(async move {
            wait_ms(delay_ms.ceil() as u64).await;
            self.redraw();
        });
        self.clock.with_mut(|clock| clock.waiting = Some(waiting));
    }

    fn advance(self, bounds: Bounds<Pixels>, window: &mut Window) {
        if bounds.is_empty() {
            return;
        }
        let width = f64::from(bounds.size.width);
        let height = f64::from(bounds.size.height);
        self.fit(size(width, height));
        let is_on_screen = window.content_mask().bounds.intersects(&bounds);
        let is_seen = is_on_screen && self.is_window_seen;
        if !is_seen {
            self.stop_waiting();
            self.clock.with_mut(|clock| clock.last_step_at = None);
            return;
        }
        let view = view_from(bounds, window.content_mask().bounds);
        self.scene.with_mut(|scene| scene.seen_through(view));
        let clock = self.clock.get();
        let now = now_ms();
        let elapsed = clock.last_step_at.map_or(FRAME_MS, |last| now - last);
        let left = FRAME_MS - elapsed;
        let is_early = left > 0.0 && !clock.is_smooth;
        if is_early {
            self.redraw_in(left);
            return;
        }
        let seconds = (elapsed / MS_PER_SECOND).clamp(0.0, LONGEST_STEP_S);
        let pace = self.scene.with_mut(|scene| scene.step(seconds, now));
        self.clock.with_mut(|clock| {
            clock.last_step_at = Some(now);
            clock.is_smooth = pace == Pace::Smooth;
        });
        match pace {
            Pace::Rest => self.stop_waiting(),
            Pace::In(delay_ms) => self.redraw_in(delay_ms.max(FRAME_MS)),
            Pace::Frame => self.redraw_in(FRAME_MS),
            Pace::Smooth => {
                self.stop_waiting();
                window.request_animation_frame();
            }
        }
    }

    fn point_at(self, place: Option<Point<f64>>) {
        let was_pointed_at = self.clock.peek().is_pointed_at;
        let has_news = place.is_some() || was_pointed_at;
        if !has_news {
            return;
        }
        self.clock
            .with_mut(|clock| clock.is_pointed_at = place.is_some());
        self.scene.with_mut(|scene| match place {
            Some(place) => scene.pointer_moved(place),
            None => scene.pointer_left(),
        });
        self.redraw();
    }

    fn listen(self, bounds: Bounds<Pixels>, window: &mut Window) {
        window.on_mouse_event(move |event: &MouseMoveEvent, phase, _, _| {
            if !phase.capture() {
                return;
            }
            let place = event.position - bounds.origin;
            let place = point(f64::from(place.x), f64::from(place.y));
            let is_over = bounds.contains(&event.position);
            let is_inside = is_over || self.is_window_wide;
            self.point_at(is_inside.then_some(place));
        });
        window.on_mouse_event(move |_: &MouseExitEvent, phase, _, _| {
            if phase.capture() {
                self.point_at(None);
            }
        });
    }

    fn paint(self, bounds: Bounds<Pixels>, window: &mut Window, cx: &mut App) {
        if bounds.is_empty() {
            return;
        }
        let follows_pointer = self.is_interactive && !self.is_still;
        if follows_pointer {
            self.listen(bounds, window);
        }
        let ink = window.text_style().color;
        let mask = Some(ContentMask { bounds });
        window.with_content_mask(mask, |window| {
            let mut pen = Pen {
                window,
                cx,
                bounds,
                ink,
            };
            self.scene.with_mut(|scene| scene.paint(&mut pen));
        });
    }
}

/// Covers the element around, and lets every press through. The scene is kept by its owner, with
/// `use_hook(window, cx, || CopyValue::new(..))`: a redraw follows what the owner tells it.
pub struct Stage<S: 'static> {
    key: Key,
    scene: CopyValue<S>,
    is_interactive: bool,
    is_window_wide: bool,
    look: Look,
}

component!([S: Scene] Stage<S>);

impl<S: Scene> Stage<S> {
    #[track_caller]
    pub fn new(scene: CopyValue<S>) -> Self {
        Self {
            key: Key::here(),
            scene,
            is_interactive: false,
            is_window_wide: false,
            look: Look::new(),
        }
    }

    /// The scene follows the pointer.
    pub fn is_interactive(mut self, is_interactive: bool) -> Self {
        self.is_interactive = is_interactive;
        self
    }

    /// The scene follows the pointer over the whole window.
    pub fn follows_window(mut self) -> Self {
        self.is_interactive = true;
        self.is_window_wide = true;
        self
    }

    pub fn look(mut self, look: Look) -> Self {
        self.look = look;
        self
    }
}

impl<S: Scene> RenderOnce for Stage<S> {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let run = Run {
            scene: self.scene,
            clock: use_hook(window, cx, || CopyValue::new(Clock::default())),
            beat: use_signal(window, cx, || 0),
            is_still: prefers_reduced_motion(cx),
            is_window_seen: use_document_visible(window, cx).get(),
            is_interactive: self.is_interactive,
            is_window_wide: self.is_window_wide,
        };
        let drawing = canvas(
            move |bounds, window, _| run.advance(bounds, window),
            move |bounds, (), window, cx| run.paint(bounds, window, cx),
        );
        let place = Look::new().absolute().inset_0().pointer_events_none();
        div()
            .look(cn([place, self.look]))
            .child(drawing.absolute().inset_0().size_full())
    }
}
