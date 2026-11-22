use leptos::prelude::*;
use ndekoui_leptos::icons::LayersIcon;

use crate::components::ui::hover_card::{HoverCard, HoverCardContent, HoverCardTrigger};

const LINK: &str = "text-primary-ink rounded-sm text-[13px] font-medium underline-offset-4 hover:underline focus-visible:outline-none focus-visible:ring-[3px] focus-visible:ring-ring/25";

/// A changelog link that previews a cover, a title and a summary.
#[component]
pub fn Tooltip06() -> impl IntoView {
    view! {
        <HoverCard>
            <HoverCardTrigger attr:href="#" class=LINK>"What's new in 2.4"</HoverCardTrigger>
            <HoverCardContent class="flex w-72 flex-col gap-3 p-3">
                <div
                    class="bg-foreground/[0.04] flex aspect-video items-center justify-center rounded-lg"
                    aria-hidden="true"
                >
                    <span
                        class="gem-plate flex size-10 items-center justify-center rounded-xl [--gem:var(--primary)]"
                    >
                        <LayersIcon class="size-5" />
                    </span>
                </div>
                <div class="flex flex-col gap-1">
                    <p class="font-medium">"Saved views"</p>
                    <p class="text-muted-foreground text-xs">
                        "Keep any mix of filters and sorting as a view, then share it with your team in one link."
                    </p>
                </div>
            </HoverCardContent>
        </HoverCard>
    }
}
