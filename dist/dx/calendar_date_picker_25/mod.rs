use dioxus::prelude::*;
use ndekoui_dioxus::aria_date_field::Label;
use ndekoui_dioxus::aria_date_picker::{Button, DatePicker, Dialog, Group, Popover};
use ndekoui_dioxus::icons::CalendarIcon;

use self::parts::settling_days::SETTLING_DAYS;
use crate::components::animated_size::AnimatedSize;
use crate::components::calendar_rac::Calendar;
use crate::components::datefield_rac::DateInput;
use crate::components::label::LABEL_RECIPE;

const CALENDAR_BUTTON: &str = "z-10 -ms-8 flex w-8 items-center justify-center rounded-e-md text-muted-foreground outline-none transition-[color,box-shadow] data-hovered:text-foreground data-focus-visible:ring-[3px] data-focus-visible:ring-ring/25";

const POPOVER: &str = "surface-raised rounded-xl outline-none origin-(--trigger-anchor-point) transition-[opacity,scale] duration-150 ease-(--ease-out-strong) data-entering:scale-95 data-entering:opacity-0 data-exiting:scale-95 data-exiting:opacity-0 data-exiting:duration-100";

/// A day, typed in the field or picked in a calendar whose height follows
/// the month it shows.
#[component]
pub fn CalendarDatePicker25() -> Element {
    rsx! {
        DatePicker { class: "flex w-full max-w-xs flex-col gap-1.5",
            Label { class: LABEL_RECIPE, "Date picker" }
            div { class: "flex",
                Group { class: "w-full",
                    DateInput { class: "pe-8" }
                }
                Button { class: CALENDAR_BUTTON,
                    CalendarIcon { class: "size-4" }
                }
            }
            Popover { class: POPOVER, offset: 6.0,
                Dialog { class: "max-h-[inherit] overflow-auto p-2 outline-none",
                    AnimatedSize {
                        Calendar { class: SETTLING_DAYS }
                    }
                }
            }
        }
    }
}

/// The parts this component shares with others of its category.
pub mod parts;
