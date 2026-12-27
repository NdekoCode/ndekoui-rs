use dioxus::prelude::*;
use ndekoui_dioxus::cn;
use ndekoui_dioxus::icons::ChevronDownIcon;

use crate::components::color_picker::{Color, ColorPicker};
use crate::components::popover::{Popover, PopoverContent, PopoverTrigger};

use self::parts::surface::{CHIP, fill_style_of, owned};

const SWATCHES: [&str; 7] = [
    "#4F46E5", "#0E7490", "#15803D", "#B45309", "#BE123C", "#7E22CE", "#475569",
];

const FIELD: &str = "bg-card hairline-ring ring-foreground/12 hover:bg-foreground/[0.02] focus-visible:ring-ring/30 flex h-9 w-full cursor-pointer items-center gap-2.5 rounded-md px-2.5 text-left text-sm shadow-[0_1px_2px_rgb(0_0_0/0.05)] outline-none transition-[background-color,box-shadow] duration-150 focus-visible:ring-[3px]";

fn first_color() -> Color {
    Color::from_rgb(79, 70, 229)
}

#[component]
pub fn ColorPicker01() -> Element {
    let mut color = use_signal(first_color);
    rsx! {
        div { class: "flex w-full max-w-xs flex-col gap-1.5",
            span { id: "label-color", class: "text-[13px] font-medium", "Label color" }
            Popover {
                PopoverTrigger { class: FIELD, aria_labelledby: "label-color label-color-value",
                    span { class: cn(&[CHIP, "size-5"]), style: fill_style_of(color()) }
                    span { id: "label-color-value", class: "flex-1 truncate tabular-nums", {color().hex()} }
                    ChevronDownIcon { class: "text-muted-foreground size-4" }
                }
                PopoverContent { class: "w-72 p-3",
                    ColorPicker {
                        value: color(),
                        on_value_change: move |next| color.set(next),
                        swatches: owned(&SWATCHES),
                        show_alpha: false,
                    }
                }
            }
            p { class: "text-muted-foreground text-xs", "Used on the calendar and in the sidebar." }
        }
    }
}

/// The parts this component shares with others of its category.
pub mod parts;
