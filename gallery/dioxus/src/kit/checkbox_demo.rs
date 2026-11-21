//! The checkbox's demo, as `app/kit/_demos/forms-demos.tsx` draws it in
//! ndekoui.

use dioxus::prelude::*;

use crate::components::ui::checkbox::Checkbox;
use crate::components::ui::label::Label;

/// Three labelled checkboxes: ticked, clear, and ticked but disabled.
#[component]
pub fn CheckboxDemo() -> Element {
    rsx! {
        div { class: "flex flex-col gap-3",
            Label {
                Checkbox { default_checked: true }
                "Email me when a task is assigned"
            }
            Label {
                Checkbox {}
                "Include weekends in estimates"
            }
            Label {
                Checkbox { disabled: true, default_checked: true }
                "Sync with my calendar"
            }
        }
    }
}

/// The demo, for its tile on the kit page.
pub fn render() -> Element {
    rsx! {
        CheckboxDemo {}
    }
}
