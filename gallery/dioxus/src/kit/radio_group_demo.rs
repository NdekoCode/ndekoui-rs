use dioxus::prelude::*;

use crate::components::ui::label::Label;
use crate::components::ui::radio_group::{RadioGroup, RadioGroupItem};

#[component]
pub fn RadioGroupDemo() -> Element {
    rsx! {
        RadioGroup { default_value: "weekly", "aria-label": "Digest frequency",
            Label {
                RadioGroupItem { value: "daily" }
                "Daily digest"
            }
            Label {
                RadioGroupItem { value: "weekly" }
                "Weekly digest"
            }
            Label {
                RadioGroupItem { value: "never" }
                "No digest"
            }
        }
    }
}

pub fn render() -> Element {
    rsx! {
        RadioGroupDemo {}
    }
}
