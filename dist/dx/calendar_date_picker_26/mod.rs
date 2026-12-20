use dioxus::prelude::*;
use ndekoui_dioxus::aria_date_field::Label;
use ndekoui_dioxus::aria_date_picker::{Button, DateRangePicker, Dialog, Group, Popover};
use ndekoui_dioxus::cn;
use ndekoui_dioxus::icons::CalendarIcon;

use self::parts::settling_days::SETTLING_DAYS;
use crate::components::animated_size::AnimatedSize;
use crate::components::calendar_rac::RangeCalendar;
use crate::components::datefield_rac::{DATE_INPUT_STYLE, DateInput};
use crate::components::label::LABEL_RECIPE;

const CALENDAR_BUTTON: &str = "z-10 -ms-8 flex w-8 items-center justify-center rounded-e-md text-muted-foreground outline-none transition-[color,box-shadow] data-hovered:text-foreground data-focus-visible:ring-[3px] data-focus-visible:ring-ring/25";

const POPOVER: &str = "surface-raised rounded-xl outline-none origin-(--trigger-anchor-point) transition-[opacity,scale] duration-150 ease-(--ease-out-strong) data-entering:scale-95 data-entering:opacity-0 data-exiting:scale-95 data-exiting:opacity-0 data-exiting:duration-100";

/// A range of days, typed in one field or picked in a range calendar whose
/// height follows the month it shows.
#[component]
pub fn CalendarDatePicker26() -> Element {
    let group = cn(&[DATE_INPUT_STYLE, "pe-8"]);
    rsx! {
        DateRangePicker { class: "flex w-full max-w-xs flex-col gap-1.5",
            Label { class: LABEL_RECIPE, "Date range picker" }
            div { class: "flex",
                Group { class: group,
                    DateInput { field_slot: "start", unstyled: true }
                    span {
                        aria_hidden: "true",
                        class: "text-muted-foreground/75 px-2",
                        "-"
                    }
                    DateInput { field_slot: "end", unstyled: true }
                }
                Button { class: CALENDAR_BUTTON,
                    CalendarIcon { class: "size-4" }
                }
            }
            Popover { class: POPOVER, offset: 6.0,
                Dialog { class: "max-h-[inherit] overflow-auto p-2 outline-none",
                    AnimatedSize {
                        RangeCalendar { class: SETTLING_DAYS }
                    }
                }
            }
        }
    }
}

/// The parts this component shares with others of its category.
pub mod parts;
