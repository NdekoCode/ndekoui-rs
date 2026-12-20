use std::cell::{Cell, RefCell};
use std::f64::consts::TAU;
use std::rc::Rc;

use leptos::ev;
use leptos::html::{Canvas, Div};
use leptos::prelude::*;
use leptos::web_sys::js_sys;
use leptos::web_sys::{Element, HtmlCanvasElement, PointerEvent};

use super::parts::canvas::{Pen, pen_of, token_of, watch_theme};
use super::parts::geometry::radians_of;
use super::parts::use_scene_play::use_scene_play;
use crate::components::core::word_roll::WordRoll;
use crate::components::hooks::use_autoplay::{AutoplayOptions, AutoplayStep, use_autoplay};
use crate::components::lib::demonstration::spoken_unless;
use crate::components::lib::speech_envelope::speech_level_at;
use crate::components::ui::live_region::LiveRegion;
use crate::components::ui::segments::{Segment, Segments};

#[derive(Clone, Copy, Debug, PartialEq)]
enum FaceState {
    Idle,
    Listening,
    Thinking,
    Speaking,
}

const STATES: [FaceState; 4] = [
    FaceState::Idle,
    FaceState::Listening,
    FaceState::Thinking,
    FaceState::Speaking,
];

#[derive(Clone, Copy, Debug, Default)]
struct Weights {
    idle: f64,
    listening: f64,
    thinking: f64,
    speaking: f64,
}

/// Where the eyes look, from -1 to 1 on both axes: left to right, up to
/// down.
#[derive(Clone, Copy, Debug, Default)]
struct Look {
    x: f64,
    y: f64,
}

struct Palette {
    skin: String,
    feature: String,
    ink: String,
}

struct FaceFrame {
    weights: Weights,
    look: Look,
    /// How open the eyes are: 1 open, 0 shut.
    lid: f64,
    level: f64,
    seconds: f64,
}

struct TrailDot {
    x: f64,
    y: f64,
    radius: f64,
}

/// Every measure of the face is a share of the side of its canvas.
const HEAD_WIDTH: f64 = 0.62;

const HEAD_HEIGHT: f64 = 0.58;

const HEAD_RADIUS: f64 = 0.2;

const EYE_WIDTH: f64 = 0.085;

const EYE_HEIGHT: f64 = 0.17;

const EYE_SPREAD: f64 = 0.115;

const EYE_LIFT: f64 = 0.03;

const LOOK_REACH_X: f64 = 0.045;

const LOOK_REACH_Y: f64 = 0.035;

/// The eyes never shut to nothing: a blink leaves a line.
const SHUT_EYE: f64 = 0.1;

const WIDER_WHEN_HEARD: f64 = 0.22;

const TALLER_WHEN_HEARD: f64 = 0.16;

const MOUTH_DROP: f64 = 0.145;

const MOUTH_WIDTH: f64 = 0.11;

const MOUTH_SHUT: f64 = 0.022;

const MOUTH_OPEN: f64 = 0.075;

const LISTENING_TILT_DEG: f64 = -7.0;

const THINKING_TILT_DEG: f64 = 3.0;

const BREATH_HERTZ: f64 = 0.25;

const BREATH_RISE: f64 = 0.008;

/// The thought that leaves the head while it thinks: three dots, each a
/// little further and a little larger.
const TRAIL: [TrailDot; 3] = [
    TrailDot {
        x: 0.3,
        y: -0.3,
        radius: 0.022,
    },
    TrailDot {
        x: 0.365,
        y: -0.37,
        radius: 0.028,
    },
    TrailDot {
        x: 0.43,
        y: -0.425,
        radius: 0.034,
    },
];

const TRAIL_HERTZ: f64 = 0.9;

const TRAIL_LAG: f64 = 0.22;

const THINKING_LOOK: Look = Look { x: 0.8, y: -0.85 };

const CENTRED_LOOK: Look = Look { x: 0.0, y: 0.0 };

/// A pointer this far from the face turns the eyes all the way.
const POINTER_REACH_PX: f64 = 240.0;

const STATE_EASE_S: f64 = 0.22;

const LOOK_EASE_S: f64 = 0.12;

/// A frame that comes late, after a hidden tab, moves the face no further
/// than this long would.
const MAX_STEP_S: f64 = 0.05;

const ATTACK: f64 = 0.45;

const RELEASE: f64 = 0.12;

const BLINK_MS: f64 = 150.0;

const BLINK_MIN_GAP_MS: f64 = 2200.0;

const BLINK_MAX_GAP_MS: f64 = 5200.0;

const VOICE_SEED: f64 = 1.6;

/// The side of the canvas, in pixels.
const FACE_SIZE: f64 = 176.0;

const FACE_STYLE: &str = "width:176px;height:176px";

fn now_of() -> f64 {
    let performance = window().performance();
    performance.map(|clock| clock.now()).unwrap_or_default()
}

fn one_if(is_state: bool) -> f64 {
    if is_state {
        return 1.0;
    }
    0.0
}

fn one_hot_of(state: FaceState) -> Weights {
    Weights {
        idle: one_if(state == FaceState::Idle),
        listening: one_if(state == FaceState::Listening),
        thinking: one_if(state == FaceState::Thinking),
        speaking: one_if(state == FaceState::Speaking),
    }
}

fn palette_of(canvas: &Element) -> Palette {
    Palette {
        skin: token_of(canvas, "--primary"),
        feature: token_of(canvas, "--primary-foreground"),
        ink: token_of(canvas, "--foreground"),
    }
}

fn trace_box(pen: &Pen, left: f64, top: f64, width: f64, height: f64, radius: f64) {
    let right = left + width;
    let bottom = top + height;
    pen.call("beginPath", &[]);
    pen.call("moveTo", &[left + radius, top]);
    pen.call("arcTo", &[right, top, right, bottom, radius]);
    pen.call("arcTo", &[right, bottom, left, bottom, radius]);
    pen.call("arcTo", &[left, bottom, left, top, radius]);
    pen.call("arcTo", &[left, top, right, top, radius]);
    pen.call("closePath", &[]);
}

/// A pill centred on a point: its ends are as round as its short side
/// allows.
fn fill_pill(pen: &Pen, centre_x: f64, centre_y: f64, width: f64, height: f64) {
    let short_side = width.min(height);
    let left = centre_x - width / 2.0;
    let top = centre_y - height / 2.0;
    trace_box(pen, left, top, width, height, short_side / 2.0);
    pen.call("fill", &[]);
}

fn draw_head(pen: &Pen, size: f64, skin: &str) {
    let width = size * HEAD_WIDTH;
    let height = size * HEAD_HEIGHT;
    pen.set_text("fillStyle", skin);
    trace_box(
        pen,
        -width / 2.0,
        -height / 2.0,
        width,
        height,
        size * HEAD_RADIUS,
    );
    pen.call("fill", &[]);
}

fn draw_eyes(pen: &Pen, size: f64, frame: &FaceFrame, feature: &str) {
    let heard = frame.weights.listening * frame.level;
    let lid = frame.lid.max(SHUT_EYE);
    let width = size * EYE_WIDTH * (1.0 + WIDER_WHEN_HEARD * heard);
    let open_height = size * EYE_HEIGHT * (1.0 + TALLER_WHEN_HEARD * heard);
    let height = open_height * lid;
    let look_x = frame.look.x * size * LOOK_REACH_X;
    let look_y = frame.look.y * size * LOOK_REACH_Y;
    let spread = size * EYE_SPREAD;
    let eye_y = look_y - size * EYE_LIFT;
    pen.set_text("fillStyle", feature);
    fill_pill(pen, look_x - spread, eye_y, width, height);
    fill_pill(pen, look_x + spread, eye_y, width, height);
}

fn draw_mouth(pen: &Pen, size: f64, frame: &FaceFrame, feature: &str) {
    let shown = frame.weights.speaking;
    if shown < 0.01 {
        return;
    }
    let opening = MOUTH_SHUT + MOUTH_OPEN * frame.level;
    pen.set_number("globalAlpha", shown);
    pen.set_text("fillStyle", feature);
    fill_pill(
        pen,
        0.0,
        size * MOUTH_DROP,
        size * MOUTH_WIDTH,
        size * opening,
    );
    pen.set_number("globalAlpha", 1.0);
}

/// The dots light one after the other, from the head outwards.
fn draw_trail(pen: &Pen, size: f64, frame: &FaceFrame, ink: &str) {
    let shown = frame.weights.thinking;
    if shown < 0.01 {
        return;
    }
    let centre = size / 2.0;
    pen.set_text("fillStyle", ink);
    for (index, dot) in TRAIL.iter().enumerate() {
        let turns = frame.seconds * TRAIL_HERTZ - index as f64 * TRAIL_LAG;
        let wave = ((turns * TAU).sin() + 1.0) / 2.0;
        let light = 0.18 + wave * 0.42;
        let dot_x = centre + dot.x * size;
        let dot_y = centre + dot.y * size;
        pen.set_number("globalAlpha", shown * light);
        pen.call("beginPath", &[]);
        pen.call("arc", &[dot_x, dot_y, dot.radius * size, 0.0, TAU]);
        pen.call("fill", &[]);
    }
    pen.set_number("globalAlpha", 1.0);
}

fn draw_face(pen: &Pen, size: f64, frame: &FaceFrame, palette: &Palette) {
    let centre = size / 2.0;
    let calm = frame.weights.idle + frame.weights.thinking;
    let breath = (frame.seconds * TAU * BREATH_HERTZ).sin();
    let rise = breath * size * BREATH_RISE * calm;
    let listening_tilt = radians_of(LISTENING_TILT_DEG) * frame.weights.listening;
    let thinking_tilt = radians_of(THINKING_TILT_DEG) * frame.weights.thinking;
    pen.call("clearRect", &[0.0, 0.0, size, size]);
    pen.call("save", &[]);
    pen.call("translate", &[centre, centre + rise]);
    pen.call("rotate", &[listening_tilt + thinking_tilt]);
    draw_head(pen, size, &palette.skin);
    draw_eyes(pen, size, frame, &palette.feature);
    draw_mouth(pen, size, frame, &palette.feature);
    pen.call("restore", &[]);
    draw_trail(pen, size, frame, &palette.ink);
}

fn still_look_of(state: FaceState) -> Look {
    if state == FaceState::Thinking {
        return THINKING_LOOK;
    }
    CENTRED_LOOK
}

/// The frame a face rests on while it does not play: its state at full
/// strength, eyes open, a voice half way.
fn still_frame_of(state: FaceState) -> FaceFrame {
    FaceFrame {
        weights: one_hot_of(state),
        look: still_look_of(state),
        lid: 1.0,
        level: 0.55,
        seconds: 0.0,
    }
}

/// How much of the way left is covered in `seconds`: the same glide
/// whatever the frame rate.
fn share_of(seconds: f64, ease_seconds: f64) -> f64 {
    let decay = (-seconds / ease_seconds).exp();
    1.0 - decay
}

fn towards(from: f64, to: f64, share: f64) -> f64 {
    let gap = to - from;
    from + gap * share
}

fn ease_weights(weights: &mut Weights, target: &Weights, share: f64) {
    weights.idle = towards(weights.idle, target.idle, share);
    weights.listening = towards(weights.listening, target.listening, share);
    weights.thinking = towards(weights.thinking, target.thinking, share);
    weights.speaking = towards(weights.speaking, target.speaking, share);
}

/// A level rises fast and falls slowly, the way a voice is heard.
fn follow_of(current: f64, target: f64) -> f64 {
    let gap = target - current;
    if gap > 0.0 {
        return current + gap * ATTACK;
    }
    current + gap * RELEASE
}

/// A blink shuts the eyes and opens them again in a straight line each
/// way.
fn lid_at(since_blink_ms: f64) -> f64 {
    let is_before = since_blink_ms < 0.0;
    let is_after = since_blink_ms >= BLINK_MS;
    if is_before || is_after {
        return 1.0;
    }
    let half = BLINK_MS / 2.0;
    let from_shut = (since_blink_ms - half).abs();
    from_shut / half
}

fn blink_gap_of() -> f64 {
    let spread = BLINK_MAX_GAP_MS - BLINK_MIN_GAP_MS;
    BLINK_MIN_GAP_MS + js_sys::Math::random() * spread
}

fn bounded_of(value: f64) -> f64 {
    let at_least = value.max(-1.0);
    at_least.min(1.0)
}

fn draw_still(canvas: &HtmlCanvasElement, state: FaceState) {
    let Some(pen) = pen_of(canvas, FACE_SIZE, FACE_SIZE) else {
        return;
    };
    let frame = still_frame_of(state);
    let palette = palette_of(canvas);
    draw_face(&pen, FACE_SIZE, &frame, &palette);
}

/// Turns the eyes towards the pointer, wherever it is on the page.
fn follow_pointer(canvas: &HtmlCanvasElement, pointer: &Cell<Look>, event: &PointerEvent) {
    let rect = canvas.get_bounding_client_rect();
    let centre_x = rect.left() + rect.width() / 2.0;
    let centre_y = rect.top() + rect.height() / 2.0;
    let across = (f64::from(event.client_x()) - centre_x) / POINTER_REACH_PX;
    let down = (f64::from(event.client_y()) - centre_y) / POINTER_REACH_PX;
    pointer.set(Look {
        x: bounded_of(across),
        y: bounded_of(down),
    });
}

/// The face while it plays: drawn each frame from the state it eases
/// towards, the pointer, its blinks and the simulated voice.
struct FaceRun {
    pen: Pen,
    state: Signal<FaceState>,
    shown: FaceFrame,
    pointer: Rc<Cell<Look>>,
    palette: Rc<RefCell<Palette>>,
    started_at: f64,
    last: f64,
    blink_at: f64,
}

type SharedFace = Rc<RefCell<FaceRun>>;

type FrameRequest = StoredValue<Option<AnimationFrameRequestHandle>>;

fn advance(run: &mut FaceRun, now: f64) {
    let since_last = (now - run.last) / 1000.0;
    let step = since_last.min(MAX_STEP_S);
    let elapsed = now - run.started_at;
    run.last = now;
    let target_weights = one_hot_of(run.state.get_untracked());
    let state_share = share_of(step, STATE_EASE_S);
    ease_weights(&mut run.shown.weights, &target_weights, state_share);
    let thinking = run.shown.weights.thinking;
    let look_share = share_of(step, LOOK_EASE_S);
    let pointer = run.pointer.get();
    let target_x = towards(pointer.x, THINKING_LOOK.x, thinking);
    let target_y = towards(pointer.y, THINKING_LOOK.y, thinking);
    run.shown.look.x = towards(run.shown.look.x, target_x, look_share);
    run.shown.look.y = towards(run.shown.look.y, target_y, look_share);
    let has_blinked = now - run.blink_at >= BLINK_MS;
    if has_blinked {
        run.blink_at = now + blink_gap_of();
    }
    let heard = speech_level_at(elapsed, VOICE_SEED);
    run.shown.lid = lid_at(now - run.blink_at);
    run.shown.level = follow_of(run.shown.level, heard);
    run.shown.seconds = elapsed / 1000.0;
    let palette = run.palette.borrow();
    draw_face(&run.pen, FACE_SIZE, &run.shown, &palette);
}

fn request_frame(run: &SharedFace, request: FrameRequest) {
    let next = Rc::clone(run);
    let requested = request_animation_frame_with_handle(move || draw_frame(&next, request));
    request.try_set_value(requested.ok());
}

fn draw_frame(run: &SharedFace, request: FrameRequest) {
    let now = now_of();
    advance(&mut run.borrow_mut(), now);
    request_frame(run, request);
}

fn cancel_frame(request: FrameRequest) {
    let pending = request.try_update_value(Option::take);
    let Some(Some(pending)) = pending else {
        return;
    };
    pending.cancel();
}

/// An agent face whose eyes follow the pointer and blink, then take on its
/// state: wide while it listens, up past a trail of dots while it thinks,
/// over a moving mouth while it speaks. It moves only while someone can
/// see it, and rests on a still frame otherwise.
#[component]
fn AgentFace(#[prop(into)] state: Signal<FaceState>) -> impl IntoView {
    let play = use_scene_play::<Canvas>();
    let canvas_ref = play.node_ref;
    let is_playing = play.is_playing;
    let request = StoredValue::new(None::<AnimationFrameRequestHandle>);
    // Effects run after mount, and never on the server.
    Effect::new(move |_| {
        let current = state.get();
        let playing = is_playing.get();
        let Some(canvas) = canvas_ref.get() else {
            return;
        };
        if playing {
            return;
        }
        let surface = canvas.clone();
        let redraw = move || draw_still(&surface, current);
        draw_still(&canvas, current);
        let watch = watch_theme(redraw);
        // Owned by this run of the effect, so the watch stops with it.
        StoredValue::new_local(watch);
    });
    Effect::new(move |_| {
        let playing = is_playing.get();
        let Some(canvas) = canvas_ref.get() else {
            return;
        };
        if !playing {
            return;
        }
        let Some(pen) = pen_of(&canvas, FACE_SIZE, FACE_SIZE) else {
            return;
        };
        let weights = one_hot_of(state.get_untracked());
        let shown = FaceFrame {
            weights,
            look: Look::default(),
            lid: 1.0,
            level: 0.0,
            seconds: 0.0,
        };
        let started_at = now_of();
        let palette = Rc::new(RefCell::new(palette_of(&canvas)));
        let followed = Rc::clone(&palette);
        let themed = canvas.clone();
        let watch = watch_theme(move || {
            let fresh = palette_of(&themed);
            *followed.borrow_mut() = fresh;
        });
        let pointer = Rc::new(Cell::new(Look::default()));
        let moved = Rc::clone(&pointer);
        let listener = window_event_listener(ev::pointermove, move |event| {
            follow_pointer(&canvas, &moved, &event);
        });
        let run = FaceRun {
            pen,
            state,
            shown,
            pointer,
            palette,
            started_at,
            last: started_at,
            blink_at: started_at + blink_gap_of(),
        };
        let run = Rc::new(RefCell::new(run));
        request_frame(&run, request);
        on_cleanup(move || {
            cancel_frame(request);
            listener.remove();
        });
        // Owned by this run of the effect, so the watch stops with it.
        StoredValue::new_local(watch);
    });
    view! {
        <canvas node_ref=canvas_ref aria-hidden="true" style=FACE_STYLE class="block"></canvas>
    }
}

fn word_of(state: FaceState) -> &'static str {
    match state {
        FaceState::Idle => "Idle",
        FaceState::Listening => "Listening",
        FaceState::Thinking => "Thinking",
        FaceState::Speaking => "Speaking",
    }
}

fn value_of(state: FaceState) -> &'static str {
    match state {
        FaceState::Idle => "idle",
        FaceState::Listening => "listening",
        FaceState::Thinking => "thinking",
        FaceState::Speaking => "speaking",
    }
}

fn state_of(value: &str) -> FaceState {
    let found = STATES.into_iter().find(|state| value_of(*state) == value);
    found.unwrap_or(START_STATE)
}

fn state_labels() -> Vec<String> {
    STATES.map(|state| word_of(state).to_string()).to_vec()
}

fn segments() -> Vec<Segment> {
    STATES
        .map(|state| Segment::new(value_of(state), word_of(state)))
        .to_vec()
}

const STATE_HOLD_MS: f64 = 2600.0;

const START_STATE: FaceState = FaceState::Listening;

/// An agent face that shows what an agent is doing (idle, listening,
/// thinking or speaking), its state rolling under it, with a control to
/// pick the state. It plays each state in turn while nobody takes over.
#[component]
pub fn Illustration10() -> impl IntoView {
    let state = RwSignal::new(START_STATE);
    let steps = vec![
        AutoplayStep::new(STATE_HOLD_MS, move || state.set(FaceState::Thinking)),
        AutoplayStep::new(STATE_HOLD_MS, move || state.set(FaceState::Speaking)),
        AutoplayStep::new(STATE_HOLD_MS, move || state.set(FaceState::Idle)),
    ];
    let options = AutoplayOptions::new()
        .loop_after(STATE_HOLD_MS)
        .on_reset(move || state.set(START_STATE));
    let autoplay = use_autoplay::<Div>(steps, options);
    let is_autoplaying = autoplay.is_autoplaying;
    let choose = Callback::new(move |value: String| state.set(state_of(&value)));
    let word = Signal::derive(move || word_of(state.get()).to_string());
    let value = Signal::derive(move || value_of(state.get()).to_string());
    let message = Signal::derive(move || {
        let shown = word_of(state.get());
        let demonstrating = is_autoplaying.get();
        spoken_unless(demonstrating, shown).to_string()
    });
    view! {
        <div node_ref=autoplay.node_ref class="flex w-full max-w-[20rem] flex-col items-center gap-3">
            <AgentFace state=state />
            <p class="text-sm font-medium">
                <WordRoll text=word labels=state_labels() />
            </p>
            <Segments
                value=value
                segments=segments()
                on_value_change=choose
                label="Agent state"
                class="w-full max-w-[19rem]"
            />
            <LiveRegion message=message />
        </div>
    }
}
