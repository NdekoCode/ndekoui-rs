use dioxus::prelude::*;
use ndekoui_dioxus::use_id;

use crate::components::ui::checkbox::Checkbox;
use crate::components::ui::label::Label;

/// A select all box that starts half checked.
#[component]
pub fn Checkbox02() -> Element {
    let mut is_checked = use_signal(|| false);
    let mut is_indeterminate = use_signal(|| true);
    let id = use_id();
    let checked = is_checked();
    let indeterminate = is_indeterminate();
    let change_checked = move |next_checked: bool| {
        is_indeterminate.set(false);
        is_checked.set(next_checked);
    };
    rsx! {
        div { class: "flex items-center gap-2",
            Checkbox {
                id: "{id}",
                checked,
                indeterminate,
                on_checked_change: change_checked,
            }
            Label { r#for: "{id}", "Select all tasks" }
        }
    }
}
