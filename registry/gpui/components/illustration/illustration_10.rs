use std::f64::consts::TAU;

use gpui::{Bounds, canvas, point};
use ndekoui_gpui::prelude::*;
use ndekoui_gpui::time::now_ms;

use crate::components::core::word_roll::WordRoll;
use crate::components::hooks::use_autoplay::{AutoplayOptions, AutoplayStep, use_autoplay};
use crate::components::lib::demonstration::spoken_unless;
use crate::components::ui::live_region::LiveRegion;
use crate::components::ui::segments::{Segment, Segments};

use super::parts::canvas::{LeaningBox, Place};
use super::parts::use_scene_play::use_scene_play;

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

const SIZE: f64 = 176.0;

/// Lengths of the face, in shares of its size.
const HEAD_WIDTH: f64 = 0.62;

const HEAD_HEIGHT: f64 = 0.58;

const HEAD_RADIUS: f64 = 0.2;

const EYE_WIDTH: f64 = 0.085;

const EYE_HEIGHT: f64 = 0.17;

const EYE_SPREAD: f64 = 0.115;

const EYE_LIFT: f64 = 0.03;

const LOOK_REACH_X: f64 = 0.045;

const LOOK_REACH_Y: f64 = 0.035;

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

struct TrailDot {
    x: f64,
    y: f64,
    radius: f64,
}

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

/// Where the eyes look: from -1 to 1 across, then down.
type Gaze = [f64; 2];

const THINKING_LOOK: Gaze = [0.8, -0.85];

const CENTRED_LOOK: Gaze = [0.0, 0.0];

const POINTER_REACH_PX: f64 = 240.0;

const STATE_EASE_S: f64 = 0.22;

const LOOK_EASE_S: f64 = 0.12;

const MAX_STEP_S: f64 = 0.05;

const ATTACK: f64 = 0.45;

const RELEASE: f64 = 0.12;

const BLINK_MS: f64 = 150.0;

const BLINK_MIN_GAP_MS: f64 = 2200.0;

const BLINK_MAX_GAP_MS: f64 = 5200.0;

const VOICE_SEED: f64 = 1.6;

const LEAST_SHOWN: f64 = 0.01;

fn wave_at(seconds: f64, hertz: f64, offset: f64) -> f64 {
    let turns = seconds * hertz;
    let angle = turns * TAU + offset;
    (angle.sin() + 1.0) / 2.0
}

fn smooth_step(edge_start: f64, edge_end: f64, value: f64) -> f64 {
    let span = edge_end - edge_start;
    let progress = (value - edge_start) / span;
    let bounded = progress.clamp(0.0, 1.0);
    let easing = 3.0 - 2.0 * bounded;
    bounded * bounded * easing
}

/// A made-up voice: syllables inside words inside phrases.
fn speech_level_at(seconds: f64) -> f64 {
    let syllables = wave_at(seconds, 4.7, VOICE_SEED);
    let words = wave_at(seconds, 1.4, VOICE_SEED * 1.9);
    let phrases = wave_at(seconds, 0.31, VOICE_SEED * 0.7);
    let grain = wave_at(seconds, 11.3, VOICE_SEED * 3.1);
    let voiced = smooth_step(0.2, 0.45, phrases);
    let word_shape = 0.35 + words * 0.65;
    let syllable_shape = syllables * syllables;
    let texture = 0.85 + grain * 0.15;
    let level = syllable_shape * word_shape * voiced * texture;
    let lifted = level * 1.25;
    lifted.min(1.0)
}

/// How much of each state the face shows.
#[derive(Clone, Copy)]
struct Weights {
    idle: f64,
    listening: f64,
    thinking: f64,
    speaking: f64,
}

fn weight_of(is_shown: bool) -> f64 {
    if is_shown {
        return 1.0;
    }
    0.0
}

impl Weights {
    fn only(state: FaceState) -> Self {
        Self {
            idle: weight_of(state == FaceState::Idle),
            listening: weight_of(state == FaceState::Listening),
            thinking: weight_of(state == FaceState::Thinking),
            speaking: weight_of(state == FaceState::Speaking),
        }
    }

    fn towards(self, target: Self, share: f64) -> Self {
        Self {
            idle: towards(self.idle, target.idle, share),
            listening: towards(self.listening, target.listening, share),
            thinking: towards(self.thinking, target.thinking, share),
            speaking: towards(self.speaking, target.speaking, share),
        }
    }
}

#[derive(Clone, Copy)]
struct FaceFrame {
    weights: Weights,
    look: Gaze,
    lid: f64,
    level: f64,
    seconds: f64,
}

struct FaceMotion {
    frame: FaceFrame,
    started_at: f64,
    last_at: f64,
    blink_at: f64,
}

fn still_look_of(state: FaceState) -> Gaze {
    if state == FaceState::Thinking {
        return THINKING_LOOK;
    }
    CENTRED_LOOK
}

fn still_frame_of(state: FaceState) -> FaceFrame {
    FaceFrame {
        weights: Weights::only(state),
        look: still_look_of(state),
        lid: 1.0,
        level: 0.55,
        seconds: 0.0,
    }
}

fn share_of(seconds: f64, ease_seconds: f64) -> f64 {
    1.0 - (-seconds / ease_seconds).exp()
}

fn towards(from: f64, to: f64, share: f64) -> f64 {
    let gap = to - from;
    from + gap * share
}

/// A level rises fast and falls slowly.
fn follow_of(current: f64, target: f64) -> f64 {
    let gap = target - current;
    if gap > 0.0 {
        return current + gap * ATTACK;
    }
    current + gap * RELEASE
}

fn lid_at(since_blink_ms: f64) -> f64 {
    let is_blinking = (0.0..BLINK_MS).contains(&since_blink_ms);
    if !is_blinking {
        return 1.0;
    }
    let half = BLINK_MS / 2.0;
    let from_shut = (since_blink_ms - half).abs();
    from_shut / half
}

/// Uneven enough for blinks: the digits of the clock, scrambled.
fn blink_gap_at(now: f64) -> f64 {
    let scrambled = (now * 12.9898).sin() * 43758.5453;
    let chance = scrambled - scrambled.floor();
    let spread = BLINK_MAX_GAP_MS - BLINK_MIN_GAP_MS;
    BLINK_MIN_GAP_MS + chance * spread
}

impl FaceMotion {
    fn new(state: FaceState, now: f64) -> Self {
        let frame = FaceFrame {
            weights: Weights::only(state),
            look: CENTRED_LOOK,
            lid: 1.0,
            level: 0.0,
            seconds: 0.0,
        };
        Self {
            frame,
            started_at: now,
            last_at: now,
            blink_at: now + blink_gap_at(now),
        }
    }

    fn advance(&mut self, state: FaceState, pointer: Gaze, now: f64) {
        let since_last = (now - self.last_at) / 1000.0;
        let step = since_last.min(MAX_STEP_S);
        self.last_at = now;
        let frame = &mut self.frame;
        let state_share = share_of(step, STATE_EASE_S);
        frame.weights = frame.weights.towards(Weights::only(state), state_share);
        let thinking = frame.weights.thinking;
        let look_share = share_of(step, LOOK_EASE_S);
        for (axis, look) in frame.look.iter_mut().enumerate() {
            let target = towards(pointer[axis], THINKING_LOOK[axis], thinking);
            *look = towards(*look, target, look_share);
        }
        let has_blinked = now - self.blink_at >= BLINK_MS;
        if has_blinked {
            self.blink_at = now + blink_gap_at(now);
        }
        frame.seconds = (now - self.started_at) / 1000.0;
        frame.lid = lid_at(now - self.blink_at);
        frame.level = follow_of(frame.level, speech_level_at(frame.seconds));
    }
}

/// Where the pointer is from the middle of the face, from -1 to 1.
fn pointer_from(center: Place, window: &Window) -> Gaze {
    let away = window.mouse_position() - center;
    let across = f64::from(away.x) / POINTER_REACH_PX;
    let down = f64::from(away.y) / POINTER_REACH_PX;
    [across.clamp(-1.0, 1.0), down.clamp(-1.0, 1.0)]
}

/// Draws around the middle of the head, that leans with the state.
#[derive(Clone, Copy)]
struct Pen {
    pivot: Place,
    degrees: f64,
}

/// A box in shares of the face.
struct Part {
    x: f64,
    y: f64,
    width: f64,
    height: f64,
    radius: f64,
}

impl Pen {
    fn fill(self, part: Part, color: Hsla, window: &mut Window) {
        let shape = LeaningBox {
            pivot: self.pivot,
            degrees: self.degrees as f32,
            x: (part.x * SIZE) as f32,
            y: (part.y * SIZE) as f32,
            width: (part.width * SIZE) as f32,
            height: (part.height * SIZE) as f32,
            radius: (part.radius * SIZE) as f32,
        };
        shape.fill(color, window);
    }

    fn pill(self, x: f64, y: f64, width: f64, height: f64, color: Hsla, window: &mut Window) {
        let pill = Part {
            x,
            y,
            width,
            height,
            radius: width.min(height) / 2.0,
        };
        self.fill(pill, color, window);
    }
}

fn paint_eyes(pen: Pen, frame: &FaceFrame, color: Hsla, window: &mut Window) {
    let heard = frame.weights.listening * frame.level;
    let lid = frame.lid.max(SHUT_EYE);
    let width = EYE_WIDTH * (1.0 + WIDER_WHEN_HEARD * heard);
    let open_height = EYE_HEIGHT * (1.0 + TALLER_WHEN_HEARD * heard);
    let height = open_height * lid;
    let look_x = frame.look[0] * LOOK_REACH_X;
    let look_y = frame.look[1] * LOOK_REACH_Y;
    let eye_y = look_y - EYE_LIFT;
    pen.pill(look_x - EYE_SPREAD, eye_y, width, height, color, window);
    pen.pill(look_x + EYE_SPREAD, eye_y, width, height, color, window);
}

fn paint_mouth(pen: Pen, frame: &FaceFrame, color: Hsla, window: &mut Window) {
    let shown = frame.weights.speaking;
    if shown < LEAST_SHOWN {
        return;
    }
    let opening = MOUTH_SHUT + MOUTH_OPEN * frame.level;
    let color = color.opacity(shown as f32);
    pen.pill(0.0, MOUTH_DROP, MOUTH_WIDTH, opening, color, window);
}

fn paint_trail(center: Place, frame: &FaceFrame, color: Hsla, window: &mut Window) {
    let shown = frame.weights.thinking;
    if shown < LEAST_SHOWN {
        return;
    }
    let pen = Pen {
        pivot: center,
        degrees: 0.0,
    };
    for (index, dot) in TRAIL.iter().enumerate() {
        let lag = index as f64 * TRAIL_LAG * TAU;
        let wave = wave_at(frame.seconds, TRAIL_HERTZ, -lag);
        let light = 0.18 + wave * 0.42;
        let across = dot.radius * 2.0;
        let color = color.opacity((shown * light) as f32);
        pen.pill(dot.x, dot.y, across, across, color, window);
    }
}

fn paint_face(center: Place, frame: &FaceFrame, window: &mut Window) {
    let calm = frame.weights.idle + frame.weights.thinking;
    let breath = (frame.seconds * TAU * BREATH_HERTZ).sin();
    let rise = breath * SIZE * BREATH_RISE * calm;
    let listening_tilt = LISTENING_TILT_DEG * frame.weights.listening;
    let thinking_tilt = THINKING_TILT_DEG * frame.weights.thinking;
    let pen = Pen {
        pivot: point(center.x, center.y + px(rise as f32)),
        degrees: listening_tilt + thinking_tilt,
    };
    let head = Part {
        x: 0.0,
        y: 0.0,
        width: HEAD_WIDTH,
        height: HEAD_HEIGHT,
        radius: HEAD_RADIUS,
    };
    let feature = theme().primary_foreground;
    pen.fill(head, theme().primary, window);
    paint_eyes(pen, frame, feature, window);
    paint_mouth(pen, frame, feature, window);
    paint_trail(center, frame, theme().foreground, window);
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

struct AgentFace {
    key: Key,
    state: FaceState,
}

component!(AgentFace);

impl AgentFace {
    #[track_caller]
    pub fn new(state: FaceState) -> Self {
        Self {
            key: Key::here(),
            state,
        }
    }
}

impl RenderOnce for AgentFace {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let state = self.state;
        let play = use_scene_play(window, cx);
        let is_playing = play.is_playing;
        let motion = use_hook(window, cx, || CopyValue::new(None::<FaceMotion>));
        if !is_playing {
            motion.set(None);
        }
        let paint = move |bounds: Bounds<Pixels>, (), window: &mut Window, _: &mut App| {
            let center = bounds.center();
            if !is_playing {
                paint_face(center, &still_frame_of(state), window);
                return;
            }
            let now = now_ms();
            let pointer = pointer_from(center, window);
            let frame = motion.with_mut(|motion| {
                let moving = motion.get_or_insert_with(|| FaceMotion::new(state, now));
                moving.advance(state, pointer, now);
                moving.frame
            });
            paint_face(center, &frame, window);
            window.request_animation_frame();
        };
        let side = px(SIZE as f32);
        div()
            .relative()
            .size(side)
            .child(canvas(|_, _, _| (), paint).size_full())
            .child(play.probe())
    }
}

const STATE_HOLD_MS: f64 = 2600.0;

const START_STATE: FaceState = FaceState::Listening;

pub struct Illustration10 {
    key: Key,
}

component!(Illustration10);
ndekoui_gpui::default_new!(Illustration10);

#[allow(dead_code)]
impl Illustration10 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

fn step_to(state: Signal<FaceState>, next: FaceState) -> AutoplayStep {
    AutoplayStep::new(STATE_HOLD_MS, move || state.set(next))
}

impl RenderOnce for Illustration10 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let state = use_signal(window, cx, || START_STATE);
        let steps = vec![
            step_to(state, FaceState::Thinking),
            step_to(state, FaceState::Speaking),
            step_to(state, FaceState::Idle),
        ];
        let options = AutoplayOptions::new()
            .loop_after(STATE_HOLD_MS)
            .on_reset(move || state.set(START_STATE));
        let autoplay = use_autoplay(window, cx, steps, options);
        let current = state();
        let word = word_of(current);
        let message = spoken_unless(autoplay.is_autoplaying(), word).to_string();
        div()
            .look(
                Look::new()
                    .flex()
                    .w_full()
                    .max_w_80()
                    .flex_col()
                    .items_center()
                    .gap_3(),
            )
            .child(AgentFace::new(current))
            .child(
                div()
                    .look(
                        Look::new()
                            .text_sm()
                            .line_height(rems(1.25))
                            .font_weight(FontWeight::MEDIUM),
                    )
                    .child(WordRoll::new().text(word).labels(state_labels())),
            )
            .child(
                Segments::new()
                    .look(Look::new().w_full().max_w(rems(19.0)))
                    .value(value_of(current))
                    .segments(segments())
                    .on_value_change(move |value: String| state.set(state_of(&value)))
                    .label("Agent state"),
            )
            .child(LiveRegion::new().message(message))
            .child(autoplay.probe())
    }
}
