use leptos::prelude::*;
use ndekoui_leptos::cn;
use ndekoui_leptos::icons::BookOpenIcon;

use crate::components::lib::recipes::FOCUS_RING;
use crate::components::ui::hover_card::{HoverCard, HoverCardContent, HoverCardTrigger};

/// A cover link that previews the article with an arrow.
#[component]
pub fn Tooltip12() -> impl IntoView {
    let class = cn(&[
        "bg-foreground/[0.04] hairline-ring ring-border flex size-16 items-center justify-center rounded-lg",
        FOCUS_RING,
    ]);
    view! {
        <HoverCard>
            <HoverCardTrigger
                attr:href="#"
                attr:aria-label="Building a design system with tokens and hairlines"
                class=class
            >
                <span
                    class="gem-plate flex size-8 items-center justify-center rounded-lg [--gem:var(--primary)]"
                >
                    <BookOpenIcon class="size-4" />
                </span>
            </HoverCardTrigger>
            <HoverCardContent show_arrow=true class="flex w-72 flex-col gap-3">
                <div class="flex flex-col gap-1">
                    <p class="text-sm font-medium text-balance">
                        "Building a design system with tokens and hairlines"
                    </p>
                    <p class="text-muted-foreground">
                        "How to set up colour tokens, one-pixel lines and floating surfaces that read the same in light and dark themes."
                    </p>
                </div>
                <p class="text-muted-foreground flex items-center gap-2 text-xs">
                    <span>"8 min read"</span>
                    <span aria-hidden="true">"·"</span>
                    <span>"Updated 2 days ago"</span>
                </p>
            </HoverCardContent>
        </HoverCard>
    }
}
