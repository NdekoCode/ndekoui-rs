use leptos::prelude::*;
use ndekoui_leptos::icons::GlobeIcon;

use crate::components::ui::hover_card::{HoverCard, HoverCardContent, HoverCardTrigger};

const LINK: &str = "text-primary-ink rounded-sm font-medium underline-offset-4 hover:underline focus-visible:outline-none focus-visible:ring-[3px] focus-visible:ring-ring/25";

/// A link that previews a short notice led by an icon.
#[component]
pub fn Tooltip05() -> impl IntoView {
    view! {
        <p class="text-muted-foreground text-[13px]">
            "Workspace data is stored in"
            {" "}
            <HoverCard>
                <HoverCardTrigger attr:href="#" class=LINK>"Frankfurt"</HoverCardTrigger>
                <HoverCardContent class="flex w-72 gap-3 p-3">
                    <GlobeIcon class="text-muted-foreground mt-0.5 size-4 shrink-0" />
                    <div class="flex flex-col gap-1">
                        <p class="font-medium">"Data stays in the EU"</p>
                        <p class="text-muted-foreground text-xs">
                            "Files, backups and logs are kept in Frankfurt and never copied outside the European Union."
                        </p>
                    </div>
                </HoverCardContent>
            </HoverCard>
            "."
        </p>
    }
}
