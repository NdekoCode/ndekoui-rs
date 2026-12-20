use std::cell::RefCell;
use std::f64::consts::{FRAC_PI_2, TAU};
use std::rc::Rc;

use leptos::html::{Canvas, Div};
use leptos::prelude::*;
use leptos::task::spawn_local;
use leptos::wasm_bindgen::{JsCast, JsValue};
use leptos::web_sys::HtmlCanvasElement;
use leptos::web_sys::js_sys::futures::JsFuture;
use leptos::web_sys::js_sys::{Array, Function, Object, Promise, Reflect, Uint8Array};
use ndekoui_leptos::icons::{CircleAlertIcon, LoaderIcon, MicIcon, MicOffIcon};
use ndekoui_leptos::time::now_ms;
use ndekoui_leptos::use_prefers_reduced_motion;
use ndekoui_leptos::visibility::use_in_view;

use crate::components::core::word_roll::WordRoll;
use crate::components::hooks::use_autoplay::{AutoplayOptions, AutoplayStep, use_autoplay};
use crate::components::hooks::use_kept_height::use_kept_height;
use crate::components::lib::demonstration::spoken_unless;
use crate::components::lib::speech_envelope::speech_level_at;
use crate::components::ui::animated_size::{AnimatedSize, AnimatedSizeAs, SizeAxis};
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::chat_motion::Swap;
use crate::components::ui::live_region::LiveRegion;
use crate::components::ui::segments::{Segment, Segments};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum VoiceState {
    Idle,
    Listening,
    Thinking,
    Speaking,
}

const STATES: [VoiceState; 4] = [
    VoiceState::Idle,
    VoiceState::Listening,
    VoiceState::Thinking,
    VoiceState::Speaking,
];

const ORB_SIZE: f64 = 176.0;

const ORB_STYLE: &str = "width:176px;height:176px";

const IN_VIEW_SHARE: f64 = 0.2;

const BAR_COUNT: usize = 72;

const TICK_COUNT: usize = 120;

/// One tick in ten is longer, so the slow turn of the fine ring can be read.
const LONG_TICK_EVERY: usize = 10;

const DISC_SHARE: f64 = 0.235;

const RING_GAP_SHARE: f64 = 0.055;

const REST_LENGTH_SHARE: f64 = 0.022;

const MAX_LENGTH_SHARE: f64 = 0.125;

const TICK_RING_SHARE: f64 = 0.455;

const TICK_LENGTH_SHARE: f64 = 0.012;

const LONG_TICK_LENGTH_SHARE: f64 = 0.028;

const BAR_WIDTH: f64 = 1.6;

const TICK_WIDTH: f64 = 1.0;

const ARC_WIDTH: f64 = 2.5;

const BASE_BAR_ALPHA: f64 = 0.24;

const TICK_ALPHA: f64 = 0.16;

const SPOKEN_ALPHA: f64 = 0.85;

/// How far the bars reach while the agent speaks, as a share of their reach
/// while it listens.
const SPOKEN_REACH: f64 = 0.7;

const SWEEP_LIFT: f64 = 0.45;

const BREATH_HERTZ: f64 = 0.22;

const BREATH_DEPTH: f64 = 0.02;

/// The disc grows by this share at the loudest level: it follows the voice
/// without swelling.
const LEVEL_DEPTH: f64 = 0.03;

/// Radians per second: the bars drift one way and the fine ring the other,
/// twice as fast, about a turn a minute.
const BAR_DRIFT: f64 = 0.05;

const TICK_DRIFT: f64 = -0.1;

/// Radians per second: a full turn of the thinking arc takes about four
/// seconds.
const SWEEP_SPEED: f64 = 1.6;

const SWEEP_WIDTH: f64 = 0.62;

/// Radians: the length of the arc that travels the ring while the agent
/// thinks.
const ARC_SPAN: f64 = 0.7;

/// Seconds for the orb to ease most of the way into a new state.
const STATE_EASE_S: f64 = 0.22;

const ATTACK: f64 = 0.45;

const RELEASE: f64 = 0.12;

const COLOR_REFRESH_MS: f64 = 500.0;

const INPUT_SEED: f64 = 0.4;

const OUTPUT_SEED: f64 = 2.2;

const FAINTEST: f64 = 0.01;

const LONGEST_STEP_S: f64 = 0.05;

const MIC_GAIN: f64 = 3.4;

const FFT_SIZE: u32 = 512;

/// How long the demonstration stays in each state.
const STATE_HOLD_MS: f64 = 2400.0;

const START_STATE: VoiceState = VoiceState::Listening;

fn word_of(state: VoiceState) -> &'static str {
    match state {
        VoiceState::Idle => "Idle",
        VoiceState::Listening => "Listening",
        VoiceState::Thinking => "Thinking",
        VoiceState::Speaking => "Speaking",
    }
}

fn value_of(state: VoiceState) -> &'static str {
    match state {
        VoiceState::Idle => "idle",
        VoiceState::Listening => "listening",
        VoiceState::Thinking => "thinking",
        VoiceState::Speaking => "speaking",
    }
}

fn state_of(value: &str) -> VoiceState {
    let found = STATES.into_iter().find(|state| value_of(*state) == value);
    found.unwrap_or(START_STATE)
}

fn state_labels() -> Vec<String> {
    STATES.map(|state| word_of(state).to_string()).to_vec()
}

fn segments() -> Vec<Segment> {
    STATES
        .map(|state| Segment {
            value: value_of(state).to_string(),
            label: word_of(state).to_string(),
            is_disabled: false,
        })
        .to_vec()
}

/// How much of each state the orb shows, as it eases from one to the next.
#[derive(Clone, Copy, Debug, Default)]
struct Weights {
    idle: f64,
    listening: f64,
    thinking: f64,
    speaking: f64,
}

#[derive(Clone, Copy, Debug, Default)]
struct OrbFrame {
    weights: Weights,
    input: f64,
    output: f64,
    seconds: f64,
}

#[derive(Clone, Copy, Debug)]
struct Geometry {
    size: f64,
    centre: f64,
    disc: f64,
    ring_start: f64,
    rest_length: f64,
    max_length: f64,
    tick_ring: f64,
    tick_length: f64,
    long_tick_length: f64,
}

fn one_if(is_state: bool) -> f64 {
    if is_state {
        return 1.0;
    }
    0.0
}

fn one_hot_of(state: VoiceState) -> Weights {
    Weights {
        idle: one_if(state == VoiceState::Idle),
        listening: one_if(state == VoiceState::Listening),
        thinking: one_if(state == VoiceState::Thinking),
        speaking: one_if(state == VoiceState::Speaking),
    }
}

fn eased(current: f64, target: f64, amount: f64) -> f64 {
    let gap = target - current;
    current + gap * amount
}

fn ease_weights(weights: Weights, target: Weights, amount: f64) -> Weights {
    Weights {
        idle: eased(weights.idle, target.idle, amount),
        listening: eased(weights.listening, target.listening, amount),
        thinking: eased(weights.thinking, target.thinking, amount),
        speaking: eased(weights.speaking, target.speaking, amount),
    }
}

fn geometry_of(size: f64) -> Geometry {
    let disc = size * DISC_SHARE;
    let ring_gap = size * RING_GAP_SHARE;
    Geometry {
        size,
        centre: size / 2.0,
        disc,
        ring_start: disc + ring_gap,
        rest_length: size * REST_LENGTH_SHARE,
        max_length: size * MAX_LENGTH_SHARE,
        tick_ring: size * TICK_RING_SHARE,
        tick_length: size * TICK_LENGTH_SHARE,
        long_tick_length: size * LONG_TICK_LENGTH_SHARE,
    }
}

fn angle_of_bar(index: usize, seconds: f64) -> f64 {
    let share = index as f64 / BAR_COUNT as f64;
    let angle = share * TAU;
    let drift = seconds * BAR_DRIFT;
    angle + drift - FRAC_PI_2
}

fn angle_of_tick(index: usize, seconds: f64) -> f64 {
    let share = index as f64 / TICK_COUNT as f64;
    let angle = share * TAU;
    let drift = seconds * TICK_DRIFT;
    angle + drift - FRAC_PI_2
}

fn sweep_angle_of(seconds: f64) -> f64 {
    let turned = seconds * SWEEP_SPEED;
    turned - FRAC_PI_2
}

/// A slow organic variation around the ring, so the bars never move as one
/// block.
fn shape_of(index: usize, seconds: f64) -> f64 {
    let place = index as f64;
    let wobble_phase = place * 0.55 + seconds * 2.1;
    let ripple_phase = place * 1.7 - seconds * 3.3;
    let wobble = wobble_phase.sin();
    let ripple = ripple_phase.sin();
    let mixed = wobble * 0.6 + ripple * 0.4;
    let lifted = (mixed + 1.0) / 2.0;
    0.35 + lifted * 0.65
}

fn angular_distance(first: f64, second: f64) -> f64 {
    let gap = (first - second).abs();
    let wrapped = gap % TAU;
    let other = TAU - wrapped;
    wrapped.min(other)
}

/// How much a bar is lit by the thinking arc as it passes: 1 under it, 0
/// away from it.
fn sweep_of(bar_angle: f64, seconds: f64) -> f64 {
    let sweep_angle = sweep_angle_of(seconds);
    let distance = angular_distance(bar_angle, sweep_angle);
    let closeness = 1.0 - distance / SWEEP_WIDTH;
    let bounded = closeness.max(0.0);
    bounded * bounded
}

fn disc_scale_of(frame: &OrbFrame) -> f64 {
    let weights = frame.weights;
    let breath_angle = frame.seconds * TAU * BREATH_HERTZ;
    let breath = breath_angle.sin() * BREATH_DEPTH;
    let calm = weights.idle + weights.thinking;
    let heard = weights.listening * frame.input;
    let spoken = weights.speaking * frame.output;
    let level = heard + spoken;
    let calm_breath = calm * breath;
    let level_lift = level * LEVEL_DEPTH;
    1.0 + calm_breath + level_lift
}

fn tick_length_of(index: usize, geometry: &Geometry) -> f64 {
    let is_long = index.is_multiple_of(LONG_TICK_EVERY);
    if is_long {
        return geometry.long_tick_length;
    }
    geometry.tick_length
}

/// Where a bar ends: its rest length, plus what the voice and the passing
/// arc add to it.
fn bar_end_of(index: usize, angle: f64, frame: &OrbFrame, geometry: &Geometry) -> f64 {
    let weights = frame.weights;
    let shape = shape_of(index, frame.seconds);
    let sweep = sweep_of(angle, frame.seconds) * weights.thinking;
    let heard = weights.listening * frame.input * shape;
    let spoken = weights.speaking * frame.output * SPOKEN_REACH * shape;
    let lit = sweep * SWEEP_LIFT;
    let reach = heard + spoken + lit;
    let length = geometry.rest_length + reach * geometry.max_length;
    geometry.ring_start + length
}

/// Calls `method` of a JavaScript object, as a page script would.
fn call_with(target: &JsValue, method: &str, arguments: &Array) -> Result<JsValue, JsValue> {
    let key = JsValue::from_str(method);
    let found = Reflect::get(target, &key)?;
    let function = found.dyn_into::<Function>()?;
    Reflect::apply(&function, target, arguments)
}

/// The canvas' 2D context, drawn on through its JavaScript methods.
struct Pen {
    context: JsValue,
}

impl Pen {
    fn call(&self, method: &str, values: &[f64]) {
        let arguments = Array::new();
        for value in values {
            let number = JsValue::from_f64(*value);
            arguments.push(&number);
        }
        let _ = call_with(&self.context, method, &arguments);
    }

    fn set_number(&self, property: &str, value: f64) {
        let key = JsValue::from_str(property);
        let number = JsValue::from_f64(value);
        let _ = Reflect::set(&self.context, &key, &number);
    }

    fn set_text(&self, property: &str, value: &str) {
        let key = JsValue::from_str(property);
        let text = JsValue::from_str(value);
        let _ = Reflect::set(&self.context, &key, &text);
    }

    fn add_spoke(&self, centre: f64, angle: f64, from: f64, to: f64) {
        let cos = angle.cos();
        let sin = angle.sin();
        let from_x = centre + cos * from;
        let from_y = centre + sin * from;
        let to_x = centre + cos * to;
        let to_y = centre + sin * to;
        self.call("moveTo", &[from_x, from_y]);
        self.call("lineTo", &[to_x, to_y]);
    }
}

/// The colours the orb draws with, read from the page's theme.
struct OrbColors {
    primary: String,
    foreground: String,
}

fn color_or(value: String, fallback: &str) -> String {
    let trimmed = value.trim();
    if trimmed.is_empty() {
        return fallback.to_string();
    }
    trimmed.to_string()
}

fn colors_of(canvas: &HtmlCanvasElement) -> OrbColors {
    let computed = window().get_computed_style(canvas);
    let styles = computed.ok().flatten();
    let Some(styles) = styles else {
        return OrbColors {
            primary: String::new(),
            foreground: String::new(),
        };
    };
    let fallback = styles.get_property_value("color").unwrap_or_default();
    let primary = styles.get_property_value("--primary").unwrap_or_default();
    let foreground = styles
        .get_property_value("--foreground")
        .unwrap_or_default();
    OrbColors {
        primary: color_or(primary, &fallback),
        foreground: color_or(foreground, &fallback),
    }
}

/// The fine ring: every tick in one path, turning against the bars.
fn draw_ticks(pen: &Pen, geometry: &Geometry, seconds: f64, colors: &OrbColors) {
    pen.set_number("globalAlpha", TICK_ALPHA);
    pen.set_text("strokeStyle", &colors.foreground);
    pen.set_number("lineWidth", TICK_WIDTH);
    pen.call("beginPath", &[]);
    for index in 0..TICK_COUNT {
        let angle = angle_of_tick(index, seconds);
        let end = geometry.tick_ring + tick_length_of(index, geometry);
        pen.add_spoke(geometry.centre, angle, geometry.tick_ring, end);
    }
    pen.call("stroke", &[]);
}

/// The ring that follows the voice: neutral while it hears, in the brand
/// colour while the agent speaks.
fn draw_bars(pen: &Pen, geometry: &Geometry, frame: &OrbFrame, colors: &OrbColors) {
    pen.set_number("lineWidth", BAR_WIDTH);
    pen.call("beginPath", &[]);
    for index in 0..BAR_COUNT {
        let angle = angle_of_bar(index, frame.seconds);
        let end = bar_end_of(index, angle, frame, geometry);
        pen.add_spoke(geometry.centre, angle, geometry.ring_start, end);
    }
    pen.set_number("globalAlpha", BASE_BAR_ALPHA);
    pen.set_text("strokeStyle", &colors.foreground);
    pen.call("stroke", &[]);
    let spoken_alpha = frame.weights.speaking * SPOKEN_ALPHA;
    if spoken_alpha < FAINTEST {
        return;
    }
    pen.set_number("globalAlpha", spoken_alpha);
    pen.set_text("strokeStyle", &colors.primary);
    pen.call("stroke", &[]);
}

/// The bars the thinking arc passes over take its colour, the nearest the
/// most.
fn draw_lit_bars(pen: &Pen, geometry: &Geometry, frame: &OrbFrame, colors: &OrbColors) {
    let strength = frame.weights.thinking;
    if strength < FAINTEST {
        return;
    }
    pen.set_number("lineWidth", BAR_WIDTH);
    pen.set_text("strokeStyle", &colors.primary);
    for index in 0..BAR_COUNT {
        let angle = angle_of_bar(index, frame.seconds);
        let sweep = sweep_of(angle, frame.seconds) * strength;
        if sweep < FAINTEST {
            continue;
        }
        let end = bar_end_of(index, angle, frame, geometry);
        pen.set_number("globalAlpha", sweep);
        pen.call("beginPath", &[]);
        pen.add_spoke(geometry.centre, angle, geometry.ring_start, end);
        pen.call("stroke", &[]);
    }
}

/// While the agent thinks, a short arc travels the fine ring.
fn draw_thinking_arc(pen: &Pen, geometry: &Geometry, frame: &OrbFrame, colors: &OrbColors) {
    let strength = frame.weights.thinking;
    if strength < FAINTEST {
        return;
    }
    let head = sweep_angle_of(frame.seconds);
    let tail = head - ARC_SPAN;
    let radius = geometry.tick_ring + geometry.long_tick_length / 2.0;
    pen.set_number("globalAlpha", strength);
    pen.set_text("strokeStyle", &colors.primary);
    pen.set_number("lineWidth", ARC_WIDTH);
    pen.call("beginPath", &[]);
    pen.call(
        "arc",
        &[geometry.centre, geometry.centre, radius, tail, head],
    );
    pen.call("stroke", &[]);
}

fn draw_disc(pen: &Pen, geometry: &Geometry, frame: &OrbFrame, colors: &OrbColors) {
    let radius = geometry.disc * disc_scale_of(frame);
    pen.set_number("globalAlpha", 1.0);
    pen.set_text("fillStyle", &colors.primary);
    pen.call("beginPath", &[]);
    pen.call("arc", &[geometry.centre, geometry.centre, radius, 0.0, TAU]);
    pen.call("fill", &[]);
}

fn draw_orb(pen: &Pen, geometry: &Geometry, frame: &OrbFrame, colors: &OrbColors) {
    pen.call("clearRect", &[0.0, 0.0, geometry.size, geometry.size]);
    pen.set_text("lineCap", "round");
    draw_ticks(pen, geometry, frame.seconds, colors);
    draw_bars(pen, geometry, frame, colors);
    draw_lit_bars(pen, geometry, frame, colors);
    draw_thinking_arc(pen, geometry, frame, colors);
    draw_disc(pen, geometry, frame, colors);
}

fn follow_of(current: f64, target: f64) -> f64 {
    let gap = target - current;
    let is_rising = gap > 0.0;
    if is_rising {
        return current + gap * ATTACK;
    }
    current + gap * RELEASE
}

fn level_from(provided: Option<f64>, elapsed: f64, seed: f64) -> f64 {
    if let Some(level) = provided {
        return level;
    }
    speech_level_at(elapsed, seed)
}

fn still_frame_of(state: VoiceState) -> OrbFrame {
    OrbFrame {
        weights: one_hot_of(state),
        input: 0.55,
        output: 0.5,
        seconds: 0.4,
    }
}

fn pixel_ratio() -> f64 {
    let ratio = window().device_pixel_ratio();
    if ratio > 0.0 {
        return ratio;
    }
    1.0
}

/// Sizes the canvas to the screen's pixels and gives the pen that draws in
/// CSS pixels on it.
fn size_canvas(canvas: &HtmlCanvasElement, size: f64) -> Option<Pen> {
    let ratio = pixel_ratio();
    let pixels = (size * ratio).round() as u32;
    let is_resized = canvas.width() != pixels;
    if is_resized {
        canvas.set_width(pixels);
        canvas.set_height(pixels);
    }
    let asked = canvas.get_context("2d");
    let found = asked.ok().flatten();
    let context: JsValue = found?.into();
    let pen = Pen { context };
    pen.call("setTransform", &[ratio, 0.0, 0.0, ratio, 0.0, 0.0]);
    Some(pen)
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum MicStatus {
    Off,
    Starting,
    On,
    Refused,
    Missing,
    Failed,
    Unsupported,
}

/// What the microphone feeds the analyser, while it is on.
struct MicSession {
    stream: JsValue,
    context: JsValue,
    analyser: JsValue,
    samples: Uint8Array,
}

fn status_of_name(name: &str) -> MicStatus {
    match name {
        "NotAllowedError" | "SecurityError" => MicStatus::Refused,
        "NotFoundError" | "OverconstrainedError" => MicStatus::Missing,
        _ => MicStatus::Failed,
    }
}

fn status_of_error(error: &JsValue) -> MicStatus {
    let key = JsValue::from_str("name");
    let name = Reflect::get(error, &key).ok();
    let name = name.and_then(|value| value.as_string());
    let Some(name) = name else {
        return MicStatus::Failed;
    };
    status_of_name(&name)
}

fn media_devices() -> Option<JsValue> {
    let navigator = window().navigator();
    let key = JsValue::from_str("mediaDevices");
    let devices = Reflect::get(&navigator, &key).ok()?;
    if devices.is_falsy() {
        return None;
    }
    Some(devices)
}

fn can_ask_for_microphone() -> bool {
    let Some(devices) = media_devices() else {
        return false;
    };
    let key = JsValue::from_str("getUserMedia");
    let found = Reflect::get(&devices, &key);
    let Ok(found) = found else {
        return false;
    };
    found.is_function()
}

fn rms_of(samples: &[u8]) -> f64 {
    let mut sum = 0.0;
    for sample in samples {
        let centred = (f64::from(*sample) - 128.0) / 128.0;
        sum += centred * centred;
    }
    let mean = sum / samples.len() as f64;
    mean.sqrt()
}

fn stop_tracks(stream: &JsValue) {
    let tracks = call_with(stream, "getTracks", &Array::new());
    let Ok(tracks) = tracks else {
        return;
    };
    let tracks = Array::from(&tracks);
    for track in tracks.iter() {
        let _ = call_with(&track, "stop", &Array::new());
    }
}

fn stop_session(session: &MicSession) {
    stop_tracks(&session.stream);
    let _ = call_with(&session.context, "close", &Array::new());
}

fn level_of(session: &MicSession) -> f64 {
    let arguments = Array::of1(&session.samples);
    let _ = call_with(&session.analyser, "getByteTimeDomainData", &arguments);
    let samples = session.samples.to_vec();
    let rms = rms_of(&samples);
    let level = rms * MIC_GAIN;
    level.min(1.0)
}

fn new_audio_context() -> Result<JsValue, JsValue> {
    let key = JsValue::from_str("AudioContext");
    let found = Reflect::get(&window(), &key)?;
    let constructor = found.dyn_into::<Function>()?;
    let arguments = Array::new();
    Reflect::construct(&constructor, &arguments)
}

async fn settled(value: JsValue) -> Result<JsValue, JsValue> {
    let promise = Promise::resolve(&value);
    JsFuture::from(promise).await
}

/// The microphone level through an analyser. It starts only on an explicit
/// press, and every track stops on Stop, on a refusal and on unmount.
#[derive(Clone, Copy)]
pub struct Microphone {
    status: RwSignal<MicStatus>,
    session: StoredValue<Option<MicSession>, LocalStorage>,
    attempt: StoredValue<u64>,
}

impl Microphone {
    fn release(&self) {
        self.attempt.try_update_value(|attempt| *attempt += 1);
        let current = self.session.try_update_value(Option::take).flatten();
        if let Some(current) = current {
            stop_session(&current);
        }
    }

    fn is_current(&self, token: u64) -> bool {
        self.attempt.try_get_value() == Some(token)
    }

    async fn open(self, token: u64) -> Result<(), JsValue> {
        let devices = media_devices().ok_or(JsValue::NULL)?;
        let constraints = Object::new();
        let audio = JsValue::from_str("audio");
        Reflect::set(&constraints, &audio, &JsValue::TRUE)?;
        let asking = Array::of1(&constraints);
        let asked = call_with(&devices, "getUserMedia", &asking)?;
        let stream = settled(asked).await?;
        let context = new_audio_context()?;
        if !self.is_current(token) {
            stop_tracks(&stream);
            let _ = call_with(&context, "close", &Array::new());
            return Ok(());
        }
        let resumed = call_with(&context, "resume", &Array::new())?;
        settled(resumed).await?;
        let streamed = Array::of1(&stream);
        let source = call_with(&context, "createMediaStreamSource", &streamed)?;
        let analyser = call_with(&context, "createAnalyser", &Array::new())?;
        let fft_size = JsValue::from_str("fftSize");
        let fft_value = JsValue::from_f64(f64::from(FFT_SIZE));
        Reflect::set(&analyser, &fft_size, &fft_value)?;
        let connected = Array::of1(&analyser);
        call_with(&source, "connect", &connected)?;
        let samples = Uint8Array::new_with_length(FFT_SIZE);
        let session = MicSession {
            stream,
            context,
            analyser,
            samples,
        };
        self.session.try_set_value(Some(session));
        self.status.try_set(MicStatus::On);
        Ok(())
    }

    async fn start(self) {
        if !can_ask_for_microphone() {
            self.status.set(MicStatus::Unsupported);
            return;
        }
        self.release();
        let token = self.attempt.get_value();
        self.status.set(MicStatus::Starting);
        let opened = self.open(token).await;
        let Err(error) = opened else {
            return;
        };
        if !self.is_current(token) {
            return;
        }
        self.status.try_set(status_of_error(&error));
    }

    fn stop(&self) {
        self.release();
        self.status.set(MicStatus::Off);
    }

    /// The level heard, between 0 and 1, while the microphone is on.
    fn read_level(&self) -> Option<f64> {
        let level = self
            .session
            .try_with_value(|session| session.as_ref().map(level_of));
        level.flatten()
    }
}

pub fn use_microphone_level() -> Microphone {
    let microphone = Microphone {
        status: RwSignal::new(MicStatus::Off),
        session: StoredValue::new_local(None),
        attempt: StoredValue::new(0),
    };
    on_cleanup(move || microphone.release());
    microphone
}

/// One run of the orb's frames, from the moment it can be seen; dropping it
/// cancels the next frame.
struct OrbLoop {
    canvas: HtmlCanvasElement,
    pen: Pen,
    geometry: Geometry,
    state: Signal<VoiceState>,
    microphone: Microphone,
    shown: OrbFrame,
    colors: OrbColors,
    colors_at: f64,
    last: f64,
    started_at: f64,
    frame: Option<AnimationFrameRequestHandle>,
}

impl OrbLoop {
    fn advance(&mut self, now: f64) {
        let since_last = (now - self.last) / 1000.0;
        let step = since_last.min(LONGEST_STEP_S);
        self.last = now;
        let elapsed = now - self.started_at;
        let decay = (-step / STATE_EASE_S).exp();
        let amount = 1.0 - decay;
        let state = self.state.get_untracked();
        let target = one_hot_of(state);
        self.shown.weights = ease_weights(self.shown.weights, target, amount);
        let provided = self.microphone.read_level();
        let heard = level_from(provided, elapsed, INPUT_SEED);
        let spoken = speech_level_at(elapsed, OUTPUT_SEED);
        self.shown.input = follow_of(self.shown.input, heard);
        self.shown.output = follow_of(self.shown.output, spoken);
        self.shown.seconds = elapsed / 1000.0;
        let are_colors_stale = now - self.colors_at > COLOR_REFRESH_MS;
        if are_colors_stale {
            self.colors = colors_of(&self.canvas);
            self.colors_at = now;
        }
        draw_orb(&self.pen, &self.geometry, &self.shown, &self.colors);
    }
}

type SharedLoop = Rc<RefCell<OrbLoop>>;

fn request_next(shared: &SharedLoop) {
    let again = Rc::clone(shared);
    let requested = request_animation_frame_with_handle(move || draw_next(&again));
    shared.borrow_mut().frame = requested.ok();
}

fn draw_next(shared: &SharedLoop) {
    let now = now_ms();
    shared.borrow_mut().advance(now);
    request_next(shared);
}

/// The orb's frames while it plays: dropping it stops them.
struct OrbRun {
    shared: SharedLoop,
}

impl OrbRun {
    fn start(
        canvas: HtmlCanvasElement,
        state: Signal<VoiceState>,
        microphone: Microphone,
    ) -> Option<Self> {
        let pen = size_canvas(&canvas, ORB_SIZE)?;
        let state_now = state.get_untracked();
        let weights = one_hot_of(state_now);
        let colors = colors_of(&canvas);
        let started_at = now_ms();
        let orb = OrbLoop {
            canvas,
            pen,
            geometry: geometry_of(ORB_SIZE),
            state,
            microphone,
            shown: OrbFrame {
                weights,
                ..OrbFrame::default()
            },
            colors,
            colors_at: started_at,
            last: started_at,
            started_at,
            frame: None,
        };
        let shared = Rc::new(RefCell::new(orb));
        request_next(&shared);
        Some(Self { shared })
    }
}

impl Drop for OrbRun {
    fn drop(&mut self) {
        let frame = self.shared.borrow_mut().frame.take();
        if let Some(frame) = frame {
            frame.cancel();
        }
    }
}

fn draw_still(canvas: &HtmlCanvasElement, state: VoiceState) {
    let Some(pen) = size_canvas(canvas, ORB_SIZE) else {
        return;
    };
    let geometry = geometry_of(ORB_SIZE);
    let frame = still_frame_of(state);
    let colors = colors_of(canvas);
    draw_orb(&pen, &geometry, &frame, &colors);
}

/// A canvas orb: a disc that breathes, a ring of bars that follows the
/// voice, and a fine ring of ticks that turns the other way. It moves only
/// on screen and without reduced motion, else it shows a still frame.
#[component]
pub fn VoiceOrb(#[prop(into)] state: Signal<VoiceState>, microphone: Microphone) -> impl IntoView {
    let canvas_ref = NodeRef::<Canvas>::new();
    let is_in_view = use_in_view(canvas_ref, IN_VIEW_SHARE);
    let should_reduce_motion = use_prefers_reduced_motion();
    // Effects run after mount, and never on the server.
    Effect::new(move |_| {
        let shown = state.get();
        let in_view = is_in_view.get();
        let reduce = should_reduce_motion.get();
        let is_still = reduce || !in_view;
        if !is_still {
            return;
        }
        let Some(canvas) = canvas_ref.get() else {
            return;
        };
        draw_still(&canvas, shown);
    });
    Effect::new(move |_| {
        let in_view = is_in_view.get();
        let reduce = should_reduce_motion.get();
        let is_live = in_view && !reduce;
        if !is_live {
            return;
        }
        let Some(canvas) = canvas_ref.get() else {
            return;
        };
        let run = OrbRun::start(canvas, state, microphone);
        // Owned by this run of the effect, so the frames stop when the
        // effect runs again or goes away.
        StoredValue::new_local(run);
    });
    view! { <canvas node_ref=canvas_ref aria-hidden="true" style=ORB_STYLE class="block"></canvas> }
}

fn problem_of(status: MicStatus) -> Option<&'static str> {
    match status {
        MicStatus::Refused => Some(
            "Microphone access was refused. Allow it for this site in the browser settings, then try again.",
        ),
        MicStatus::Missing => Some("No microphone was found. Connect one and try again."),
        MicStatus::Failed => Some("The microphone could not start. Try again."),
        MicStatus::Unsupported => {
            Some("This page cannot reach a microphone here: it needs a secure connection.")
        }
        _ => None,
    }
}

fn mic_announcement_of(status: MicStatus) -> &'static str {
    match status {
        MicStatus::Starting => "Asking for the microphone",
        MicStatus::On => "Microphone on, the orb follows your voice",
        MicStatus::Off => "",
        _ => problem_of(status).unwrap_or_default(),
    }
}

fn mic_key_of(status: MicStatus) -> &'static str {
    match status {
        MicStatus::On => "stop",
        MicStatus::Starting => "starting",
        _ => "use",
    }
}

fn mic_label_of(status: MicStatus) -> &'static str {
    match status {
        MicStatus::On => "Stop microphone",
        MicStatus::Starting => "Asking for access",
        _ => "Use microphone",
    }
}

fn mic_icon_of(status: MicStatus) -> AnyView {
    match status {
        MicStatus::On => view! { <MicOffIcon /> }.into_any(),
        MicStatus::Starting => view! { <LoaderIcon class="animate-spin" /> }.into_any(),
        _ => view! { <MicIcon /> }.into_any(),
    }
}

fn status_word_of(status: MicStatus) -> &'static str {
    match status {
        MicStatus::Off => "off",
        MicStatus::Starting => "starting",
        MicStatus::On => "on",
        MicStatus::Refused => "refused",
        MicStatus::Missing => "missing",
        MicStatus::Failed => "failed",
        MicStatus::Unsupported => "unsupported",
    }
}

fn source_word_of(status: MicStatus) -> &'static str {
    if status == MicStatus::On {
        return "Your microphone";
    }
    "Simulated voice"
}

fn problem_view(status: MicStatus) -> Option<AnyView> {
    let problem = problem_of(status)?;
    let shown = view! {
        <p class="text-muted-foreground flex items-start justify-center gap-2 px-2 text-center text-xs leading-5 text-balance">
            <CircleAlertIcon class="text-warning-foreground mt-0.5 size-3.5 shrink-0" />
            {problem}
        </p>
    };
    Some(shown.into_any())
}

/// A voice orb that shows what an agent is doing (idle, listening, thinking
/// or speaking), driven by a simulated voice or by the microphone once it
/// is allowed.
#[component]
pub fn Voice01() -> impl IntoView {
    let state = RwSignal::new(START_STATE);
    let microphone = use_microphone_level();
    let status = microphone.status;
    let steps = vec![
        AutoplayStep::new(STATE_HOLD_MS, move || state.set(VoiceState::Thinking)),
        AutoplayStep::new(STATE_HOLD_MS, move || state.set(VoiceState::Speaking)),
        AutoplayStep::new(STATE_HOLD_MS, move || state.set(VoiceState::Idle)),
    ];
    let options = AutoplayOptions::new()
        .loop_after(STATE_HOLD_MS)
        .on_reset(move || state.set(START_STATE));
    let autoplay = use_autoplay::<Div>(steps, options);
    use_kept_height(autoplay.node_ref);
    let is_autoplaying = autoplay.is_autoplaying;
    let toggle_microphone = move |_: leptos::ev::MouseEvent| {
        let is_on = status.get_untracked() == MicStatus::On;
        if is_on {
            microphone.stop();
            return;
        }
        state.set(VoiceState::Listening);
        spawn_local(microphone.start());
    };
    let choose = Callback::new(move |value: String| state.set(state_of(&value)));
    let word = Signal::derive(move || word_of(state.get()).to_string());
    let value = Signal::derive(move || value_of(state.get()).to_string());
    let status_key = Signal::derive(move || status_word_of(status.get()).to_string());
    let button_key = Signal::derive(move || mic_key_of(status.get()).to_string());
    let is_starting = Signal::derive(move || status.get() == MicStatus::Starting);
    let source_word = move || source_word_of(status.get());
    let button_look = move || {
        let current = status.get();
        view! {
            <span class="flex items-center gap-1.5">
                {mic_icon_of(current)}
                {mic_label_of(current)}
            </span>
        }
    };
    let problem = move || problem_view(status.get());
    let message = Signal::derive(move || {
        let state_word = word_of(state.get());
        let mic_announcement = mic_announcement_of(status.get());
        let announcement = format!("{state_word}. {mic_announcement}");
        let demonstrating = is_autoplaying.get();
        spoken_unless(demonstrating, &announcement).to_string()
    });
    view! {
        <div node_ref=autoplay.node_ref class="flex w-full max-w-[22rem] flex-col items-center gap-4">
            <div class="bg-card hairline-ring ring-border flex w-full flex-col items-center gap-3 rounded-xl px-4 pt-6 pb-4 shadow-[0_1px_2px_rgb(0_0_0/0.04)]">
                <VoiceOrb state=state microphone=microphone />
                <div class="flex flex-col items-center gap-0.5">
                    <p class="text-sm font-medium">
                        <WordRoll text=word labels=state_labels() />
                    </p>
                    <p class="text-muted-foreground text-xs">
                        <Swap swap_key=status_key>{source_word}</Swap>
                    </p>
                </div>
                <Segments
                    value=value
                    segments=segments()
                    on_value_change=choose
                    label="Voice state"
                    class="w-full max-w-[19rem]"
                />
            </div>
            <div class="flex w-full flex-col items-center gap-2">
                <Button
                    variant=ButtonVariant::Outline
                    size=ButtonSize::Sm
                    disabled=is_starting
                    focusable_when_disabled=true
                    on_click=toggle_microphone
                >
                    <AnimatedSize r#as=AnimatedSizeAs::Span axis=SizeAxis::Width content_class="flex items-center">
                        <Swap swap_key=button_key>{button_look}</Swap>
                    </AnimatedSize>
                </Button>
                <AnimatedSize class="w-full">{problem}</AnimatedSize>
            </div>
            <LiveRegion message=message />
        </div>
    }
}
