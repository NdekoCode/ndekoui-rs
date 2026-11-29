use dioxus::prelude::*;
use ndekoui_dioxus::cn;

#[component]
pub fn FernwickMark(#[props(into)] class: Option<String>) -> Element {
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
                "d": "M8.5 6h7A2.5 2.5 0 0 1 18 8.5v5a2.5 2.5 0 0 1-2.5 2.5H11l-3 2.5V16a2 2 0 0 1-2-2V8.5A2.5 2.5 0 0 1 8.5 6Z",
                class: "fill-white",
            }
            path {
                "d": "M9.5 10h5M9.5 12.5h3",
                "fill": "none",
                "stroke-width": "1.5",
                "stroke-linecap": "round",
                class: "stroke-primary",
            }
        }
    }
}
