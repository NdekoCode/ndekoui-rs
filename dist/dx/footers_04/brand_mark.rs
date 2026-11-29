use dioxus::prelude::*;
use ndekoui_dioxus::cn;

#[component]
pub fn QuillmintMark(#[props(into)] class: Option<String>) -> Element {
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
                "d": "M17.5 5.5c-6 .5-9.5 4.5-10 11l2-1.5c3-.5 6.5-3.5 8-9.5Z",
                class: "fill-white",
            }
            path {
                "d": "M6.5 18.5h11",
                "fill": "none",
                "stroke-width": "1.5",
                "stroke-linecap": "round",
                class: "stroke-white/60",
            }
        }
    }
}
