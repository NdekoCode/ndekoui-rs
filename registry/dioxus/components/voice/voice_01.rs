use std::sync::atomic::{AtomicU64, Ordering};

use dioxus::document::{Eval, EvalError};
use dioxus::prelude::*;
use ndekoui_dioxus::icons::{CircleAlertIcon, LoaderIcon, MicIcon, MicOffIcon};
use ndekoui_dioxus::use_prefers_reduced_motion;

use crate::components::core::word_roll::WordRoll;
use crate::components::hooks::use_autoplay::{AutoplayOptions, AutoplayStep, use_autoplay};
use crate::components::hooks::use_kept_height::use_kept_height;
use crate::components::lib::demonstration::spoken_unless;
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

const ORB_STYLE: &str = "width:176px;height:176px";

/// How long the demonstration stays in each state.
const STATE_HOLD_MS: f64 = 2400.0;

const START_STATE: VoiceState = VoiceState::Listening;

/// Where the script takes the mark of the canvas it draws on.
const MARK_SLOT: &str = "__MARK__";

/// Draws the orb on its canvas and runs the microphone, in the page, since
/// Dioxus desktop and mobile run Rust outside the webview. It moves while a
/// fifth of the canvas is on screen and motion is allowed, else it draws a
/// still frame. It receives `[kind, value]` messages: `state`, `still`,
/// `mic` (`start` or `stop`) and `close`, and sends the microphone's status.
const ORB_SCRIPT: &str = r#"
await new Promise(requestAnimationFrame);
const canvas = document.querySelector(`[data-ndekoui-orb="__MARK__"]`);
if (!canvas) {
  return;
}
const TAU = Math.PI * 2;
const SIZE = 176;
const BAR_COUNT = 72;
const TICK_COUNT = 120;
const LONG_TICK_EVERY = 10;
const BAR_WIDTH = 1.6;
const TICK_WIDTH = 1;
const ARC_WIDTH = 2.5;
const BASE_BAR_ALPHA = 0.24;
const TICK_ALPHA = 0.16;
const SPOKEN_ALPHA = 0.85;
const SPOKEN_REACH = 0.7;
const SWEEP_LIFT = 0.45;
const BREATH_HERTZ = 0.22;
const BREATH_DEPTH = 0.02;
const LEVEL_DEPTH = 0.03;
const BAR_DRIFT = 0.05;
const TICK_DRIFT = -0.1;
const SWEEP_SPEED = 1.6;
const SWEEP_WIDTH = 0.62;
const ARC_SPAN = 0.7;
const STATE_EASE_S = 0.22;
const ATTACK = 0.45;
const RELEASE = 0.12;
const COLOR_REFRESH_MS = 500;
const INPUT_SEED = 0.4;
const OUTPUT_SEED = 2.2;
const MIC_GAIN = 3.4;
const STATES = ['idle', 'listening', 'thinking', 'speaking'];

function waveAt(seconds, hertz, offset) {
  const angle = seconds * hertz * TAU + offset;
  return (Math.sin(angle) + 1) / 2;
}

function smoothStep(edgeStart, edgeEnd, value) {
  const progress = (value - edgeStart) / (edgeEnd - edgeStart);
  const bounded = Math.min(1, Math.max(0, progress));
  return bounded * bounded * (3 - 2 * bounded);
}

// The simulated voice of the speech envelope, as `speech_level_at` draws it.
function speechLevelAt(time, seed) {
  const seconds = time / 1000;
  const syllables = waveAt(seconds, 4.7, seed);
  const words = waveAt(seconds, 1.4, seed * 1.9);
  const phrases = waveAt(seconds, 0.31, seed * 0.7);
  const grain = waveAt(seconds, 11.3, seed * 3.1);
  const voiced = smoothStep(0.2, 0.45, phrases);
  const level = syllables * syllables * (0.35 + words * 0.65) * voiced * (0.85 + grain * 0.15);
  return Math.min(1, level * 1.25);
}

function oneHotOf(state) {
  const weights = {};
  for (const name of STATES) {
    weights[name] = Number(state === name);
  }
  return weights;
}

function paletteOf(element) {
  const styles = getComputedStyle(element);
  const primary = styles.getPropertyValue('--primary').trim();
  const foreground = styles.getPropertyValue('--foreground').trim();
  const fallback = styles.color;
  return { primary: primary || fallback, foreground: foreground || fallback };
}

function geometryOf(size) {
  const disc = size * 0.235;
  return {
    size,
    centre: size / 2,
    disc,
    ringStart: disc + size * 0.055,
    restLength: size * 0.022,
    maxLength: size * 0.125,
    tickRing: size * 0.455,
    tickLength: size * 0.012,
    longTickLength: size * 0.028,
  };
}

function angleOfBar(index, seconds) {
  return (index / BAR_COUNT) * TAU + seconds * BAR_DRIFT - Math.PI / 2;
}

function angleOfTick(index, seconds) {
  return (index / TICK_COUNT) * TAU + seconds * TICK_DRIFT - Math.PI / 2;
}

function sweepAngleOf(seconds) {
  return seconds * SWEEP_SPEED - Math.PI / 2;
}

function shapeOf(index, seconds) {
  const wobble = Math.sin(index * 0.55 + seconds * 2.1);
  const ripple = Math.sin(index * 1.7 - seconds * 3.3);
  const lifted = (wobble * 0.6 + ripple * 0.4 + 1) / 2;
  return 0.35 + lifted * 0.65;
}

function angularDistance(first, second) {
  const wrapped = Math.abs(first - second) % TAU;
  return Math.min(wrapped, TAU - wrapped);
}

function sweepOf(barAngle, seconds) {
  const distance = angularDistance(barAngle, sweepAngleOf(seconds));
  const bounded = Math.max(0, 1 - distance / SWEEP_WIDTH);
  return bounded * bounded;
}

function discScaleOf(frame) {
  const breath = Math.sin(frame.seconds * TAU * BREATH_HERTZ) * BREATH_DEPTH;
  const calm = frame.weights.idle + frame.weights.thinking;
  const level = frame.weights.listening * frame.input + frame.weights.speaking * frame.output;
  return 1 + calm * breath + level * LEVEL_DEPTH;
}

function tickLengthOf(index, geometry) {
  if (index % LONG_TICK_EVERY === 0) {
    return geometry.longTickLength;
  }
  return geometry.tickLength;
}

function barEndOf(index, angle, frame, geometry) {
  const shape = shapeOf(index, frame.seconds);
  const sweep = sweepOf(angle, frame.seconds) * frame.weights.thinking;
  const heard = frame.weights.listening * frame.input * shape;
  const spoken = frame.weights.speaking * frame.output * SPOKEN_REACH * shape;
  const reach = heard + spoken + sweep * SWEEP_LIFT;
  return geometry.ringStart + geometry.restLength + reach * geometry.maxLength;
}

function addSpoke(context, centre, angle, from, to) {
  const cos = Math.cos(angle);
  const sin = Math.sin(angle);
  context.moveTo(centre + cos * from, centre + sin * from);
  context.lineTo(centre + cos * to, centre + sin * to);
}

function drawTicks(context, geometry, seconds, palette) {
  context.globalAlpha = TICK_ALPHA;
  context.strokeStyle = palette.foreground;
  context.lineWidth = TICK_WIDTH;
  context.beginPath();
  for (let index = 0; index < TICK_COUNT; index += 1) {
    const angle = angleOfTick(index, seconds);
    const end = geometry.tickRing + tickLengthOf(index, geometry);
    addSpoke(context, geometry.centre, angle, geometry.tickRing, end);
  }
  context.stroke();
}

function drawBars(context, geometry, frame, palette) {
  context.lineWidth = BAR_WIDTH;
  context.beginPath();
  for (let index = 0; index < BAR_COUNT; index += 1) {
    const angle = angleOfBar(index, frame.seconds);
    const end = barEndOf(index, angle, frame, geometry);
    addSpoke(context, geometry.centre, angle, geometry.ringStart, end);
  }
  context.globalAlpha = BASE_BAR_ALPHA;
  context.strokeStyle = palette.foreground;
  context.stroke();
  const spokenAlpha = frame.weights.speaking * SPOKEN_ALPHA;
  if (spokenAlpha < 0.01) {
    return;
  }
  context.globalAlpha = spokenAlpha;
  context.strokeStyle = palette.primary;
  context.stroke();
}

function drawLitBars(context, geometry, frame, palette) {
  const strength = frame.weights.thinking;
  if (strength < 0.01) {
    return;
  }
  context.lineWidth = BAR_WIDTH;
  context.strokeStyle = palette.primary;
  for (let index = 0; index < BAR_COUNT; index += 1) {
    const angle = angleOfBar(index, frame.seconds);
    const sweep = sweepOf(angle, frame.seconds) * strength;
    if (sweep < 0.01) {
      continue;
    }
    const end = barEndOf(index, angle, frame, geometry);
    context.globalAlpha = sweep;
    context.beginPath();
    addSpoke(context, geometry.centre, angle, geometry.ringStart, end);
    context.stroke();
  }
}

function drawThinkingArc(context, geometry, frame, palette) {
  const strength = frame.weights.thinking;
  if (strength < 0.01) {
    return;
  }
  const head = sweepAngleOf(frame.seconds);
  const radius = geometry.tickRing + geometry.longTickLength / 2;
  context.globalAlpha = strength;
  context.strokeStyle = palette.primary;
  context.lineWidth = ARC_WIDTH;
  context.beginPath();
  context.arc(geometry.centre, geometry.centre, radius, head - ARC_SPAN, head);
  context.stroke();
}

function drawDisc(context, geometry, frame, palette) {
  const radius = geometry.disc * discScaleOf(frame);
  context.globalAlpha = 1;
  context.fillStyle = palette.primary;
  context.beginPath();
  context.arc(geometry.centre, geometry.centre, radius, 0, TAU);
  context.fill();
}

function drawOrb(context, geometry, frame, palette) {
  context.clearRect(0, 0, geometry.size, geometry.size);
  context.lineCap = 'round';
  drawTicks(context, geometry, frame.seconds, palette);
  drawBars(context, geometry, frame, palette);
  drawLitBars(context, geometry, frame, palette);
  drawThinkingArc(context, geometry, frame, palette);
  drawDisc(context, geometry, frame, palette);
}

function followOf(current, target) {
  const gap = target - current;
  if (gap > 0) {
    return current + gap * ATTACK;
  }
  return current + gap * RELEASE;
}

function sizeCanvas() {
  const ratio = window.devicePixelRatio || 1;
  const pixels = Math.round(SIZE * ratio);
  if (canvas.width !== pixels) {
    canvas.width = pixels;
    canvas.height = pixels;
  }
  const context = canvas.getContext('2d');
  context?.setTransform(ratio, 0, 0, ratio, 0, 0);
  return context;
}

let state = 'listening';
let isStill = true;
let isInView = false;
let frame = 0;
let session = null;
let attempt = 0;

function readLevel() {
  if (!session) {
    return undefined;
  }
  session.analyser.getByteTimeDomainData(session.samples);
  let sum = 0;
  for (const sample of session.samples) {
    const centred = (sample - 128) / 128;
    sum += centred * centred;
  }
  const rms = Math.sqrt(sum / session.samples.length);
  return Math.min(1, rms * MIC_GAIN);
}

function drawStill() {
  const context = sizeCanvas();
  if (!context) {
    return;
  }
  const still = { weights: oneHotOf(state), input: 0.55, output: 0.5, seconds: 0.4 };
  drawOrb(context, geometryOf(SIZE), still, paletteOf(canvas));
}

function startLoop() {
  const context = sizeCanvas();
  if (!context) {
    return;
  }
  const geometry = geometryOf(SIZE);
  const weights = oneHotOf(state);
  const shown = { weights, input: 0, output: 0, seconds: 0 };
  let palette = paletteOf(canvas);
  let paletteAt = performance.now();
  let last = performance.now();
  const startedAt = last;
  function draw(now) {
    const step = Math.min(0.05, (now - last) / 1000);
    last = now;
    const elapsed = now - startedAt;
    const amount = 1 - Math.exp(-step / STATE_EASE_S);
    const target = oneHotOf(state);
    for (const name of STATES) {
      weights[name] += (target[name] - weights[name]) * amount;
    }
    const heard = readLevel() ?? speechLevelAt(elapsed, INPUT_SEED);
    const spoken = speechLevelAt(elapsed, OUTPUT_SEED);
    shown.input = followOf(shown.input, heard);
    shown.output = followOf(shown.output, spoken);
    shown.seconds = elapsed / 1000;
    if (now - paletteAt > COLOR_REFRESH_MS) {
      palette = paletteOf(canvas);
      paletteAt = now;
    }
    drawOrb(context, geometry, shown, palette);
    frame = requestAnimationFrame(draw);
  }
  frame = requestAnimationFrame(draw);
}

function stopLoop() {
  cancelAnimationFrame(frame);
  frame = 0;
}

function follow() {
  const isLive = isInView && !isStill;
  if (isLive) {
    if (!frame) {
      startLoop();
    }
    return;
  }
  stopLoop();
  drawStill();
}

const observer = new IntersectionObserver((entries) => {
  const latest = entries.at(-1);
  if (!latest) {
    return;
  }
  isInView = latest.isIntersecting;
  follow();
}, { threshold: 0.2 });
observer.observe(canvas);

function stopTracks(stream) {
  for (const track of stream.getTracks()) {
    track.stop();
  }
}

function release() {
  attempt += 1;
  const current = session;
  session = null;
  if (current) {
    stopTracks(current.stream);
    void current.context.close();
  }
}

function statusOfError(error) {
  if (!(error instanceof DOMException)) {
    return 'failed';
  }
  if (error.name === 'NotAllowedError' || error.name === 'SecurityError') {
    return 'refused';
  }
  if (error.name === 'NotFoundError' || error.name === 'OverconstrainedError') {
    return 'missing';
  }
  return 'failed';
}

async function startMicrophone() {
  const devices = navigator.mediaDevices;
  if (!devices || typeof devices.getUserMedia !== 'function') {
    dioxus.send('unsupported');
    return;
  }
  release();
  const token = attempt;
  dioxus.send('starting');
  try {
    const stream = await devices.getUserMedia({ audio: true });
    const context = new AudioContext();
    if (token !== attempt) {
      stopTracks(stream);
      void context.close();
      return;
    }
    await context.resume();
    const source = context.createMediaStreamSource(stream);
    const analyser = context.createAnalyser();
    analyser.fftSize = 512;
    source.connect(analyser);
    const samples = new Uint8Array(analyser.fftSize);
    session = { stream, context, analyser, samples };
    dioxus.send('on');
  } catch (error) {
    if (token !== attempt) {
      return;
    }
    dioxus.send(statusOfError(error));
  }
}

while (true) {
  const [kind, value] = await dioxus.recv();
  if (kind === 'close') {
    observer.disconnect();
    stopLoop();
    release();
    return;
  }
  if (kind === 'state') {
    state = value;
    if (!frame) {
      drawStill();
    }
  }
  if (kind === 'still') {
    isStill = value === 'true';
    follow();
  }
  if (kind === 'mic' && value === 'start') {
    void startMicrophone();
  }
  if (kind === 'mic' && value === 'stop') {
    release();
  }
}
"#;

/// The number of the next orb drawn.
static NEXT_ORB: AtomicU64 = AtomicU64::new(0);

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MicStatus {
    Off,
    Starting,
    On,
    Refused,
    Missing,
    Failed,
    Unsupported,
}

fn word_of(state: VoiceState) -> &'static str {
    match state {
        VoiceState::Idle => "Idle",
        VoiceState::Listening => "Listening",
        VoiceState::Thinking => "Thinking",
        VoiceState::Speaking => "Speaking",
    }
}

pub fn value_of(state: VoiceState) -> &'static str {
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

pub fn still_word_of(is_still: bool) -> &'static str {
    if is_still {
        return "true";
    }
    "false"
}

fn status_of_word(word: &str) -> MicStatus {
    match word {
        "starting" => MicStatus::Starting,
        "on" => MicStatus::On,
        "refused" => MicStatus::Refused,
        "missing" => MicStatus::Missing,
        "failed" => MicStatus::Failed,
        "unsupported" => MicStatus::Unsupported,
        _ => MicStatus::Off,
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

fn mic_icon_of(status: MicStatus) -> Element {
    match status {
        MicStatus::On => rsx! {
            MicOffIcon {}
        },
        MicStatus::Starting => rsx! {
            LoaderIcon { class: "animate-spin" }
        },
        _ => rsx! {
            MicIcon {}
        },
    }
}

fn source_word_of(status: MicStatus) -> &'static str {
    if status == MicStatus::On {
        return "Your microphone";
    }
    "Simulated voice"
}

fn next_orb_number() -> u64 {
    NEXT_ORB.fetch_add(1, Ordering::Relaxed)
}

async fn listen(mut status: Signal<MicStatus>, mut script: Eval) {
    loop {
        let received = script.recv::<String>().await;
        match received {
            Ok(word) => status.set(status_of_word(&word)),
            Err(EvalError::Finished | EvalError::Unsupported) => return,
            Err(_) => continue,
        }
    }
}

/// The page script that draws the orb and runs the microphone: write
/// `"data-ndekoui-orb": orb.mark()` on the canvas and hand its `onmounted`
/// event to `on_mounted`.
#[derive(Clone, Copy, PartialEq)]
pub struct OrbScript {
    number: u64,
    is_mounted: Signal<bool>,
    script: CopyValue<Option<Eval>>,
}

impl OrbScript {
    /// The value of the canvas' `data-ndekoui-orb` attribute. It comes once
    /// the canvas has mounted, so the server render matches React's.
    fn mark(&self) -> Option<String> {
        let is_mounted = self.is_mounted;
        let has_mounted = is_mounted();
        if !has_mounted {
            return None;
        }
        let number = self.number;
        Some(number.to_string())
    }

    fn on_mounted(&self, _event: MountedEvent) {
        let mut is_mounted = self.is_mounted;
        is_mounted.set(true);
    }

    pub fn has_mounted(&self) -> bool {
        let is_mounted = self.is_mounted;
        is_mounted()
    }

    /// Starts the script once, and passes the microphone's status it sends
    /// to `status`.
    pub fn start(&self, status: Signal<MicStatus>) {
        let is_running = self.script.peek().is_some();
        if is_running {
            return;
        }
        let mark = self.number.to_string();
        let source = ORB_SCRIPT.replace(MARK_SLOT, &mark);
        let script = document::eval(&source);
        let mut kept = self.script;
        kept.set(Some(script));
        spawn(listen(status, script));
    }

    pub fn send(&self, kind: &str, value: &str) {
        let script = *self.script.peek();
        let Some(script) = script else {
            return;
        };
        let _ = script.send((kind, value));
    }
}

pub fn use_orb_script() -> OrbScript {
    let number = use_hook(next_orb_number);
    let is_mounted = use_signal(|| false);
    let script = use_hook(|| CopyValue::new(None::<Eval>));
    let orb = OrbScript {
        number,
        is_mounted,
        script,
    };
    use_drop(move || orb.send("close", ""));
    orb
}

/// A canvas orb: a disc that breathes, a ring of bars that follows the
/// voice, and a fine ring of ticks that turns the other way. Its script
/// moves it only on screen and without reduced motion, else it shows a
/// still frame.
#[component]
pub fn VoiceOrb(orb: OrbScript) -> Element {
    rsx! {
        canvas {
            "aria-hidden": "true",
            style: ORB_STYLE,
            class: "block",
            "data-ndekoui-orb": orb.mark(),
            onmounted: move |event| orb.on_mounted(event),
        }
    }
}

/// A voice orb that shows what an agent is doing (idle, listening, thinking
/// or speaking), driven by a simulated voice or by the microphone once it
/// is allowed.
#[component]
pub fn Voice01() -> Element {
    let mut state = use_signal(|| START_STATE);
    let mut status = use_signal(|| MicStatus::Off);
    let orb = use_orb_script();
    let should_reduce_motion = use_prefers_reduced_motion();
    // Effects run once the page has the render, and never on the server.
    use_effect(move || {
        let shown = state();
        let is_still = should_reduce_motion();
        let has_mounted = orb.has_mounted();
        if !has_mounted {
            return;
        }
        orb.start(status);
        orb.send("state", value_of(shown));
        orb.send("still", still_word_of(is_still));
    });
    let autoplay = use_autoplay(
        vec![
            AutoplayStep::new(STATE_HOLD_MS, move || state.set(VoiceState::Thinking)),
            AutoplayStep::new(STATE_HOLD_MS, move || state.set(VoiceState::Speaking)),
            AutoplayStep::new(STATE_HOLD_MS, move || state.set(VoiceState::Idle)),
        ],
        AutoplayOptions::new()
            .loop_after(STATE_HOLD_MS)
            .on_reset(move || state.set(START_STATE)),
    );
    let kept = use_kept_height();
    let toggle_microphone = move |_| {
        let is_on = *status.peek() == MicStatus::On;
        if is_on {
            orb.send("mic", "stop");
            status.set(MicStatus::Off);
            return;
        }
        state.set(VoiceState::Listening);
        orb.send("mic", "start");
    };
    let choose = move |value: String| state.set(state_of(&value));
    let current_state = state();
    let current_status = status();
    let is_starting = current_status == MicStatus::Starting;
    let state_word = word_of(current_state);
    let mic_announcement = mic_announcement_of(current_status);
    let announcement = format!("{state_word}. {mic_announcement}");
    let is_autoplaying = autoplay.is_autoplaying();
    let message = spoken_unless(is_autoplaying, &announcement).to_string();
    let source_word = source_word_of(current_status);
    let mic_label = mic_label_of(current_status);
    let problem = problem_of(current_status);
    rsx! {
        div {
            class: "flex w-full max-w-[22rem] flex-col items-center gap-4",
            "data-ndekoui-autoplay": autoplay.mark(),
            "data-ndekoui-kept-height": kept.mark(),
            onmounted: move |event| {
                autoplay.on_mounted(event.clone());
                kept.on_mounted(event);
            },
            div { class: "bg-card hairline-ring ring-border flex w-full flex-col items-center gap-3 rounded-xl px-4 pt-6 pb-4 shadow-[0_1px_2px_rgb(0_0_0/0.04)]",
                VoiceOrb { orb }
                div { class: "flex flex-col items-center gap-0.5",
                    p { class: "text-sm font-medium",
                        WordRoll { text: state_word, labels: state_labels() }
                    }
                    p { class: "text-muted-foreground text-xs",
                        Swap { swap_key: status_word_of(current_status), "{source_word}" }
                    }
                }
                Segments {
                    value: value_of(current_state),
                    segments: segments(),
                    on_value_change: choose,
                    label: "Voice state",
                    class: "w-full max-w-[19rem]",
                }
            }
            div { class: "flex w-full flex-col items-center gap-2",
                Button {
                    variant: ButtonVariant::Outline,
                    size: ButtonSize::Sm,
                    disabled: is_starting,
                    focusable_when_disabled: true,
                    onclick: toggle_microphone,
                    AnimatedSize {
                        r#as: AnimatedSizeAs::Span,
                        axis: SizeAxis::Width,
                        content_class: "flex items-center",
                        Swap { swap_key: mic_key_of(current_status),
                            span { class: "flex items-center gap-1.5",
                                {mic_icon_of(current_status)}
                                "{mic_label}"
                            }
                        }
                    }
                }
                AnimatedSize { class: "w-full",
                    if let Some(problem) = problem {
                        p { class: "text-muted-foreground flex items-start justify-center gap-2 px-2 text-center text-xs leading-5 text-balance",
                            CircleAlertIcon { class: "text-warning-foreground mt-0.5 size-3.5 shrink-0" }
                            "{problem}"
                        }
                    }
                }
            }
            LiveRegion { message }
        }
    }
}
