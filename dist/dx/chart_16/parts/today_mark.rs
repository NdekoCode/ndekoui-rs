use dioxus::prelude::*;

use super::format::px_of;
use super::scale::percent_of;

#[component]
pub fn TodayMark(ratio: f64, top: f64) -> Element {
    let left = percent_of(ratio);
    let dot_top = px_of(top);
    rsx! {
        div {
            "aria-hidden": "true",
            class: "pointer-events-none absolute inset-y-0 w-0",
            style: "left:{left}",
            span { class: "hairline-l border-foreground/25 absolute inset-y-0 left-0" }
            span { class: "text-muted-foreground absolute top-0 right-1.5 text-[11px] whitespace-nowrap",
                "Today"
            }
            span {
                class: "bg-primary ring-card absolute left-0 size-2 -translate-1/2 rounded-full ring-2",
                style: "top:{dot_top}",
            }
        }
    }
}
