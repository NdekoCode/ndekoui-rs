use dioxus::prelude::*;

use crate::components::ui::button::Button;

/// A primary pill that cannot be pressed yet.
#[component]
pub fn Button02() -> Element {
    rsx! {
        Button { disabled: true, "Save changes" }
    }
}
