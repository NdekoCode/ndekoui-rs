use leptos::prelude::*;

use crate::components::ui::hover_card::{HoverCard, HoverCardContent, HoverCardTrigger};

const LINK: &str = "text-primary-ink rounded-sm font-medium underline-offset-4 hover:underline focus-visible:outline-none focus-visible:ring-[3px] focus-visible:ring-ring/25";

/// A term in a sentence that opens its definition on hover.
#[component]
pub fn Tooltip04() -> impl IntoView {
    view! {
        <p class="text-muted-foreground max-w-xs text-[13px]">
            "The Team plan bills"
            {" "}
            <HoverCard>
                <HoverCardTrigger attr:href="#" class=LINK>"by build minute"</HoverCardTrigger>
                <HoverCardContent class="flex flex-col gap-1 p-3">
                    <p class="font-medium">"Build minutes"</p>
                    <p class="text-muted-foreground text-xs">
                        "Each build is billed for the minutes it runs, rounded up to the next minute. Time spent in the queue is free."
                    </p>
                </HoverCardContent>
            </HoverCard>
            ", with the first 400 included every month."
        </p>
    }
}
