use dioxus::prelude::*;
use ndekoui_dioxus::cn;

use super::model::{DayBar, Ledger};

const BAR: &str = "w-full rounded-t-[3px] transition-[opacity,background-color] duration-150";

fn bar_look_of(bar: &DayBar, pointed: Option<u32>) -> &'static str {
    if bar.is_ahead {
        return "bg-foreground/10";
    }
    match pointed {
        None => "bg-primary",
        Some(day) if day == bar.day => "bg-primary",
        Some(_) => "bg-primary opacity-30",
    }
}

fn bar_style_of(height: f64) -> String {
    let shown = height.max(2.0);
    format!("height:{shown:.1}%")
}

fn step_of(key: &str) -> i64 {
    match key {
        "ArrowRight" => 1,
        "ArrowLeft" => -1,
        _ => 0,
    }
}

#[component]
pub fn DayChart(ledger: Signal<Ledger>) -> Element {
    let mut ledger = ledger;
    let bars = ledger.read().day_bars();
    let pointed = ledger.read().pointed_day;
    let reading = ledger.read().day_reading();
    let short = ledger.read().month().short;
    let days = ledger.read().month().days;
    let walk = move |event: KeyboardEvent| {
        let step = step_of(&event.key().to_string());
        if step == 0 {
            return;
        }
        event.prevent_default();
        ledger.write().step_day(step);
    };
    rsx! {
        div { class: "flex flex-col gap-3",
            div { class: "flex flex-wrap items-baseline justify-between gap-2",
                h2 { class: "text-sm font-medium", "Spending by day" }
                p { "aria-live": "polite", class: "text-muted-foreground text-xs tabular-nums", "{reading}" }
            }
            div {
                role: "group",
                tabindex: "0",
                "aria-label": "Spending by day, arrow keys read each day",
                onkeydown: walk,
                onpointerleave: move |_| ledger.write().point_at(None),
                class: "focus-visible:ring-ring/25 flex h-36 items-stretch rounded-md outline-none focus-visible:ring-[3px]",
                for bar in bars {
                    div {
                        key: "{bar.day}",
                        title: "{bar.label}",
                        onpointerenter: move |_| ledger.write().point_at(Some(bar.day)),
                        class: "flex min-w-0 flex-1 flex-col justify-end px-px @lg:px-0.5",
                        span {
                            class: cn(&[BAR, bar_look_of(&bar, pointed)]),
                            style: bar_style_of(bar.height),
                        }
                    }
                }
            }
            div { class: "text-muted-foreground flex justify-between text-xs tabular-nums",
                span { "{short} 1" }
                span { "Bar heights use a square root scale" }
                span { "{short} {days}" }
            }
        }
    }
}
