//! The radio group's demo, as `app/kit/_demos/forms-demos.tsx` draws it in
//! ndekoui.

use dioxus::prelude::*;

use crate::components::ui::label::Label;
use crate::components::ui::radio_group::{RadioGroup, RadioGroupItem};

/// Three labelled digest frequencies, the weekly one picked.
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

/// The demo, for its tile on the kit page.
pub fn render() -> Element {
    rsx! {
        RadioGroupDemo {}
    }
}
