use dioxus::prelude::*;

use crate::components::crypto_06::parts::swap_card::SwapCard;

#[component]
pub fn Crypto06() -> Element {
    rsx! {
        SwapCard {}
    }
}

/// The parts this component shares with others of its category.
pub mod parts;
