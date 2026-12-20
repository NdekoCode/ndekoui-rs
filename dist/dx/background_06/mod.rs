use dioxus::prelude::*;
use ndekoui_dioxus::{cn, use_prefers_reduced_motion};

use self::parts::demo_band::DemoBand;
use self::parts::hue::DEFAULT_HUE;
use self::parts::loops::{Scene, loops_js, use_scene};
use self::parts::math::clamp;
use self::parts::soft_field::soft_field_of;
use crate::components::use_autoplay::{AutoplayOptions, AutoplayStep, use_autoplay};
use crate::components::demonstration::{PRESS_LEAD_MS, pressed_quiet_of, use_press};
use crate::components::button::{Button, ButtonVariant};

/// The light rises from the foot of the band as a dome.
const DOME: &str = "ellipse 50% 100% at 50% 100%";

const HOST_CLASS: &str =
    "pointer-events-none absolute inset-0 overflow-hidden transition-colors duration-500";

/// A transform an element swings between, there and back, forever.
struct Swing {
    from: &'static str,
    to: &'static str,
    period_ms: f64,
}

/// A layer of light: its box, how strong it is, the drift of its box and
/// the breath of its light. Their periods differ, so the floor never moves
/// in step.
struct Layer {
    box_style: &'static str,
    strength: f64,
    drift: Swing,
    breath: Swing,
}

const LAYERS: [Layer; 2] = [
    Layer {
        box_style: "left:-10%;width:120%;height:72%",
        strength: 26.0,
        drift: Swing {
            from: "translateX(-3%)",
            to: "translateX(3%)",
            period_ms: 23000.0,
        },
        breath: Swing {
            from: "scaleY(1)",
            to: "scaleY(1.14)",
            period_ms: 9000.0,
        },
    },
    Layer {
        box_style: "left:22%;width:56%;height:92%",
        strength: 18.0,
        drift: Swing {
            from: "translateX(8%)",
            to: "translateX(-8%)",
            period_ms: 31000.0,
        },
        breath: Swing {
            from: "scaleY(0.94)",
            to: "scaleY(1.08)",
            period_ms: 13000.0,
        },
    },
];

/// A wave is a ring of the hue that grows from the foot of the band.
const WAVE_IMAGE: &str = "radial-gradient(ellipse 50% 100% at 50% 100%, transparent 58%, color-mix(in oklab, currentColor 30%, transparent) 80%, transparent)";

const WAVE_CLASS: &str = "absolute bottom-0 -ml-[70%] h-full w-[140%] origin-bottom opacity-0";

const WAVE_FRAMES: &str = r#"[{"transform":"scale(0.06)","opacity":0},{"opacity":1,"offset":0.18},{"transform":"scale(1)","opacity":0}]"#;

const WAVE_MS: f64 = 1600.0;

const WAVE_EASE: &str = "cubic-bezier(0.23, 1, 0.32, 1)";

/// Under reduced motion a wave does not grow: it shows in place and fades.
const STILL_WAVE_FRAMES: &str = r#"[{"transform":"scale(0.7)","opacity":0},{"transform":"scale(0.7)","opacity":1,"offset":0.3},{"transform":"scale(0.7)","opacity":0}]"#;

const STILL_WAVE_MS: f64 = 900.0;

/// The waves on the floor at once: a new one past this drops the oldest.
const MAX_WAVES: usize = 4;

/// Swings each layer and its light while the floor shows, and sends a
/// wave from each share of the width it receives. Waves go when the floor
/// stops showing.
const FLOOR_BODY: &str = r#"(host) => {
__HELPERS__
const layers = __LAYERS__;
const shouldReduceMotion = __REDUCE__;
const waves = new Map();
let isShowing = false;
function swingOf(element, [from, to, periodMs]) {
  const frames = [{ transform: from }, { transform: to }];
  return element.animate(frames, {
    duration: periodMs,
    direction: "alternate",
    easing: "ease-in-out",
    iterations: Infinity,
  });
}
function loopsOf() {
  const loops = [];
  layers.forEach(([drift, breath], index) => {
    const box = host.children.item(index);
    const light = box?.firstElementChild;
    if (!box || !light) {
      return;
    }
    loops.push(swingOf(box, drift), swingOf(light, breath));
  });
  return loops;
}
function dropWave(run) {
  waves.get(run)?.remove();
  waves.delete(run);
}
function dropOldest() {
  const oldest = waves.keys().next().value;
  if (!oldest) {
    return;
  }
  oldest.cancel();
  dropWave(oldest);
}
function dropAll() {
  for (const run of Array.from(waves.keys())) {
    run.cancel();
    dropWave(run);
  }
}
function sendWave(across) {
  if (waves.size >= __MAX_WAVES__) {
    dropOldest();
  }
  const wave = document.createElement("div");
  wave.className = "__WAVE_CLASS__";
  wave.style.left = `${across * 100}%`;
  wave.style.backgroundImage = "__WAVE_IMAGE__";
  host.append(wave);
  const run = wave.animate(__WAVE_FRAMES__, { duration: __WAVE_MS__, easing: "__WAVE_EASE__" });
  waves.set(run, wave);
  run.onfinish = () => dropWave(run);
}
let loops = [];
if (!shouldReduceMotion) {
  loops = loopsOf();
}
const stopLoops = runWhileShowing(host, loops, (isNowShowing) => {
  isShowing = isNowShowing;
  if (!isNowShowing) {
    dropAll();
  }
});
return {
  stop() {
    stopLoops();
    isShowing = false;
    dropAll();
  },
  receive(x) {
    if (!isShowing) {
      return;
    }
    sendWave(x);
  },
};
}"#;

fn light_of(strength: f64) -> String {
    let field = soft_field_of(DOME, strength);
    format!("background-image:{field}")
}

fn swing_of(swing: &Swing) -> String {
    format!("[\"{}\",\"{}\",{}]", swing.from, swing.to, swing.period_ms)
}

fn layer_of(layer: &Layer) -> String {
    let drift = swing_of(&layer.drift);
    let breath = swing_of(&layer.breath);
    format!("[{drift},{breath}]")
}

fn wave_frames_of(should_reduce_motion: bool) -> &'static str {
    if should_reduce_motion {
        return STILL_WAVE_FRAMES;
    }
    WAVE_FRAMES
}

fn wave_ms_of(should_reduce_motion: bool) -> f64 {
    if should_reduce_motion {
        return STILL_WAVE_MS;
    }
    WAVE_MS
}

fn body_of(should_reduce_motion: bool) -> String {
    let layers: Vec<String> = LAYERS.iter().map(layer_of).collect();
    let layers = layers.join(",");
    let layers = format!("[{layers}]");
    let reduce = should_reduce_motion.to_string();
    let helpers = loops_js();
    let body = FLOOR_BODY.replace("__HELPERS__", &helpers);
    let body = body.replace("__LAYERS__", &layers);
    let body = body.replace("__REDUCE__", &reduce);
    let max_waves = MAX_WAVES.to_string();
    let body = body.replace("__MAX_WAVES__", &max_waves);
    let body = body.replace("__WAVE_CLASS__", WAVE_CLASS);
    let body = body.replace("__WAVE_IMAGE__", WAVE_IMAGE);
    let frames = wave_frames_of(should_reduce_motion);
    let body = body.replace("__WAVE_FRAMES__", frames);
    let duration = wave_ms_of(should_reduce_motion);
    let duration = duration.to_string();
    let body = body.replace("__WAVE_MS__", &duration);
    body.replace("__WAVE_EASE__", WAVE_EASE)
}

/// What sends a wave across a light floor from outside it, as React's
/// imperative handle.
#[derive(Clone, Copy, PartialEq)]
struct LightFloorHandle {
    scene: CopyValue<Option<Scene>>,
}

impl LightFloorHandle {
    /// Sends a wave from `x`, a share of the width from 0 to 1. Nothing
    /// is sent while the floor does not show.
    fn pulse(&self, x: f64) {
        let scene = *self.scene.peek();
        let across = clamp(x, 0.0, 1.0);
        if let Some(scene) = scene {
            scene.send(across);
        }
    }
}

/// A handle for a light floor, kept for the life of the component.
fn use_light_floor_handle() -> LightFloorHandle {
    let scene = use_hook(|| CopyValue::new(None));
    LightFloorHandle { scene }
}

/// A side of the band a press comes from.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Side {
    Left,
    Centre,
    Right,
}

struct Spot {
    side: Side,
    label: &'static str,
    across: f64,
}

const SPOTS: [Spot; 3] = [
    Spot {
        side: Side::Left,
        label: "Pulse left",
        across: 0.2,
    },
    Spot {
        side: Side::Centre,
        label: "Pulse centre",
        across: 0.5,
    },
    Spot {
        side: Side::Right,
        label: "Pulse right",
        across: 0.8,
    },
];

const BETWEEN_PULSES_MS: f64 = 1700.0;

/// A floor of light that answers a press: each button sends a wave from
/// its side, and the band presses them in turn while nobody else does.
#[component]
pub fn Background06() -> Element {
    let floor = use_light_floor_handle();
    let (pressed, press) = use_press::<Side>();
    let mut steps = Vec::new();
    for spot in &SPOTS {
        let side = spot.side;
        let across = spot.across;
        steps.push(AutoplayStep::new(BETWEEN_PULSES_MS, move || {
            press.call(side)
        }));
        let lead = PRESS_LEAD_MS as f64;
        steps.push(AutoplayStep::new(lead, move || floor.pulse(across)));
    }
    let autoplay = use_autoplay(steps, AutoplayOptions::new().loop_after(0.0));
    let held = pressed();
    rsx! {
        DemoBand {
            autoplay_mark: autoplay.mark(),
            onmounted: move |event| autoplay.on_mounted(event),
            title: "A floor of light that answers a press",
            background: rsx! {
                LightFloor { handle: floor }
            },
            for spot in SPOTS.iter() {
                Button {
                    key: "{spot.label}",
                    variant: ButtonVariant::Outline,
                    onclick: {
                        let across = spot.across;
                        move |_| floor.pulse(across)
                    },
                    class: pressed_quiet_of(held == Some(spot.side)),
                    "{spot.label}"
                }
            }
        }
    }
}

/// A floor of light that rises from the foot of a band, drifting and
/// breathing, where a pulse sends a wave across it from the point it came
/// from. The light moves by transforms alone. It fills its parent, which
/// must be positioned. Under reduced motion the floor rests, and a wave
/// shows in place and fades.
#[component]
fn LightFloor(
    #[props(into)] class: Option<String>,
    /// Any colour token, such as `var(--primary)` or `var(--series-2)`.
    #[props(into, default = DEFAULT_HUE.to_string())]
    hue: String,
    /// Takes the pulse of the floor, for the band to send waves.
    handle: Option<LightFloorHandle>,
) -> Element {
    let should_reduce_motion = use_prefers_reduced_motion();
    let body = body_of(should_reduce_motion());
    let scene = use_scene(Some(body));
    if let Some(handle) = handle {
        let mut kept = handle.scene;
        let is_kept = *kept.peek() == Some(scene);
        if !is_kept {
            kept.set(Some(scene));
        }
    }
    let caller_class = class.unwrap_or_default();
    let host_class = cn(&[HOST_CLASS, &caller_class]);
    rsx! {
        div {
            aria_hidden: "true",
            style: "color:{hue}",
            class: host_class,
            "data-ndekoui-scene": scene.mark(),
            onmounted: move |event| scene.on_mounted(event),
            for layer in LAYERS.iter() {
                div {
                    key: "{layer.box_style}",
                    style: layer.box_style,
                    class: "absolute bottom-0",
                    div {
                        style: light_of(layer.strength),
                        class: "absolute inset-0 origin-bottom",
                    }
                }
            }
        }
    }
}

/// The parts this component shares with others of its category.
pub mod parts;
