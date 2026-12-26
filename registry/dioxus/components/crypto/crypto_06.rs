use dioxus::prelude::*;

use crate::components::crypto::parts::swap_card::SwapCard;

#[component]
pub fn Crypto06() -> Element {
    rsx! {
        SwapCard {}
    }
}
