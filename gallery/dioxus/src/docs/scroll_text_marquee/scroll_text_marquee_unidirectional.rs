//! The two lines of ndekoui's Scroll Text Marquee page, as
//! `app/docs/scroll-text-marquee/scroll-text-marquee-unidirectional.tsx`
//! draws them: one runs left, the other right.

use dioxus::prelude::*;

use crate::components::core::scroll_text_marquee::{ScrollTextMarquee, ScrollTextMarqueeDirection};

#[component]
fn Separator() -> Element {
    rsx! {
        span {
            "aria-hidden": "true",
            class: "text-muted-foreground/40 pl-[0.4em]",
            "/"
        }
    }
}

#[component]
pub fn ScrollTextMarqueeUnidirectional() -> Element {
    rsx! {
        div {
            class: "flex w-full flex-col gap-1 py-12",
            ScrollTextMarquee {
                class: "text-foreground",
                "Plan the week in one view"
                Separator {}
            }
            ScrollTextMarquee {
                direction: ScrollTextMarqueeDirection::Right,
                class: "text-muted-foreground",
                "Ship the small version first"
                Separator {}
            }
        }
    }
}
