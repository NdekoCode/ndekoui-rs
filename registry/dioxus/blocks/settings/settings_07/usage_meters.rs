use dioxus::prelude::*;
use ndekoui_dioxus::cn;
use ndekoui_dioxus::number_format::{NumberFormat, NumberFormatOptions, NumberLocale};

use crate::components::core::motion_number::MotionNumber;
use crate::components::ui::chat_motion::Swap;

use super::data::{METERS, Meter, NEAR_LIMIT_SHARE, PlanId};
use super::session::Used;
use super::settings_frame::SURFACE;

const FILL: &str = "block h-full origin-left rounded-full transition-[transform,background-color] duration-500 ease-(--ease-out-strong) rtl:origin-right";

#[derive(Clone, Copy, PartialEq, Eq)]
enum Tone {
    Calm,
    Near,
    Over,
}

impl Tone {
    fn key(self) -> &'static str {
        match self {
            Self::Calm => "calm",
            Self::Near => "near",
            Self::Over => "over",
        }
    }
}

fn fill_tone_of(tone: Tone) -> &'static str {
    match tone {
        Tone::Calm => "bg-primary",
        Tone::Near => "bg-warning",
        Tone::Over => "bg-warning",
    }
}

fn note_tone_of(tone: Tone) -> &'static str {
    match tone {
        Tone::Calm => "text-muted-foreground",
        Tone::Near => "text-warning-foreground",
        Tone::Over => "text-warning-foreground",
    }
}

fn tone_of(used: f64, included: f64) -> Tone {
    let share = used / included;
    if share > 1.0 {
        return Tone::Over;
    }
    if share >= NEAR_LIMIT_SHARE {
        return Tone::Near;
    }
    Tone::Calm
}

fn format_of(decimals: u8) -> NumberFormatOptions {
    NumberFormatOptions {
        minimum_fraction_digits: Some(decimals),
        maximum_fraction_digits: Some(decimals),
        ..NumberFormatOptions::new()
    }
}

fn quantity_of(value: f64, decimals: u8) -> String {
    let options = format_of(decimals);
    let format = NumberFormat::new(NumberLocale::EnUs, &options);
    let Ok(format) = format else {
        return value.to_string();
    };
    format.format(value)
}

fn note_of(meter: Meter, used: f64, included: f64, tone: Tone) -> String {
    if tone == Tone::Over {
        let extra = used - included;
        let over = quantity_of(extra, meter.decimals);
        return format!("{over} {} over the plan", meter.unit);
    }
    let remaining = included - used;
    let left = quantity_of(remaining, meter.decimals);
    if tone == Tone::Near {
        return format!("Near the limit: {left} {} left", meter.unit);
    }
    format!("{left} {} left", meter.unit)
}

/// The bar stops at its end: what goes past the plan is said in words under it.
fn fill_style_of(used: f64, included: f64) -> String {
    let ratio = used / included;
    let share = ratio.min(1.0);
    format!("transform:scaleX({share})")
}

#[component]
fn MeterRow(meter: Meter, used: f64, included: f64) -> Element {
    let tone = tone_of(used, included);
    let note = note_of(meter, used, included, tone);
    let included_text = quantity_of(included, 0);
    let used_text = quantity_of(used, meter.decimals);
    let value_now = used.min(included);
    let unit = meter.unit;
    let fill_style = fill_style_of(used, included);
    let fill_class = cn(&[FILL, fill_tone_of(tone)]);
    let note_class = cn(&["flex text-xs tabular-nums", note_tone_of(tone)]);
    rsx! {
        li { class: "flex flex-col gap-2",
            p { class: "flex flex-wrap items-baseline justify-between gap-x-3",
                span { class: "text-[13px] font-medium", "{meter.label}" }
                span { class: "text-[13px] tabular-nums",
                    MotionNumber { value: used, format: format_of(meter.decimals) }
                    span { class: "text-muted-foreground", " of {included_text} {unit}" }
                }
            }
            div {
                role: "meter",
                "aria-label": meter.label,
                "aria-valuemin": "0",
                "aria-valuemax": "{included}",
                "aria-valuenow": "{value_now}",
                "aria-valuetext": "{used_text} of {included_text} {unit}",
                class: "bg-foreground/10 h-1.5 overflow-hidden rounded-full",
                span { style: fill_style, class: fill_class }
            }
            p { class: note_class,
                Swap { swap_key: tone.key(), "{note}" }
            }
        }
    }
}

/// What the plan includes follows the plan: a change of plan moves every bar.
#[component]
pub fn UsageMeters(plan_id: PlanId, used: Used) -> Element {
    let surface_class = cn(&[SURFACE, "flex flex-col gap-5 p-4 @xl:p-5"]);
    rsx! {
        ul { class: surface_class,
            for meter in METERS {
                MeterRow {
                    key: "{meter.label}",
                    meter: *meter,
                    used: used.of(meter.id),
                    included: meter.included.of(plan_id),
                }
            }
        }
    }
}
