use dioxus::prelude::*;

use crate::components::ui::label::Label;
use crate::components::ui::switch::Switch;

#[component]
pub fn SwitchDemo() -> Element {
    rsx! {
        div { class: "flex flex-col gap-3",
            Label {
                Switch { default_checked: true }
                "Show weekends"
            }
            Label {
                Switch {}
                "Send a daily digest"
            }
            Label {
                Switch { disabled: true }
                "Share with guests"
            }
        }
    }
}

pub fn render() -> Element {
    rsx! {
        SwitchDemo {}
    }
}
