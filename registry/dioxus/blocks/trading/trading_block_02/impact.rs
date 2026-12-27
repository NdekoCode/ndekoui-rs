use dioxus::prelude::*;

use super::holdings::{Line, total_of};
use super::panel::{Panel, SIMULATED};
use crate::components::ui::sparkline::{TrendText, signed_money_of};

const ROW: &str = "grid grid-cols-[3.25rem_minmax(0,1fr)_5.5rem] items-center gap-2 text-[13px]";

const BAR: &str = "absolute inset-y-0.5 rounded-sm transition-[left,width] duration-300 ease-(--ease-out-strong) motion-reduce:transition-none";

fn widest_of(lines: &[Line]) -> f64 {
    let mut widest = 1.0_f64;
    for line in lines {
        widest = widest.max(line.moved_today().abs());
    }
    widest
}

fn ranked(lines: &[Line]) -> Vec<Line> {
    let mut ranked = lines.to_vec();
    ranked.sort_by(|left, right| right.moved_today().total_cmp(&left.moved_today()));
    ranked
}

fn bar_style_of(moved: f64, widest: f64) -> String {
    let width = moved.abs() / widest * 50.0;
    let mut left = 50.0;
    let mut color = "var(--success)";
    if moved < 0.0 {
        left -= width;
        color = "var(--destructive)";
    }
    format!("left:{left:.2}%;width:{width:.2}%;background-color:{color}")
}

#[component]
pub fn DayImpact(lines: Vec<Line>) -> Element {
    let widest = widest_of(&lines);
    let total = total_of(&lines, Line::moved_today);
    rsx! {
        Panel {
            title: "What moved today",
            note: SIMULATED,
            class: "h-full",
            actions: rsx! {
                TrendText { value: total, text: signed_money_of(total), is_chip: true }
            },
            ul { class: "flex flex-col gap-2 px-4 pt-1 pb-4",
                for line in ranked(&lines) {
                    li { key: "{line.listing.symbol}", class: ROW,
                        span { class: "font-medium", "{line.listing.symbol}" }
                        span { "aria-hidden": "true", class: "bg-foreground/[0.03] relative h-6 rounded-sm",
                            span { class: "bg-border absolute inset-y-0 left-1/2 w-px" }
                            span { class: BAR, style: bar_style_of(line.moved_today(), widest) }
                        }
                        TrendText {
                            value: line.moved_today(),
                            text: signed_money_of(line.moved_today()),
                            class: "justify-end",
                        }
                    }
                }
            }
        }
    }
}
