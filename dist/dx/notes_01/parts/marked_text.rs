use dioxus::prelude::*;

use super::library::{HIT, pieces_of};

#[component]
pub fn MarkedText(text: &'static str, #[props(into)] query: String) -> Element {
    rsx! {
        for (index, piece) in pieces_of(text, &query).into_iter().enumerate() {
            if piece.is_hit {
                mark { key: "{index}", class: HIT, "{piece.text}" }
            } else {
                span { key: "{index}", "{piece.text}" }
            }
        }
    }
}
