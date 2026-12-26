use dioxus::prelude::*;

use crate::components::ui::button::{Button, ButtonSize};

#[component]
pub fn Button03() -> Element {
    rsx! {
        Button { size: ButtonSize::Lg, "Get started" }
    }
}
