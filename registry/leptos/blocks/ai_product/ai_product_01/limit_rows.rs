use leptos::prelude::*;
use ndekoui_leptos::cn;
use ndekoui_leptos::progress::number_text;

use super::data::{LIMITS, Limit, is_near_limit, share_of};

fn meter_tone_of(is_near: bool) -> &'static str {
    if is_near {
        return "bg-warning";
    }
    "bg-primary"
}

fn figure_tone_of(is_near: bool) -> &'static str {
    if is_near {
        return "text-warning-foreground";
    }
    "text-muted-foreground"
}

fn figure_text_of(limit: &Limit) -> String {
    let used = number_text(limit.used);
    let max = number_text(limit.max);
    format!("{used} of {max}{}", limit.unit)
}

fn fill_style_of(share: f64) -> String {
    let open = 1.0 - share;
    let remaining = open * 100.0;
    let remaining_text = number_text(remaining);
    format!("transform:translateX(-{remaining_text}%)")
}

/// One limit of the plan: its name, how much of it is used, and a meter
/// that turns amber near the limit.
#[component]
fn LimitRow(limit: Limit) -> impl IntoView {
    let share = share_of(limit.used, limit.max);
    let is_near = is_near_limit(share);
    let fill_style = fill_style_of(share);
    let figure_class = cn(&["text-xs tabular-nums", figure_tone_of(is_near)]);
    let fill_class = cn(&["block h-full rounded-full", meter_tone_of(is_near)]);
    let figure = figure_text_of(&limit);
    view! {
        <li class="flex flex-col gap-1.5">
            <div class="flex items-baseline justify-between gap-3 text-[13px]">
                <span class="min-w-0 truncate">{limit.label}</span>
                <span class=figure_class>
                    {figure}
                    <Show when=move || is_near>
                        <span class="sr-only">", near the limit"</span>
                    </Show>
                </span>
            </div>
            <div
                role="meter"
                aria-label=limit.label
                aria-valuemin="0"
                aria-valuemax=number_text(limit.max)
                aria-valuenow=number_text(limit.used)
                class="bg-foreground/[0.06] h-1.5 overflow-hidden rounded-full"
            >
                <span style=fill_style class=fill_class></span>
            </div>
        </li>
    }
}

/// The plan's limits, each with its meter.
#[component]
pub fn LimitRows() -> impl IntoView {
    let rows = LIMITS
        .iter()
        .map(|limit| view! { <LimitRow limit=*limit /> });
    view! { <ul class="flex flex-col gap-4">{rows.collect_view()}</ul> }
}
