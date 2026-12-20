use dioxus::prelude::*;

/// The Fernpost mark: an envelope on a round tile.
#[component]
pub fn FernpostMark() -> Element {
    rsx! {
        svg {
            "viewBox": "0 0 24 24",
            "aria-hidden": "true",
            class: "size-6 shrink-0",
            rect {
                "width": "24",
                "height": "24",
                "rx": "12",
                class: "fill-primary",
            }
            path {
                "d": "M7 8.5h10a1 1 0 0 1 1 1v5a1 1 0 0 1-1 1H7a1 1 0 0 1-1-1v-5a1 1 0 0 1 1-1Z",
                class: "fill-white/25",
            }
            path {
                "d": "m6.5 9 5.5 3.75L17.5 9",
                "fill": "none",
                "stroke-width": "1.6",
                "stroke-linecap": "round",
                "stroke-linejoin": "round",
                class: "stroke-white",
            }
        }
    }
}
