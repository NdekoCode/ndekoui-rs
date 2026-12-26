use dioxus::prelude::*;
use ndekoui_dioxus::input_mask::use_mask_input;

use crate::components::ui::field::{Field, FieldLabel};
use crate::components::ui::input::Input;

const PLATE_MASK: &str = "AA99 AAA";

const PLATE_PLACEHOLDER: &str = "";

#[component]
pub fn Input55() -> Element {
    let plate = use_mask_input(PLATE_MASK, PLATE_PLACEHOLDER);
    rsx! {
        Field { class: "w-full max-w-xs",
            FieldLabel { "License plate" }
            Input {
                placeholder: "AB12 CDE",
                "data-ndekoui-mask": plate.mark(),
                onmounted: move |event: MountedEvent| plate.on_mounted(event),
            }
        }
    }
}
