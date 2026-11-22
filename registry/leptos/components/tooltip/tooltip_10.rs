use leptos::prelude::*;
use ndekoui_leptos::cn;

use crate::components::lib::recipes::FOCUS_RING;
use crate::components::ui::avatar::Avatar;
use crate::components::ui::hover_card::{HoverCard, HoverCardContent, HoverCardTrigger};

/// An avatar link that previews the profile behind it.
#[component]
pub fn Tooltip10() -> impl IntoView {
    let class = cn(&["flex rounded-full", FOCUS_RING]);
    view! {
        <HoverCard>
            <HoverCardTrigger attr:href="#" attr:aria-label="Lumen Studio profile" class=class>
                <Avatar class="size-10" seed="Lumen Studio" />
            </HoverCardTrigger>
            <HoverCardContent class="flex w-72 items-start gap-3">
                <Avatar class="size-10" attr:aria-hidden="true" seed="Lumen Studio" />
                <div class="flex flex-col gap-1">
                    <p class="text-sm font-medium">"@lumen_studio"</p>
                    <p class="text-muted-foreground">
                        "Interface kits for small teams who ship every week."
                    </p>
                </div>
            </HoverCardContent>
        </HoverCard>
    }
}
