//! The switch's demo, as `app/kit/_demos/forms-demos.tsx` draws it in
//! ndekoui.

use dioxus::prelude::*;

use crate::components::ui::label::Label;
use crate::components::ui::switch::Switch;

/// Three labelled switches: on, off, and off but disabled.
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

/// The demo, for its tile on the kit page.
pub fn render() -> Element {
    rsx! {
        SwitchDemo {}
    }
}
