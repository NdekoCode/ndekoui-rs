use dioxus::prelude::*;
use ndekoui_dioxus::cn;

use crate::components::ui::segments::{Segment, Segments};

use super::geometry::Cell;
use super::looks::move_look_of;
use super::model::{Desk, INTERVALS};

const WICK: &str = "absolute left-1/2 w-px -translate-x-1/2";

const BODY: &str = "absolute inset-x-[15%] rounded-[1px]";

const VOLUME: &str = "absolute inset-x-[15%] bottom-0 rounded-t-[1px] opacity-35";

fn ink_of(is_up: bool) -> &'static str {
    if is_up {
        return "bg-success";
    }
    "bg-destructive"
}

fn column_look_of(is_pointed: bool) -> &'static str {
    if is_pointed {
        return "bg-foreground/[0.07] relative min-w-0 flex-1";
    }
    "relative min-w-0 flex-1"
}

fn step_of(key: &str) -> i64 {
    match key {
        "ArrowRight" => 1,
        "ArrowLeft" => -1,
        _ => 0,
    }
}

fn interval_segments() -> Vec<Segment> {
    let intervals = INTERVALS.iter();
    let segments = intervals.map(|interval| Segment::new(interval.0, interval.0));
    segments.collect()
}

#[component]
fn Column(cell: Cell, is_pointed: bool, on_point: EventHandler<usize>) -> Element {
    let index = cell.index;
    let ink = ink_of(cell.is_up);
    rsx! {
        div {
            onpointerenter: move |_| on_point.call(index),
            class: column_look_of(is_pointed),
            div { class: "absolute inset-x-0 top-0 h-[80%]",
                span { class: cn(&[WICK, ink]), style: cell.wick }
                span { class: cn(&[BODY, ink]), style: cell.body }
            }
            div { class: "absolute inset-x-0 bottom-0 h-[16%]",
                span { class: cn(&[VOLUME, ink]), style: cell.volume }
            }
        }
    }
}

#[component]
pub fn PriceChart(desk: Signal<Desk>) -> Element {
    let mut desk = desk;
    let quote = desk.read().quote();
    let frame = desk.read().frame();
    let pointed = desk.read().pointed;
    let reading = desk.read().candle_reading();
    let interval = desk.read().interval_label();
    let walk = move |event: KeyboardEvent| {
        let step = step_of(&event.key().to_string());
        if step == 0 {
            return;
        }
        event.prevent_default();
        desk.write().step_pointed(step);
    };
    rsx! {
        div { class: "flex shrink-0 flex-wrap items-center justify-between gap-x-4 gap-y-2 px-3 pt-3",
            div { class: "flex min-w-0 items-baseline gap-2",
                h2 { class: "text-lg font-semibold", "{quote.symbol}" }
                span { class: "text-lg tabular-nums", "{quote.price}" }
                span { class: cn(&["text-[13px]", move_look_of(quote.is_up)]), "{quote.change}" }
                span { class: "text-muted-foreground hidden truncate text-xs @2xl:inline",
                    "{quote.name}, {quote.sector}"
                }
            }
            Segments {
                label: "Candle length",
                value: interval,
                segments: interval_segments(),
                on_value_change: move |label: String| desk.write().change_interval(&label),
            }
        }
        p { class: "text-muted-foreground shrink-0 px-3 py-2 text-xs whitespace-pre-wrap tabular-nums", "{reading}" }
        div { class: "flex min-h-56 flex-1 px-3",
            div {
                role: "group",
                tabindex: "0",
                "aria-label": "Candles of {quote.symbol}, arrow keys read each one",
                onkeydown: walk,
                onpointerleave: move |_| desk.write().point_at(None),
                class: "focus-visible:ring-ring/25 relative flex min-w-0 flex-1 rounded-md outline-none focus-visible:ring-[3px]",
                div { "aria-hidden": "true", class: "pointer-events-none absolute inset-x-0 top-0 h-[80%]",
                    for mark in frame.marks.iter() {
                        span {
                            key: "{mark.style}",
                            class: "bg-foreground/[0.06] absolute inset-x-0 h-px",
                            style: mark.style.clone(),
                        }
                    }
                    if let Some(entry) = frame.entry.clone() {
                        span {
                            class: "border-primary absolute inset-x-0 z-10 border-t border-dashed",
                            style: entry.style,
                            span { class: "bg-card text-primary-ink absolute start-0 bottom-0.5 rounded-sm px-1 text-xs tabular-nums",
                                "Your average {entry.label}"
                            }
                        }
                    }
                }
                for cell in frame.cells {
                    Column {
                        key: "{cell.index}",
                        is_pointed: pointed == Some(cell.index),
                        cell,
                        on_point: move |index: usize| desk.write().point_at(Some(index)),
                    }
                }
            }
            div { "aria-hidden": "true", class: "relative w-14 shrink-0 text-xs tabular-nums",
                div { class: "absolute inset-x-0 top-0 h-[80%]",
                    for mark in frame.marks.iter() {
                        span {
                            key: "{mark.style}",
                            class: "text-muted-foreground absolute end-0 -translate-y-1/2",
                            style: mark.style.clone(),
                            "{mark.label}"
                        }
                    }
                    span {
                        class: "bg-foreground text-background absolute end-0 -translate-y-1/2 rounded-sm px-1 py-0.5",
                        style: frame.last.style,
                        "{frame.last.label}"
                    }
                }
            }
        }
        div { "aria-hidden": "true", class: "text-muted-foreground flex shrink-0 justify-between py-2 ps-3 pe-17 text-xs tabular-nums",
            for time in frame.times {
                span { key: "{time}", "{time}" }
            }
        }
    }
}
