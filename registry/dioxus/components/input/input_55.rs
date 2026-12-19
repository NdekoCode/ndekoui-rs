use dioxus::prelude::*;
use ndekoui_dioxus::input_mask::use_mask_input;

use crate::components::ui::field::{Field, FieldLabel};
use crate::components::ui::input::Input;

const PLATE_MASK: &str = "AA99 AAA";

/// React's `{ placeholder: '', showMaskOnHover: false }`: an empty slot
/// shows nothing, and the mask never shows on hover.
const PLATE_PLACEHOLDER: &str = "";

/// A license plate field under a mask: two letters, two digits, a space and
/// three letters, the letters written in capitals.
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
