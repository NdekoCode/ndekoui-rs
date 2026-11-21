use dioxus::prelude::*;
use ndekoui_dioxus::cn;

#[component]
pub fn TidepostMark(#[props(into)] class: Option<String>) -> Element {
    let caller_classes = class.unwrap_or_default();
    let class = cn(&["size-6 shrink-0", &caller_classes]);
    rsx! {
        svg { "viewBox": "0 0 24 24", "aria-hidden": "true", class,
            rect {
                width: "24",
                height: "24",
                "rx": "7",
                class: "fill-primary",
            }
            path {
                "d": "M5.5 10.5c2.2-1.8 4.3-1.8 6.5 0s4.3 1.8 6.5 0",
                "fill": "none",
                "stroke-width": "2",
                "stroke-linecap": "round",
                class: "stroke-white",
            }
            path {
                "d": "M5.5 14.5c2.2-1.8 4.3-1.8 6.5 0s4.3 1.8 6.5 0",
                "fill": "none",
                "stroke-width": "2",
                "stroke-linecap": "round",
                class: "stroke-white/60",
            }
        }
    }
}
