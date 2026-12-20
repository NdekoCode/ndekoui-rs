use dioxus::prelude::*;

/// The Tallypot mark: a payment card on a round tile.
#[component]
pub fn TallypotMark() -> Element {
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
            rect {
                "x": "5",
                "y": "7.5",
                "width": "14",
                "height": "9",
                "rx": "2.2",
                "fill": "none",
                "stroke-width": "1.6",
                class: "stroke-primary-foreground",
            }
            rect {
                "x": "5",
                "y": "10.5",
                "width": "14",
                "height": "2",
                class: "fill-primary-foreground/70",
            }
            circle {
                "cx": "9",
                "cy": "14.6",
                "r": "0.9",
                class: "fill-primary-foreground",
            }
        }
    }
}
