use dioxus::prelude::*;
use ndekoui_dioxus::tree::{CheckedState, TreeItemInstance};

use crate::components::ui::checkbox::Checkbox;

#[component]
pub fn ItemCheckbox(item: TreeItemInstance) -> Element {
    let state = item.checked_state();
    let is_checked = state == CheckedState::Checked;
    let is_partly_checked = state == CheckedState::Indeterminate;
    let name = item.name();

    rsx! {
        Checkbox {
            checked: is_checked,
            indeterminate: is_partly_checked,
            on_checked_change: move |_| item.toggle_checked_state(),
            aria_label: name,
            class: "mb-0.5",
        }
    }
}
