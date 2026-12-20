use dioxus::prelude::*;
use ndekoui_dioxus::cn;

use crate::components::motion_word_roll::WordRoll;
use crate::components::use_autoplay::{AutoplayOptions, AutoplayStep, use_autoplay};
use crate::components::use_kept_height::use_kept_height;
use crate::components::demonstration::{
    PRESS_LEAD_MS, hold, pressed_quiet_of, spoken_unless, use_press,
};
use crate::components::button::{Button, ButtonVariant};
use crate::components::live_region::LiveRegion;

use self::parts::ring_geometry::{
    RingSpec, SoundRingSize, rest_style_of, ring_spec_of, ring_style_of, still_style_of,
};
use self::parts::use_play_while_seen::use_play_while_seen;
use self::parts::use_ring_motion::use_ring_motion;

const BAR: &str = "absolute bottom-1/2 left-1/2 origin-bottom rounded-full bg-current transition-[transform,opacity] duration-300 ease-(--ease-out-strong)";

const RING: &str = "text-primary relative inline-block shrink-0";

const PRESS_LEAD: f64 = PRESS_LEAD_MS as f64;

const LISTEN: &str = "listen";

fn bar_style_of(index: usize, spec: RingSpec, shows_still: bool) -> String {
    if shows_still {
        return still_style_of(index, spec);
    }
    rest_style_of(index, spec)
}

fn hidden_of(is_named: bool) -> Option<&'static str> {
    if is_named {
        return None;
    }
    Some("true")
}

fn state_word_of(is_active: bool) -> &'static str {
    if is_active {
        return "Listening";
    }
    "Idle"
}

fn state_words() -> Vec<String> {
    vec!["Idle".to_string(), "Listening".to_string()]
}

/// A ring of bars whose peak turns round while it is active, faster as the
/// simulated voice gets louder. It rests while quiet, off screen and in a
/// hidden tab, and stands on one frame under reduced motion. With a
/// `label` it is an image for screen readers, else it is decorative.
#[component]
fn SoundRing(
    is_active: bool,
    #[props(default)] size: SoundRingSize,
    #[props(into)] label: Option<String>,
) -> Element {
    let spec = ring_spec_of(size);
    let seen = use_play_while_seen();
    use_ring_motion(seen, spec, is_active);
    let shows_still = is_active && seen.is_still;
    let role = label.as_ref().map(|_| "img");
    let hidden = hidden_of(label.is_some());
    rsx! {
        span {
            "aria-hidden": hidden,
            role,
            "aria-label": label,
            style: ring_style_of(spec),
            class: RING,
            "data-ndekoui-seen": seen.mark(),
            onmounted: move |event| seen.on_mounted(event),
            for index in 0..spec.bars {
                span {
                    key: "{index}",
                    "data-bar": "",
                    style: bar_style_of(index, spec, shows_still),
                    class: BAR,
                }
            }
        }
    }
}

/// A voice indicator: a ring of bars whose peak turns while it listens,
/// shown alone, beside its state and inside a listen button.
#[component]
pub fn Voice05() -> Element {
    let mut is_active = use_signal(|| true);
    let (pressed, press) = use_press::<&'static str>();
    let autoplay = use_autoplay(
        vec![
            AutoplayStep::new(5200.0, move || press.call(LISTEN)),
            AutoplayStep::new(PRESS_LEAD, move || is_active.set(false)),
            AutoplayStep::new(2200.0, move || press.call(LISTEN)),
            AutoplayStep::new(PRESS_LEAD, move || is_active.set(true)),
            AutoplayStep::new(2600.0, hold),
        ],
        AutoplayOptions::new()
            .loop_after(600.0)
            .on_reset(move || is_active.set(true)),
    );
    let kept = use_kept_height();
    let active = is_active();
    let state_word = state_word_of(active);
    let message = spoken_unless(autoplay.is_autoplaying(), state_word).to_string();
    let is_pressed = pressed() == Some(LISTEN);
    let button_class = cn(&["size-14 p-0", pressed_quiet_of(is_pressed)]);
    let toggle = move |_| is_active.set(!active);
    rsx! {
        div {
            class: "flex w-full max-w-[22rem] flex-col items-center gap-4",
            "data-ndekoui-autoplay": autoplay.mark(),
            "data-ndekoui-kept-height": kept.mark(),
            onmounted: move |event| {
                autoplay.on_mounted(event.clone());
                kept.on_mounted(event);
            },
            div { class: "bg-card hairline-ring ring-border flex w-full flex-col items-center gap-6 rounded-xl px-4 py-6 shadow-[0_1px_2px_rgb(0_0_0/0.04)]",
                SoundRing {
                    size: SoundRingSize::Lg,
                    is_active: active,
                    label: state_word,
                }
                div { class: "flex w-full items-center justify-between gap-3",
                    p { class: "flex min-w-0 items-center gap-2 text-[13px] font-medium",
                        SoundRing { size: SoundRingSize::Sm, is_active: active }
                        WordRoll { text: state_word, labels: state_words() }
                    }
                    Button {
                        r#type: "button",
                        variant: ButtonVariant::Outline,
                        aria_label: "Listen",
                        aria_pressed: "{active}",
                        onclick: toggle,
                        class: button_class,
                        SoundRing { size: SoundRingSize::Md, is_active: active }
                    }
                }
            }
            LiveRegion { message }
        }
    }
}

/// The parts this component shares with others of its category.
pub mod parts;
