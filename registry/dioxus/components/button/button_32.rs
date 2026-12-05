use dioxus::prelude::*;
use ndekoui_dioxus::icons::{AlignCenterIcon, AlignJustifyIcon, AlignLeftIcon, AlignRightIcon};

use crate::components::ui::toggle_group::{ToggleGroup, ToggleGroupItem};

const ITEM: &str = concat!(
    "rounded-none first:rounded-s-md last:rounded-e-md focus-visible:z-10 ",
    "bg-primary/80 text-primary-foreground hover:bg-primary hover:text-primary-foreground ",
    "data-pressed:bg-primary data-pressed:text-primary-foreground",
);

/// Four joined primary toggles where one alignment stays selected.
#[component]
pub fn Button32() -> Element {
    let mut alignment = use_signal(|| vec!["center".to_string()]);
    let value = alignment();
    let select_alignment = move |next_alignment: Vec<String>| {
        let has_selection = !next_alignment.is_empty();
        if has_selection {
            alignment.set(next_alignment);
        }
    };
    rsx! {
        ToggleGroup {
            value,
            on_value_change: select_alignment,
            aria_label: "Text alignment",
            class: "hairline-divide-x divide-background gap-0",
            ToggleGroupItem { value: "left", aria_label: "Align left", class: ITEM, AlignLeftIcon {
            } }
            ToggleGroupItem { value: "center", aria_label: "Align center", class: ITEM, AlignCenterIcon {
            } }
            ToggleGroupItem { value: "right", aria_label: "Align right", class: ITEM, AlignRightIcon {
            } }
            ToggleGroupItem { value: "justify", aria_label: "Align justify", class: ITEM, AlignJustifyIcon {
            } }
        }
    }
}
