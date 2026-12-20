use leptos::prelude::*;
use ndekoui_leptos::cn;
use ndekoui_leptos::number_format::{NumberFormat, NumberFormatOptions, NumberLocale};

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
fn MeterRow(meter: Meter, used: Signal<f64>, included: Signal<f64>) -> impl IntoView {
    let tone = Memo::new(move |_| tone_of(used.get(), included.get()));
    let tone_key = Signal::derive(move || tone.get().key().to_string());
    let note = move || note_of(meter, used.get(), included.get(), tone.get());
    let included_text = move || quantity_of(included.get(), 0);
    let used_text = move || quantity_of(used.get(), meter.decimals);
    let value_now = move || used.get().min(included.get());
    let of_included = move || format!(" of {} {}", included_text(), meter.unit);
    let value_text = move || format!("{} of {} {}", used_text(), included_text(), meter.unit);
    let fill_style = move || fill_style_of(used.get(), included.get());
    let fill_class = move || cn(&[FILL, fill_tone_of(tone.get())]);
    let note_class = move || cn(&["flex text-xs tabular-nums", note_tone_of(tone.get())]);
    view! {
        <li class="flex flex-col gap-2">
            <p class="flex flex-wrap items-baseline justify-between gap-x-3">
                <span class="text-[13px] font-medium">{meter.label}</span>
                <span class="text-[13px] tabular-nums">
                    <MotionNumber value=used format=format_of(meter.decimals) />
                    <span class="text-muted-foreground">{of_included}</span>
                </span>
            </p>
            <div
                role="meter"
                aria-label=meter.label
                aria-valuemin="0"
                aria-valuemax=move || included.get().to_string()
                aria-valuenow=move || value_now().to_string()
                aria-valuetext=value_text
                class="bg-foreground/10 h-1.5 overflow-hidden rounded-full"
            >
                <span style=fill_style class=fill_class></span>
            </div>
            <p class=note_class>
                <Swap swap_key=tone_key>{note}</Swap>
            </p>
        </li>
    }
}

/// What the plan includes follows the plan: a change of plan moves every bar.
#[component]
pub fn UsageMeters(plan_id: Signal<PlanId>, used: Signal<Used>) -> impl IntoView {
    let surface_class = cn(&[SURFACE, "flex flex-col gap-5 p-4 @xl:p-5"]);
    view! {
        <ul class=surface_class>
            {METERS
                .iter()
                .map(|meter| {
                    let meter = *meter;
                    let id = meter.id;
                    let meter_used = Signal::derive(move || used.get().of(id));
                    let included = Signal::derive(move || meter.included.of(plan_id.get()));
                    view! { <MeterRow meter=meter used=meter_used included=included /> }
                })
                .collect_view()}
        </ul>
    }
}
