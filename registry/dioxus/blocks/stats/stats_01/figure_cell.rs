use dioxus::prelude::*;
use ndekoui_dioxus::number_format::NumberFormatOptions;
use ndekoui_dioxus::{cn, use_id};

use crate::components::core::motion_number::MotionNumber;

use super::data::{Figure, Reading};

const CELL: &str = "group/figure bg-foreground/[0.03] hover:bg-foreground/[0.05] focus-visible:ring-ring/25 data-[lit=true]:bg-foreground/[0.05] flex min-w-0 flex-col justify-between gap-8 rounded-2xl p-5 transition-colors duration-150 outline-none focus-visible:ring-[3px] @2xl:p-6";

const DETAIL: &str = "text-muted-foreground transition-opacity duration-150 group-hover/figure:opacity-0 group-focus-visible/figure:opacity-0 group-data-[lit=true]/figure:opacity-0";

const CONTEXT: &str = "text-foreground opacity-0 transition-opacity duration-150 group-hover/figure:opacity-100 group-focus-visible/figure:opacity-100 group-data-[lit=true]/figure:opacity-100";

fn format_of(fraction_digits: u8) -> NumberFormatOptions {
    NumberFormatOptions {
        minimum_fraction_digits: Some(fraction_digits),
        maximum_fraction_digits: Some(fraction_digits),
        ..NumberFormatOptions::new()
    }
}

/// A headline figure with what it measures, the comparison behind it on
/// hover, focus or the demonstration's light, and the proof drawn below.
#[component]
pub fn FigureCell(
    figure: Figure,
    reading: Reading,
    /// The demonstration shows the comparison as a hover would.
    is_lit: bool,
    #[props(default)] class: &'static str,
    children: Element,
) -> Element {
    let label_id = use_id();
    let value_id = use_id();
    let context_id = use_id();
    let name_ids = format!("{label_id} {value_id}");
    let format = format_of(figure.fraction_digits);
    let classes = cn(&[CELL, class]);
    rsx! {
        div {
            role: "group",
            tabindex: "0",
            aria_labelledby: "{name_ids}",
            aria_describedby: "{context_id}",
            "data-lit": "{is_lit}",
            class: "{classes}",
            div { class: "flex flex-col gap-2",
                p {
                    id: "{label_id}",
                    class: "text-muted-foreground text-[13px] font-medium",
                    "{figure.label}"
                }
                span { id: "{value_id}", class: "flex",
                    MotionNumber {
                        value: reading.value,
                        format,
                        suffix: figure.suffix,
                        class: "text-4xl font-semibold @5xl:text-5xl",
                    }
                }
                div { class: "grid text-[13px] leading-5 *:col-start-1 *:row-start-1",
                    p { class: DETAIL, "{figure.detail}" }
                    p { id: "{context_id}", class: CONTEXT, "{reading.context}" }
                }
            }
            {children}
        }
    }
}
