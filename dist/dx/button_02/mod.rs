use dioxus::prelude::*;

use crate::components::button::Button;

#[component]
pub fn Button02() -> Element {
    rsx! {
        Button { disabled: true, "Save changes" }
    }
}
