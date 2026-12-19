use dioxus::prelude::*;
use ndekoui_dioxus::tree::{CheckedState, TreeItemInstance};

use crate::components::ui::checkbox::Checkbox;

/// The checkbox of a row: checked, partly checked for a folder with only
/// some of its items checked, or empty. The bottom margin matches the gap
/// under each row, so the box sits on the middle of the label.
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
