use dioxus::prelude::*;

use crate::components::avatar::Avatar;
use crate::components::button::Button;

#[component]
pub fn Button17() -> Element {
    rsx! {
        Button { class: "ps-1",
            Avatar { class: "size-6", seed: "Lena Moss" }
            "@lena.moss"
        }
    }
}
