use dioxus::prelude::*;

use crate::components::ui::toggle::ToggleVariant;
use crate::components::ui::toggle_group::{ToggleGroup, ToggleGroupItem};

const ITEM: &str = "rounded-none first:rounded-s-md last:rounded-e-md focus-visible:z-10";

/// Three joined outline toggles that can all be off.
#[component]
pub fn Button34() -> Element {
    rsx! {
        ToggleGroup {
            variant: ToggleVariant::Outline,
            aria_label: "Text alignment",
            class: "gap-0 -space-x-px",
            ToggleGroupItem { value: "left", class: ITEM, "Left" }
            ToggleGroupItem { value: "center", class: ITEM, "Center" }
            ToggleGroupItem { value: "right", class: ITEM, "Right" }
        }
    }
}
