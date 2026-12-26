use dioxus::prelude::*;
use ndekoui_dioxus::input_mask::use_mask_input;

use crate::components::ui::field::{Field, FieldLabel};
use crate::components::ui::input::Input;

const TIMESTAMP_MASK: &str = "99:99:99";

const TIMESTAMP_PLACEHOLDER: &str = "-";

#[component]
pub fn Input56() -> Element {
    let timestamp = use_mask_input(TIMESTAMP_MASK, TIMESTAMP_PLACEHOLDER);
    rsx! {
        Field { class: "w-full max-w-xs",
            FieldLabel { "Timestamp" }
            Input {
                class: "tabular-nums",
                placeholder: "00:00:00",
                "data-ndekoui-mask": timestamp.mark(),
                onmounted: move |event: MountedEvent| timestamp.on_mounted(event),
            }
        }
    }
}
