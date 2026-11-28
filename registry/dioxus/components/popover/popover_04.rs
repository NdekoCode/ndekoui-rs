use dioxus::prelude::*;
use ndekoui_dioxus::cn;

use crate::components::ui::button::{Button, ButtonSize, ButtonVariant, button_variants};
use crate::components::ui::popover::{
    Popover, PopoverContent, PopoverDescription, PopoverTitle, PopoverTrigger, Side,
};

/// A compact explanation with one action, too rich for a tooltip.
#[component]
pub fn Popover04() -> Element {
    let class = cn(&[&button_variants(
        ButtonVariant::Outline,
        ButtonSize::Default,
    )]);
    rsx! {
        Popover {
            PopoverTrigger { class, "About previews" }
            PopoverContent { side: Side::Top, class: "flex w-64 flex-col gap-3 p-3",
                div { class: "flex flex-col gap-1",
                    PopoverTitle { class: "text-[13px]", "Branch previews" }
                    PopoverDescription { class: "text-xs",
                        "Every pull request gets its own preview link. Turn them on in the project settings."
                    }
                }
                Button { size: ButtonSize::Sm, class: "self-start", "Open settings" }
            }
        }
    }
}
