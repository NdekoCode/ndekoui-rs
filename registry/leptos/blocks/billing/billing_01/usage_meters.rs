use leptos::prelude::*;
use ndekoui_leptos::cn;
use ndekoui_leptos::progress::number_text;

use super::billing_model::{
    MeterTone, fill_of, format_money, format_quantity, overage_cost_of, overage_of, tone_of,
};
use super::data::{METERS, Meter};

const FILL: &str = "block h-full origin-left rounded-full rtl:origin-right";

fn fill_tone_of(tone: MeterTone) -> &'static str {
    match tone {
        MeterTone::Calm => "bg-primary",
        MeterTone::Near => "bg-warning",
        MeterTone::Over => "bg-warning",
    }
}

fn note_tone_of(tone: MeterTone) -> &'static str {
    match tone {
        MeterTone::Calm => "text-muted-foreground",
        MeterTone::Near => "text-warning-foreground",
        MeterTone::Over => "text-warning-foreground",
    }
}

fn note_of(meter: &Meter, tone: MeterTone) -> String {
    if tone == MeterTone::Over {
        let overage = overage_of(meter);
        let extra = format_quantity(overage, meter.decimals);
        if meter.overage_price.is_none() {
            return format!("{extra} {} over the plan", meter.unit);
        }
        let overage_cost = overage_cost_of(meter);
        let cost = format_money(overage_cost);
        return format!("{extra} {} over the plan, {cost} on demand", meter.unit);
    }
    let left = meter.included - meter.used;
    let left_text = format_quantity(left, meter.decimals);
    format!("{left_text} {} left", meter.unit)
}

fn meter_row_of(meter: &'static Meter) -> impl IntoView + use<> {
    let tone = tone_of(meter);
    let fill = fill_of(meter);
    let used = format_quantity(meter.used, meter.decimals);
    let included = format_quantity(meter.included, 0);
    let note = note_of(meter, tone);
    let value_now = meter.used.min(meter.included);
    let fill_style = format!("transform:scaleX({})", number_text(fill));
    let fill_class = cn(&[FILL, fill_tone_of(tone)]);
    let note_class = cn(&["text-xs tabular-nums", note_tone_of(tone)]);
    let value_text = format!("{used} of {included} {}", meter.unit);
    let used_text = format!("{used} ");
    let limit_text = format!("of {included} {}", meter.unit);
    let value_max = number_text(meter.included);
    let value_now_text = number_text(value_now);
    view! {
        <li class="flex flex-col gap-2">
            <div class="flex items-baseline justify-between gap-3">
                <span class="text-[13px] font-medium">{meter.label}</span>
                <span class="text-[13px] tabular-nums">
                    {used_text}
                    <span class="text-muted-foreground">{limit_text}</span>
                </span>
            </div>
            <div
                role="meter"
                aria-label=meter.label
                aria-valuemin="0"
                aria-valuemax=value_max
                aria-valuenow=value_now_text
                aria-valuetext=value_text
                class="bg-foreground/10 h-1.5 overflow-hidden rounded-full"
            >
                <span style=fill_style class=fill_class></span>
            </div>
            <p class=note_class>{note}</p>
        </li>
    }
}

/// The meters of the plan: what each used of what it includes, in a bar
/// that turns amber near and past the limit.
#[component]
pub fn UsageMeters() -> impl IntoView {
    let meters = move || {
        let meters = METERS.iter().map(meter_row_of);
        meters.collect_view()
    };
    view! { <ul class="flex flex-col gap-5">{meters}</ul> }
}
