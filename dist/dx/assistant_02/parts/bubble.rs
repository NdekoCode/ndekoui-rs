#![allow(dead_code, reason = "a screen uses only some of the parts")]

use dioxus::prelude::*;
use ndekoui_dioxus::cn;

use super::panel::ENTER;

const MINE: &str = "bg-primary/10 ms-auto w-fit max-w-[85%] rounded-xl rounded-br-sm px-3 py-2 text-[13px] text-pretty break-words";

const THEIRS: &str =
    "me-auto w-fit max-w-[92%] text-[13px] leading-relaxed text-pretty break-words";

const DOT: &str = "bg-foreground/40 size-1.5 animate-pulse rounded-full";

fn bubble_class_of(is_mine: bool) -> String {
    if is_mine {
        return cn(&[ENTER, MINE]);
    }
    cn(&[ENTER, THEIRS])
}

#[component]
pub fn Bubble(#[props(default)] is_mine: bool, children: Element) -> Element {
    rsx! {
        div { class: bubble_class_of(is_mine), {children} }
    }
}

#[component]
pub fn Thinking(#[props(into)] label: String) -> Element {
    rsx! {
        div { role: "status", class: cn(&[ENTER, "text-muted-foreground flex items-center gap-2 text-xs"]),
            span { "aria-hidden": "true", class: "flex gap-1",
                span { class: DOT }
                span { class: DOT, style: "animation-delay:150ms" }
                span { class: DOT, style: "animation-delay:300ms" }
            }
            "{label}"
        }
    }
}
