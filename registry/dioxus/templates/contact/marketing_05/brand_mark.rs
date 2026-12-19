use dioxus::prelude::*;

/// The Driftdesk mark: an inbox tray on a rounded tile.
#[component]
pub fn DriftdeskMark() -> Element {
    rsx! {
        svg {
            "viewBox": "0 0 24 24",
            "aria-hidden": "true",
            class: "size-6 shrink-0",
            rect {
                "width": "24",
                "height": "24",
                "rx": "7",
                class: "fill-primary",
            }
            path {
                "d": "M8 6.5h8A1.5 1.5 0 0 1 17.5 8v8a1.5 1.5 0 0 1-1.5 1.5H8A1.5 1.5 0 0 1 6.5 16V8A1.5 1.5 0 0 1 8 6.5Z",
                class: "fill-white/25",
            }
            path {
                "d": "M6.5 13h3.25l.9 1.5h2.7l.9-1.5h3.25v3a1.5 1.5 0 0 1-1.5 1.5H8A1.5 1.5 0 0 1 6.5 16Z",
                class: "fill-white",
            }
            path {
                "d": "M9.5 9.5h5",
                "fill": "none",
                "stroke-width": "1.5",
                "stroke-linecap": "round",
                class: "stroke-white",
            }
        }
    }
}
