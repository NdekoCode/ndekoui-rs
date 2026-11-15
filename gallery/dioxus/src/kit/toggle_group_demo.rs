//! The toggle group's demo, as `ToggleGroupDemo` in
//! `app/kit/_demos/actions-demos.tsx` draws it in ndekoui.

use dioxus::prelude::*;

use crate::components::ui::toggle::ToggleVariant;
use crate::components::ui::toggle_group::{ToggleGroup, ToggleGroupItem};

/// A layout switch whose tint travels to the pressed item, and a set of
/// outlined filters that hold several values.
#[component]
pub fn ToggleGroupDemo() -> Element {
    let layouts = vec!["list".to_string()];
    let filters = vec!["assigned".to_string()];

    rsx! {
        div { class: "flex flex-col items-center gap-4",
            ToggleGroup { travel: true, default_value: layouts, aria_label: "Layout",
                ToggleGroupItem { value: "list", "List" }
                ToggleGroupItem { value: "board", "Board" }
                ToggleGroupItem { value: "timeline", "Timeline" }
            }
            ToggleGroup {
                variant: ToggleVariant::Outline,
                multiple: true,
                default_value: filters,
                aria_label: "Filters",
                ToggleGroupItem { value: "assigned", "Assigned to me" }
                ToggleGroupItem { value: "due", "Has a due date" }
            }
        }
    }
}

/// Draws the demo on its tile and its page.
pub fn render() -> Element {
    rsx! {
        ToggleGroupDemo {}
    }
}
