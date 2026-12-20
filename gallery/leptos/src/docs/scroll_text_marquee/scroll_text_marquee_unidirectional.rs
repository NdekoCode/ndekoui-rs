//! The two lines of ndekoui's Scroll Text Marquee page, as
//! `app/docs/scroll-text-marquee/scroll-text-marquee-unidirectional.tsx`
//! draws them: one runs left, the other right.

use leptos::prelude::*;

use crate::components::core::scroll_text_marquee::{ScrollTextMarquee, ScrollTextMarqueeDirection};

#[component]
fn Separator() -> impl IntoView {
    view! {
        <span aria-hidden="true" class="text-muted-foreground/40 pl-[0.4em]">
            "/"
        </span>
    }
}

#[component]
pub fn ScrollTextMarqueeUnidirectional() -> impl IntoView {
    view! {
        <div class="flex w-full flex-col gap-1 py-12">
            <ScrollTextMarquee class="text-foreground">
                "Plan the week in one view"
                <Separator />
            </ScrollTextMarquee>
            <ScrollTextMarquee
                direction=ScrollTextMarqueeDirection::Right
                class="text-muted-foreground"
            >
                "Ship the small version first"
                <Separator />
            </ScrollTextMarquee>
        </div>
    }
}
