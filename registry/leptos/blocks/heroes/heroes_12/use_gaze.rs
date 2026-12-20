use std::cell::RefCell;
use std::rc::Rc;

use leptos::ev;
use leptos::prelude::*;
use leptos::svg;
use leptos::wasm_bindgen::closure::Closure;
use leptos::wasm_bindgen::{JsCast, JsValue};
use leptos::web_sys::js_sys::{Array, Function, Object, Reflect};
use leptos::web_sys::{Event, PointerEvent, SvgElement};
use ndekoui_leptos::effect::{Timer, start_interval, start_timeout};

use super::data::{GLANCES, Gaze};

/// How far the eyes travel from the middle, in the units of the drawing:
/// about three pixels on screen.
const MAX_SHIFT: f64 = 2.0;

/// A pointer this far from the face makes the eyes look as far as they go.
const FULL_LOOK_PX: f64 = 220.0;

const GLANCE_EVERY_MS: u64 = 1900;

const BLINK_GAPS_MS: [u64; 4] = [3200, 2400, 4200, 2900];

const BLINK_MS: f64 = 160.0;

const BLINK_SCALES: [&str; 3] = ["scaleY(1)", "scaleY(0.1)", "scaleY(1)"];

const CENTRE: Gaze = Gaze { x: 0.0, y: 0.0 };

const POINTER_LEAVE: &str = "pointerleave";

const EYES: &str = "[data-eye]";

fn gaze_toward(dx: f64, dy: f64) -> Gaze {
    let distance = dx.hypot(dy);
    // A length is never below zero: this is the pointer on the centre.
    if distance <= 0.0 {
        return CENTRE;
    }
    let share = distance / FULL_LOOK_PX;
    let strength = share.min(1.0);
    let unit_x = dx / distance;
    let unit_y = dy / distance;
    let x = unit_x * strength;
    let y = unit_y * strength;
    Gaze { x, y }
}

/// Writes the look to the drawing's two custom properties.
fn look(face: &SvgElement, gaze: Gaze) {
    let shift_x = gaze.x * MAX_SHIFT;
    let shift_y = gaze.y * MAX_SHIFT;
    let value_x = shift_x.to_string();
    let value_y = shift_y.to_string();
    let style = face.style();
    let _ = style.set_property("--gaze-x", &value_x);
    let _ = style.set_property("--gaze-y", &value_y);
}

fn set_value(object: &Object, name: &str, value: &JsValue) {
    let key = JsValue::from_str(name);
    let _ = Reflect::set(object, &key, value);
}

/// Squeezes one eye shut and open again through the page's animation
/// engine.
fn blink(eye: &JsValue) {
    let keyframes = Array::new();
    for scale in BLINK_SCALES {
        let keyframe = Object::new();
        let transform = JsValue::from_str(scale);
        set_value(&keyframe, "transform", &transform);
        keyframes.push(&keyframe);
    }
    let options = Object::new();
    let duration = JsValue::from_f64(BLINK_MS);
    set_value(&options, "duration", &duration);
    let key = JsValue::from_str("animate");
    let Ok(found) = Reflect::get(eye, &key) else {
        return;
    };
    let Ok(animate) = found.dyn_into::<Function>() else {
        return;
    };
    let _ = animate.call2(eye, &keyframes, &options);
}

fn close_eyes(face: &SvgElement) {
    let Ok(eyes) = face.query_selector_all(EYES) else {
        return;
    };
    for position in 0..eyes.length() {
        let Some(eye) = eyes.get(position) else {
            continue;
        };
        blink(&eye);
    }
}

/// What the eyes follow while the face is active.
struct Gazing {
    face: SvgElement,
    is_following: bool,
    pointer_x: f64,
    pointer_y: f64,
    frame: Option<AnimationFrameRequestHandle>,
    glance_index: usize,
    blink_index: usize,
    blink_timer: Option<Timer>,
}

type SharedGazing = Rc<RefCell<Gazing>>;

fn follow_pointer(gazing: &SharedGazing) {
    let mut state = gazing.borrow_mut();
    state.frame = None;
    let box_rect = state.face.get_bounding_client_rect();
    let half_width = box_rect.width() / 2.0;
    let half_height = box_rect.height() / 2.0;
    let centre_x = box_rect.left() + half_width;
    let centre_y = box_rect.top() + half_height;
    let dx = state.pointer_x - centre_x;
    let dy = state.pointer_y - centre_y;
    let gaze = gaze_toward(dx, dy);
    look(&state.face, gaze);
}

fn pointer_moved(gazing: &SharedGazing, event: &PointerEvent) {
    let mut state = gazing.borrow_mut();
    state.is_following = true;
    state.pointer_x = f64::from(event.client_x());
    state.pointer_y = f64::from(event.client_y());
    let is_read_coming = state.frame.is_some();
    if is_read_coming {
        return;
    }
    let reader = gazing.clone();
    let requested = request_animation_frame_with_handle(move || follow_pointer(&reader));
    state.frame = requested.ok();
}

fn pointer_left(gazing: &SharedGazing) {
    let mut state = gazing.borrow_mut();
    state.is_following = false;
    look(&state.face, CENTRE);
}

/// Looks at the next place of the round, unless a pointer leads the eyes.
fn glance(gazing: &SharedGazing) {
    let mut state = gazing.borrow_mut();
    if state.is_following {
        return;
    }
    let position = state.glance_index % GLANCES.len();
    look(&state.face, GLANCES[position]);
    state.glance_index += 1;
}

fn blink_sometimes(gazing: &SharedGazing) {
    let mut state = gazing.borrow_mut();
    let position = state.blink_index % BLINK_GAPS_MS.len();
    let gap = BLINK_GAPS_MS[position];
    state.blink_index += 1;
    let next = gazing.clone();
    let timer = start_timeout(move || blink_and_wait(&next), gap);
    state.blink_timer = Some(timer);
}

fn blink_and_wait(gazing: &SharedGazing) {
    let state = gazing.borrow();
    close_eyes(&state.face);
    drop(state);
    blink_sometimes(gazing);
}

/// The listeners and timers of an active face. Dropping it ends them and
/// brings the eyes back to the middle.
struct GazeWatch {
    gazing: SharedGazing,
    on_move: Option<WindowListenerHandle>,
    on_leave: Closure<dyn Fn(Event)>,
    glance_timer: Timer,
}

impl GazeWatch {
    fn start(face: SvgElement) -> Self {
        let gazing = Gazing {
            face,
            is_following: false,
            pointer_x: 0.0,
            pointer_y: 0.0,
            frame: None,
            glance_index: 0,
            blink_index: 0,
            blink_timer: None,
        };
        let gazing = Rc::new(RefCell::new(gazing));
        let moved = gazing.clone();
        let on_move = window_event_listener(ev::pointermove, move |event| {
            pointer_moved(&moved, &event);
        });
        let left = gazing.clone();
        let on_leave = Closure::<dyn Fn(Event)>::new(move |_event: Event| {
            pointer_left(&left);
        });
        let root = document().document_element();
        if let Some(root) = &root {
            let callback = on_leave.as_ref().unchecked_ref();
            let _ = root.add_event_listener_with_callback(POINTER_LEAVE, callback);
        }
        let glancing = gazing.clone();
        let glance_timer = start_interval(move || glance(&glancing), GLANCE_EVERY_MS);
        blink_sometimes(&gazing);
        Self {
            gazing,
            on_move: Some(on_move),
            on_leave,
            glance_timer,
        }
    }
}

impl Drop for GazeWatch {
    fn drop(&mut self) {
        let on_move = self.on_move.take();
        if let Some(on_move) = on_move {
            on_move.remove();
        }
        let root = document().document_element();
        if let Some(root) = &root {
            let callback = self.on_leave.as_ref().unchecked_ref();
            let _ = root.remove_event_listener_with_callback(POINTER_LEAVE, callback);
        }
        self.glance_timer.clear();
        let mut state = self.gazing.borrow_mut();
        let frame = state.frame.take();
        if let Some(frame) = frame {
            frame.cancel();
        }
        let blink_timer = state.blink_timer.take();
        if let Some(blink_timer) = blink_timer {
            blink_timer.clear();
        }
        look(&state.face, CENTRE);
    }
}

/// Turns the eyes of the drawing toward the pointer while `is_active`
/// holds. With no pointer they glance about on their own, and they blink
/// now and then. The look is written to two custom properties of the
/// drawing, never through a signal, so a moving pointer renders nothing.
pub fn use_gaze(face: NodeRef<svg::Svg>, is_active: Signal<bool>) {
    let watch = StoredValue::new_local(None::<GazeWatch>);
    // Effects run after mount, and never on the server.
    Effect::new(move |_| {
        let should_gaze = is_active.get();
        let loaded = face.get();
        // Setting a new value drops the last watch, which stops it.
        watch.set_value(None);
        if !should_gaze {
            return;
        }
        let Some(element) = loaded else {
            return;
        };
        let started = GazeWatch::start(element);
        watch.set_value(Some(started));
    });
    on_cleanup(move || {
        let stopped = watch.try_update_value(Option::take);
        drop(stopped);
    });
}
