use dioxus::core::Task;
use dioxus::document::Eval;
use dioxus::prelude::*;
use ndekoui_dioxus::icons::{MicIcon, PhoneOffIcon};
use ndekoui_dioxus::time::wait_ms;

use crate::components::motion_word_roll::WordRoll;
use crate::components::use_agent_run::use_document_visible;
use crate::components::use_autoplay::{AutoplayOptions, AutoplayStep, use_autoplay};
use crate::components::use_kept_height::use_kept_height;
use crate::components::demonstration::{
    PRESS_LEAD_MS, hold, pressed_quiet_of, pressed_solid_of, spoken_unless, use_press,
};
use crate::components::animated_size::{AnimatedSize, AnimatedSizeAs, SizeAxis};
use crate::components::button::{Button, ButtonVariant};
use crate::components::chat_motion::Swap;
use crate::components::live_region::LiveRegion;

use self::parts::canvas::CANVAS_JS;
use self::parts::particle_field::PARTICLE_FIELD_JS;
use self::parts::use_play_while_seen::use_play_while_seen;
use self::parts::voice_state::{
    VOICE_STATE_JS, VoiceState, voice_state_key_of, voice_state_labels, voice_state_word_of,
};

const ORB_STYLE: &str = "width:200px;height:200px";

const PRESS_LEAD: f64 = PRESS_LEAD_MS as f64;

/// Listens, thinks and speaks once, then listens again before the
/// demonstration ends the call.
const CALL_MS: f64 = 9300.0;

const CALL: &str = "call";

/// What tells the script the sphere goes away.
const CLOSE: &str = "close";

/// Draws the sphere on the canvas the selector finds: one still frame,
/// again when the state or the theme changes, while it does not play;
/// every frame while it plays, easing towards the state it is told and
/// skipping a frame younger than 15ms, with a long stall moving the
/// springs by 50ms at most. It takes `[state, isPlaying]` messages and
/// `close`.
const ORB: &str = r#"
await new Promise(requestAnimationFrame);
const canvas = document.querySelector(`__SELECTOR__`);
if (!canvas) {
  return;
}
__CANVAS__
__VOICE_STATE__
__PARTICLE_FIELD__
const SIZE = 200;
const STATE_EASE_S = 0.25;
const MIN_FRAME_MS = 15;
const MAX_STEP_S = 0.05;
function paletteOf(surface) {
  return {
    primary: tokenOf(surface, "--primary"),
    foreground: tokenOf(surface, "--foreground"),
  };
}
let field = null;
function fieldOf() {
  if (field === null) {
    field = createField();
  }
  return field;
}
let state = null;
let isPlaying = false;
function showStill() {
  const pen = penOf(canvas, SIZE);
  if (!pen) {
    return null;
  }
  const shown = fieldOf();
  const geometry = geometryOf(SIZE);
  const frame = stillFrameOf(state);
  function drawStill() {
    const palette = paletteOf(canvas);
    drawField(pen, geometry, shown, frame, palette);
  }
  settleField(shown, frame);
  drawStill();
  return watchTheme(drawStill);
}
function play() {
  const pen = penOf(canvas, SIZE);
  if (!pen) {
    return null;
  }
  const shown = fieldOf();
  const geometry = geometryOf(SIZE);
  const weights = oneHotOf(state);
  const frame = { weights, level: 0, seconds: 0 };
  let palette = paletteOf(canvas);
  const stopWatching = watchTheme(() => {
    palette = paletteOf(canvas);
  });
  const startedAt = performance.now();
  let last = startedAt;
  let handle = 0;
  function draw(now) {
    handle = requestAnimationFrame(draw);
    const sinceLast = now - last;
    if (sinceLast < MIN_FRAME_MS) {
      return;
    }
    last = now;
    const step = Math.min(MAX_STEP_S, sinceLast / 1000);
    const elapsed = now - startedAt;
    const stateEase = 1 - Math.exp(-step / STATE_EASE_S);
    easeWeights(weights, oneHotOf(state), stateEase);
    const target = levelOf(weights, elapsed);
    frame.level = followLevel(frame.level, target, step);
    frame.seconds = elapsed / 1000;
    stepField(shown, frame, step);
    drawField(pen, geometry, shown, frame, palette);
  }
  handle = requestAnimationFrame(draw);
  return () => {
    cancelAnimationFrame(handle);
    stopWatching();
  };
}
let stop = null;
for (;;) {
  const message = await dioxus.recv();
  if (message === "close") {
    break;
  }
  const [nextState, nextPlaying] = message;
  const playingChanged = nextPlaying !== isPlaying;
  const stillChanged = !nextPlaying && nextState !== state;
  state = nextState;
  isPlaying = nextPlaying;
  const shouldRestart = playingChanged || stillChanged;
  if (!shouldRestart) {
    continue;
  }
  stop?.();
  if (isPlaying) {
    stop = play();
  } else {
    stop = showStill();
  }
}
stop?.();
"#;

fn orb_script_of(selector: &str) -> String {
    let script = ORB.replace("__SELECTOR__", selector);
    let script = script.replace("__CANVAS__", CANVAS_JS);
    let script = script.replace("__VOICE_STATE__", VOICE_STATE_JS);
    script.replace("__PARTICLE_FIELD__", PARTICLE_FIELD_JS)
}

/// Tells the running script the state and whether the sphere plays, when
/// either changed since it was last told.
fn tell(
    script: CopyValue<Option<Eval>>,
    mut told: CopyValue<Option<(VoiceState, bool)>>,
    now: (VoiceState, bool),
) {
    let running = *script.peek();
    let Some(running) = running else {
        return;
    };
    let last = *told.peek();
    if last == Some(now) {
        return;
    }
    let (state, is_playing) = now;
    let key = voice_state_key_of(state);
    let _ = running.send((key, is_playing));
    told.set(Some(now));
}

/// A sphere of particles that turns, breathes and swells with the voice:
/// neutral while it listens, in the brand colour while the agent speaks.
/// It draws only while someone can see it, and holds one still frame
/// under reduced motion. The page script draws it.
#[component]
fn ParticleOrb(state: VoiceState) -> Element {
    let seen = use_play_while_seen();
    let script = use_hook(|| CopyValue::new(None::<Eval>));
    let told = use_hook(|| CopyValue::new(None::<(VoiceState, bool)>));
    use_drop(move || {
        let running = *script.peek();
        if let Some(running) = running {
            let _ = running.send(CLOSE);
        }
    });
    let has_mounted = seen.mark().is_some();
    let is_started = script.peek().is_some();
    if has_mounted && !is_started {
        let source = orb_script_of(&seen.selector());
        let started = document::eval(&source);
        let mut kept = script;
        kept.set(Some(started));
    }
    tell(script, told, (state, seen.is_playing));
    rsx! {
        canvas {
            "aria-hidden": "true",
            style: ORB_STYLE,
            class: "block",
            "data-ndekoui-seen": seen.mark(),
            onmounted: move |event| seen.on_mounted(event),
        }
    }
}

/// The two looks of the call button.
#[derive(Clone, Copy, PartialEq)]
enum CallKey {
    Start,
    End,
}

fn call_key_of(is_calling: bool) -> CallKey {
    if is_calling {
        return CallKey::End;
    }
    CallKey::Start
}

fn key_name_of(key: CallKey) -> &'static str {
    match key {
        CallKey::Start => "start",
        CallKey::End => "end",
    }
}

fn variant_of(key: CallKey) -> ButtonVariant {
    match key {
        CallKey::Start => ButtonVariant::Default,
        CallKey::End => ButtonVariant::Outline,
    }
}

fn call_view_of(key: CallKey) -> Element {
    match key {
        CallKey::Start => rsx! {
            span { class: "flex items-center gap-1.5",
                MicIcon {}
                "Start talking"
            }
        },
        CallKey::End => rsx! {
            span { class: "flex items-center gap-1.5",
                PhoneOffIcon {}
                "End call"
            }
        },
    }
}

fn press_class_of(is_calling: bool, is_pressed: bool) -> &'static str {
    if is_calling {
        return pressed_quiet_of(is_pressed);
    }
    pressed_solid_of(is_pressed)
}

fn turn_ms_of(state: VoiceState) -> u64 {
    match state {
        VoiceState::Idle => 0,
        VoiceState::Listening => 2800,
        VoiceState::Thinking => 1900,
        VoiceState::Speaking => 3200,
    }
}

fn next_state_of(state: VoiceState) -> VoiceState {
    match state {
        VoiceState::Idle => VoiceState::Idle,
        VoiceState::Listening => VoiceState::Thinking,
        VoiceState::Thinking => VoiceState::Speaking,
        VoiceState::Speaking => VoiceState::Listening,
    }
}

fn stop(mut task: CopyValue<Option<Task>>) {
    let running = task.take();
    if let Some(running) = running {
        running.cancel();
    }
}

/// Moves the call to its next turn once the current one has lasted.
async fn take_turn(current: VoiceState, mut state: Signal<VoiceState>) {
    wait_ms(turn_ms_of(current)).await;
    state.set(next_state_of(current));
}

/// A voice call with an agent: a sphere of particles listens, thinks and
/// speaks in turn, with its state rolling under it and a button to start
/// or end the call.
#[component]
pub fn Voice04() -> Element {
    let mut state = use_signal(|| VoiceState::Idle);
    let (pressed, press) = use_press::<&'static str>();
    let is_tab_visible = use_document_visible();
    let autoplay = use_autoplay(
        vec![
            AutoplayStep::new(1500.0, move || press.call(CALL)),
            AutoplayStep::new(PRESS_LEAD, move || state.set(VoiceState::Listening)),
            AutoplayStep::new(CALL_MS, move || press.call(CALL)),
            AutoplayStep::new(PRESS_LEAD, move || state.set(VoiceState::Idle)),
            AutoplayStep::new(2200.0, hold),
        ],
        AutoplayOptions::new()
            .loop_after(700.0)
            .on_reset(move || state.set(VoiceState::Idle)),
    );
    let kept = use_kept_height();
    let turn = use_hook(|| CopyValue::new(None::<Task>));
    use_drop(move || stop(turn));
    use_effect(move || {
        let current = state();
        let in_view = autoplay.is_in_view();
        let tab_visible = is_tab_visible();
        let is_on_screen = in_view && tab_visible;
        let is_calling = current != VoiceState::Idle;
        stop(turn);
        let should_turn = is_calling && is_on_screen;
        if !should_turn {
            return;
        }
        let task = spawn(take_turn(current, state));
        let mut kept_turn = turn;
        kept_turn.set(Some(task));
    });
    let shown = state();
    let is_calling = shown != VoiceState::Idle;
    let key = call_key_of(is_calling);
    let word = voice_state_word_of(shown);
    let message = spoken_unless(autoplay.is_autoplaying(), word).to_string();
    let is_pressed = pressed() == Some(CALL);
    let button_class = press_class_of(is_calling, is_pressed);
    let toggle_call = move |_| {
        if is_calling {
            state.set(VoiceState::Idle);
            return;
        }
        state.set(VoiceState::Listening);
    };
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
                ParticleOrb { state: shown }
                div { class: "flex flex-col items-center gap-0.5",
                    p { class: "text-sm font-medium",
                        WordRoll { text: word, labels: voice_state_labels() }
                    }
                    p { class: "text-muted-foreground text-xs", "Simulated voice" }
                }
                Button {
                    r#type: "button",
                    variant: variant_of(key),
                    onclick: toggle_call,
                    class: button_class,
                    AnimatedSize {
                        r#as: AnimatedSizeAs::Span,
                        axis: SizeAxis::Width,
                        content_class: "flex items-center",
                        Swap { swap_key: key_name_of(key), {call_view_of(key)} }
                    }
                }
            }
            LiveRegion { message }
        }
    }
}

/// The parts this component shares with others of its category.
pub mod parts;
