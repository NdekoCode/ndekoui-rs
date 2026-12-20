use leptos::html::{Div, Section};
use leptos::prelude::*;
use leptos::wasm_bindgen::closure::Closure;
use leptos::wasm_bindgen::{JsCast, JsValue};
use leptos::web_sys::Element;
use leptos::web_sys::js_sys;
use ndekoui_leptos::{cn, use_prefers_reduced_motion};

use super::parts::demo_band::DemoBand;
use super::parts::hue::DEFAULT_HUE;
use super::parts::loops::{animate, method_of, use_loops};
use super::parts::math::clamp;
use super::parts::soft_field::soft_field_of;
use crate::components::hooks::use_autoplay::{AutoplayOptions, AutoplayStep, use_autoplay};
use crate::components::lib::demonstration::{PRESS_LEAD_MS, pressed_quiet_of, use_press};
use crate::components::ui::button::{Button, ButtonVariant};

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

/// A wave on the floor: its number, its animation and its element.
struct Wave {
    id: u64,
    run: JsValue,
    element: Element,
}

/// The waves on the floor, oldest first, and the number of the next one.
#[derive(Default)]
struct Waves {
    live: Vec<Wave>,
    next_id: u64,
}

type StoredWaves = StoredValue<Waves, LocalStorage>;

fn light_of(strength: f64) -> String {
    let field = soft_field_of(DOME, strength);
    format!("background-image:{field}")
}

fn swing_of(element: &Element, swing: &Swing) -> Option<JsValue> {
    let frames = format!(
        "[{{\"transform\":\"{}\"}},{{\"transform\":\"{}\"}}]",
        swing.from, swing.to
    );
    let options = format!(
        "{{\"duration\":{},\"direction\":\"alternate\",\"easing\":\"ease-in-out\"}}",
        swing.period_ms
    );
    animate(element, &frames, &options, true)
}

fn loops_of(host: &Element) -> Vec<JsValue> {
    let children = host.children();
    let mut loops = Vec::new();
    for (index, layer) in LAYERS.iter().enumerate() {
        let position = u32::try_from(index).unwrap_or_default();
        let Some(layer_box) = children.item(position) else {
            continue;
        };
        let Some(light) = layer_box.first_element_child() else {
            continue;
        };
        let drift = swing_of(&layer_box, &layer.drift);
        let breath = swing_of(&light, &layer.breath);
        loops.extend(drift);
        loops.extend(breath);
    }
    loops
}

fn cancel(run: &JsValue) {
    let Some(cancel) = method_of(run, "cancel") else {
        return;
    };
    let _ = cancel.call0(run);
}

fn drop_wave(waves: StoredWaves, id: u64) {
    waves.try_update_value(|waves| {
        let index = waves.live.iter().position(|wave| wave.id == id);
        let Some(index) = index else {
            return;
        };
        let wave = waves.live.remove(index);
        wave.element.remove();
    });
}

fn drop_oldest(waves: StoredWaves) {
    waves.try_update_value(|waves| {
        let is_empty = waves.live.is_empty();
        if is_empty {
            return;
        }
        let oldest = waves.live.remove(0);
        cancel(&oldest.run);
        oldest.element.remove();
    });
}

fn drop_all(waves: StoredWaves) {
    let dropped = waves.try_update_value(|waves| std::mem::take(&mut waves.live));
    let dropped = dropped.unwrap_or_default();
    for wave in dropped {
        cancel(&wave.run);
        wave.element.remove();
    }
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

fn send_wave(host: &Element, waves: StoredWaves, across: f64, should_reduce_motion: bool) {
    let count = waves.with_value(|waves| waves.live.len());
    let is_full = count >= MAX_WAVES;
    if is_full {
        drop_oldest(waves);
    }
    let Ok(wave) = document().create_element("div") else {
        return;
    };
    let percent = across * 100.0;
    wave.set_class_name(WAVE_CLASS);
    let style = format!("left:{percent}%;background-image:{WAVE_IMAGE}");
    let _ = wave.set_attribute("style", &style);
    let _ = host.append_with_node_1(&wave);
    let frames = wave_frames_of(should_reduce_motion);
    let duration = wave_ms_of(should_reduce_motion);
    let options = format!("{{\"duration\":{duration},\"easing\":\"{WAVE_EASE}\"}}");
    let Some(run) = animate(&wave, frames, &options, false) else {
        wave.remove();
        return;
    };
    let id = waves.with_value(|waves| waves.next_id);
    let on_finish = Closure::once_into_js(move || drop_wave(waves, id));
    let key = JsValue::from_str("onfinish");
    let _ = js_sys::Reflect::set(&run, &key, &on_finish);
    waves.update_value(|waves| {
        waves.next_id = id + 1;
        let kept = Wave {
            id,
            run,
            element: wave,
        };
        waves.live.push(kept);
    });
}

/// What sends a wave across a light floor from outside it, as React's
/// imperative handle.
#[derive(Clone, Copy)]
struct LightFloorHandle {
    pulse: StoredValue<Option<Callback<f64>>>,
}

impl LightFloorHandle {
    fn new() -> Self {
        let pulse = StoredValue::new(None);
        Self { pulse }
    }

    /// Sends a wave from `x`, a share of the width from 0 to 1. Nothing
    /// is sent while the floor does not show.
    fn pulse(&self, x: f64) {
        let pulse = self.pulse.get_value();
        if let Some(pulse) = pulse {
            pulse.run(x);
        }
    }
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
pub fn Background06() -> impl IntoView {
    let floor = LightFloorHandle::new();
    let (pressed, press) = use_press::<Side>();
    let mut steps = Vec::new();
    for spot in &SPOTS {
        let side = spot.side;
        let across = spot.across;
        steps.push(AutoplayStep::new(BETWEEN_PULSES_MS, move || {
            press.run(side)
        }));
        let lead = PRESS_LEAD_MS as f64;
        steps.push(AutoplayStep::new(lead, move || floor.pulse(across)));
    }
    let options = AutoplayOptions::new().loop_after(0.0);
    let autoplay = use_autoplay::<Section>(steps, options);
    let buttons = SPOTS
        .iter()
        .map(|spot| {
            let side = spot.side;
            let across = spot.across;
            let class = Signal::derive(move || {
                let is_pressed = pressed.get() == Some(side);
                pressed_quiet_of(is_pressed).to_string()
            });
            view! {
                <Button
                    variant=ButtonVariant::Outline
                    on_click=move |_| floor.pulse(across)
                    class=class
                >
                    {spot.label}
                </Button>
            }
        })
        .collect_view();
    view! {
        <DemoBand
            node_ref=autoplay.node_ref
            title="A floor of light that answers a press"
            background=move || view! { <LightFloor handle=floor /> }
        >
            {buttons}
        </DemoBand>
    }
}

/// A floor of light that rises from the foot of a band, drifting and
/// breathing, where a pulse sends a wave across it from the point it came
/// from. The light moves by transforms alone. It fills its parent, which
/// must be positioned. Under reduced motion the floor rests, and a wave
/// shows in place and fades.
#[component]
fn LightFloor(
    #[prop(into, optional)] class: MaybeProp<String>,
    /// Any colour token, such as `var(--primary)` or `var(--series-2)`.
    #[prop(into, default = Signal::stored(DEFAULT_HUE.to_string()))]
    hue: Signal<String>,
    /// Takes the pulse of the floor, for the band to send waves.
    #[prop(optional)]
    handle: Option<LightFloorHandle>,
) -> impl IntoView {
    let host = NodeRef::<Div>::new();
    let should_reduce_motion = use_prefers_reduced_motion();
    let loops = use_loops(host);
    let waves: StoredWaves = StoredValue::new_local(Waves::default());
    // Effects run after mount, and never on the server.
    Effect::new(move |_| {
        let reduce = should_reduce_motion.get();
        let Some(element) = host.get() else {
            return;
        };
        if reduce {
            loops.replace(Vec::new());
            return;
        }
        let started = loops_of(&element);
        loops.replace(started);
    });
    let is_showing = loops.is_showing();
    Effect::new(move |_| {
        let showing = is_showing.get();
        if !showing {
            drop_all(waves);
        }
    });
    on_cleanup(move || drop_all(waves));
    if let Some(handle) = handle {
        let pulse = Callback::new(move |x: f64| {
            let Some(element) = host.get_untracked() else {
                return;
            };
            let showing = is_showing.get_untracked();
            if !showing {
                return;
            }
            let across = clamp(x, 0.0, 1.0);
            let reduce = should_reduce_motion.get_untracked();
            let element: &Element = element.unchecked_ref();
            send_wave(element, waves, across, reduce);
        });
        handle.pulse.set_value(Some(pulse));
    }
    let host_class = move || {
        let caller_class = class.get().unwrap_or_default();
        cn(&[HOST_CLASS, &caller_class])
    };
    let host_style = move || format!("color:{}", hue.get());
    let layers = LAYERS
        .iter()
        .map(|layer| {
            view! {
                <div style=layer.box_style class="absolute bottom-0">
                    <div style=light_of(layer.strength) class="absolute inset-0 origin-bottom" />
                </div>
            }
        })
        .collect_view();
    view! {
        <div node_ref=host aria-hidden="true" style=host_style class=host_class>
            {layers}
        </div>
    }
}
