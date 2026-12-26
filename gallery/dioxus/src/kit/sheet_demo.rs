use dioxus::prelude::*;
use ndekoui_dioxus::icons::FilterIcon;

use crate::components::ui::button::{Button, ButtonSize, ButtonVariant, button_variants};
use crate::components::ui::checkbox::Checkbox;
use crate::components::ui::label::Label;
use crate::components::ui::sheet::{
    Sheet, SheetContent, SheetDescription, SheetFooter, SheetHeader, SheetTitle, SheetTrigger,
};

struct Filter {
    label: &'static str,
    is_checked: bool,
}

const FILTERS: [Filter; 3] = [
    Filter {
        label: "Assigned to me",
        is_checked: true,
    },
    Filter {
        label: "Has a due date",
        is_checked: false,
    },
    Filter {
        label: "Blocked",
        is_checked: false,
    },
];

#[component]
pub fn SheetDemo() -> Element {
    let trigger_class = button_variants(ButtonVariant::Outline, ButtonSize::Default);
    rsx! {
        Sheet {
            SheetTrigger { class: trigger_class,
                FilterIcon {}
                "Filters"
            }
            SheetContent {
                SheetHeader {
                    SheetTitle { "Filters" }
                    SheetDescription { "Applied as soon as you pick them." }
                }
                div { class: "flex flex-col gap-3",
                    for filter in FILTERS.iter() {
                        Label { key: "{filter.label}",
                            Checkbox { default_checked: filter.is_checked }
                            {filter.label}
                        }
                    }
                }
                SheetFooter {
                    Button { variant: ButtonVariant::Outline, size: ButtonSize::Lg, "Clear filters" }
                }
            }
        }
    }
}

pub fn render() -> Element {
    rsx! {
        SheetDemo {}
    }
}
