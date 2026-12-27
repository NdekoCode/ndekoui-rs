#![allow(dead_code, reason = "a project uses only some of the parts")]

use dioxus::prelude::*;
use ndekoui_dioxus::cn;
use ndekoui_dioxus::icons::StarIcon;

const ROOT: &str = "relative inline-flex w-fit shrink-0 items-center rounded-md outline-none";

const INTERACTIVE: &str = "focus-visible:ring-ring/25 cursor-pointer touch-manipulation select-none focus-visible:ring-[3px]";

const DISABLED: &str = "pointer-events-none opacity-50";

const STAR: &str = "relative inline-flex shrink-0 px-0.5 transition-[scale] duration-150 ease-(--ease-out-strong) motion-reduce:transition-none";

const STAR_RAISED: &str = "scale-110 motion-reduce:scale-100";

const STAR_BASE: &str = "text-foreground/15 size-full";

const STAR_FILL: &str = "text-warning absolute inset-0 px-0.5";

const HIT_FULL: &str = "absolute inset-0";

const HIT_LEFT: &str = "absolute inset-y-0 left-0 w-1/2";

const HIT_RIGHT: &str = "absolute inset-y-0 right-0 w-1/2";

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum RatingStep {
    #[default]
    Full,
    Half,
}

impl RatingStep {
    fn amount(self) -> f64 {
        match self {
            Self::Full => 1.0,
            Self::Half => 0.5,
        }
    }

    fn hits(self) -> &'static [(f64, &'static str)] {
        match self {
            Self::Full => &[(1.0, HIT_FULL)],
            Self::Half => &[(0.5, HIT_LEFT), (1.0, HIT_RIGHT)],
        }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum RatingSize {
    Sm,
    #[default]
    Default,
    Lg,
}

impl RatingSize {
    fn class(self) -> &'static str {
        match self {
            Self::Sm => "h-4 w-5",
            Self::Default => "h-5 w-6",
            Self::Lg => "h-8 w-9",
        }
    }
}

fn plain_number_of(value: f64) -> String {
    let tenths = (value * 10.0).round() / 10.0;
    format!("{tenths}")
}

pub fn rating_text_of(value: f64, max: u32) -> String {
    if value <= 0.0 {
        return "Not rated".to_string();
    }
    let shown = plain_number_of(value);
    format!("{shown} out of {max}")
}

fn clip_of(shown: f64, position: u32) -> String {
    let filled = shown - f64::from(position);
    let share = filled.clamp(0.0, 1.0);
    let hidden = (1.0 - share) * 100.0;
    format!("clip-path:inset(0 {hidden}% 0 0)")
}

fn next_rating_of(key: &str, value: f64, step: f64, max: u32) -> Option<f64> {
    let highest = f64::from(max);
    let next = match key {
        "ArrowRight" | "ArrowUp" => value + step,
        "ArrowLeft" | "ArrowDown" => value - step,
        "Home" => 0.0,
        "End" => highest,
        _ => key.parse::<u32>().ok().map(f64::from)?,
    };
    Some(next.clamp(0.0, highest))
}

fn chosen_of(current: f64, picked: f64) -> f64 {
    if current == picked {
        return 0.0;
    }
    picked
}

fn tone_of(is_disabled: bool) -> &'static str {
    if is_disabled {
        return DISABLED;
    }
    ""
}

fn raised_of(preview: Option<f64>, position: u32) -> &'static str {
    let Some(preview) = preview else {
        return "";
    };
    let is_under_pointer = preview.ceil() == f64::from(position + 1);
    if is_under_pointer {
        return STAR_RAISED;
    }
    ""
}

#[component]
fn Star(
    position: u32,
    shown: f64,
    size: RatingSize,
    #[props(default)] raised: &'static str,
    children: Option<Element>,
) -> Element {
    let classes = cn(&[STAR, size.class(), raised]);
    rsx! {
        span { "aria-hidden": "true", class: classes,
            StarIcon { fill: "currentColor", class: STAR_BASE }
            span { class: STAR_FILL, style: clip_of(shown, position),
                StarIcon { fill: "currentColor", class: "size-full" }
            }
            {children}
        }
    }
}

#[component]
pub fn Rating(
    #[props(into)] label: String,
    value: Option<f64>,
    #[props(default)] default_value: f64,
    #[props(default = 5)] max: u32,
    #[props(default)] step: RatingStep,
    #[props(default)] size: RatingSize,
    #[props(default)] read_only: bool,
    #[props(default)] disabled: bool,
    on_value_change: Option<EventHandler<f64>>,
    #[props(into)] class: Option<String>,
) -> Element {
    let mut own_value = use_signal(|| default_value);
    let mut preview = use_signal(|| None::<f64>);
    let commit = use_callback(move |next: f64| {
        own_value.set(next);
        if let Some(on_value_change) = on_value_change {
            on_value_change.call(next);
        }
    });
    let current = value.unwrap_or(own_value());
    let text = rating_text_of(current, max);
    let caller_classes = class.unwrap_or_default();
    if read_only {
        let classes = cn(&[ROOT, &caller_classes]);
        return rsx! {
            span { role: "img", aria_label: "{label}: {text}", class: classes,
                for position in 0..max {
                    Star { key: "{position}", position, shown: current, size }
                }
            }
        };
    }
    let press_key = move |event: KeyboardEvent| {
        let key = event.key().to_string();
        let Some(next) = next_rating_of(&key, current, step.amount(), max) else {
            return;
        };
        event.prevent_default();
        commit.call(next);
    };
    let tab_index = match disabled {
        true => "-1",
        false => "0",
    };
    let shown = preview().unwrap_or(current);
    let classes = cn(&[ROOT, INTERACTIVE, tone_of(disabled), &caller_classes]);
    rsx! {
        span {
            role: "slider",
            tabindex: tab_index,
            aria_label: label,
            aria_valuemin: "0",
            aria_valuemax: "{max}",
            aria_valuenow: "{current}",
            aria_valuetext: text,
            aria_disabled: "{disabled}",
            class: classes,
            onkeydown: press_key,
            onpointerleave: move |_| preview.set(None),
            for position in 0..max {
                Star {
                    key: "{position}",
                    position,
                    shown,
                    size,
                    raised: raised_of(preview(), position),
                    for (share , hit) in step.hits().iter().copied() {
                        span {
                            key: "{share}",
                            class: hit,
                            onpointerenter: move |_| preview.set(Some(f64::from(position) + share)),
                            onclick: move |_| {
                                let picked = f64::from(position) + share;
                                preview.set(None);
                                commit.call(chosen_of(current, picked));
                            },
                        }
                    }
                }
            }
        }
    }
}
