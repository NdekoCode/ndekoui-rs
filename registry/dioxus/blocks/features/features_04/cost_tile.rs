use dioxus::prelude::*;
use ndekoui_dioxus::number_format::NumberFormatOptions;
use ndekoui_dioxus::progress::number_text;

use crate::components::core::motion_number::MotionNumber;

use super::data::{BUDGET_USD, TILES};
use super::tile::Tile;

const MONEY: NumberFormatOptions = NumberFormatOptions {
    minimum_fraction_digits: Some(3),
    maximum_fraction_digits: Some(3),
    ..NumberFormatOptions::new()
};

#[component]
pub fn CostTile(cost: f64) -> Element {
    let share = (cost / BUDGET_USD).min(f64::from(1));
    let bar_style = format!("transform:scaleX({})", number_text(share));
    let budget = "0.25";
    let copy = &TILES.cost;
    let aria_valuenow = number_text((share * f64::from(100) + 0.5).floor());
    rsx! {
        Tile { copy, stage_class_name: "gap-4",
            div { class: "flex flex-col gap-1",
                span { class: "text-muted-foreground text-xs", "Spent this run" }
                MotionNumber {
                    value: cost,
                    prefix: "$",
                    format: MONEY,
                    class: "text-4xl font-semibold",
                }
            }
            div { class: "flex flex-col gap-1.5",
                div {
                    role: "progressbar",
                    aria_label: "Share of the budget spent",
                    aria_valuemin: "0",
                    aria_valuemax: "100",
                    aria_valuenow,
                    class: "bg-foreground/10 h-1.5 overflow-hidden rounded-full",
                    div {
                        style: bar_style,
                        class: "bg-primary h-full w-full origin-left rounded-full transition-transform duration-500 ease-(--ease-out-strong) motion-reduce:transition-none",
                    }
                }
                span { class: "text-muted-foreground text-xs tabular-nums",
                    "Budget $"
                    "{budget}"
                }
            }
        }
    }
}
