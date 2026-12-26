use dioxus::prelude::*;

use crate::components::button::{Button, ButtonSize};

#[component]
pub fn Button03() -> Element {
    rsx! {
        Button { size: ButtonSize::Lg, "Get started" }
    }
}
