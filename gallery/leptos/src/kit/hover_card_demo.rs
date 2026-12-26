use leptos::prelude::*;

use crate::components::ui::avatar::Avatar;
use crate::components::ui::hover_card::{HoverCard, HoverCardContent, HoverCardTrigger};

const PERSON: &str = "Lena Fischer";

#[component]
pub fn HoverCardDemo() -> impl IntoView {
    view! {
        <div class="text-muted-foreground text-[13px]">
            "Assigned to "
            <HoverCard>
                <HoverCardTrigger
                    class="text-foreground focus-visible:ring-ring/25 rounded-sm font-medium underline-offset-4 outline-none hover:underline focus-visible:ring-[3px]"
                    attr:href="#lena-fischer"
                >
                    {PERSON}
                </HoverCardTrigger>
                <HoverCardContent class="flex flex-col gap-3">
                    <div class="flex items-center gap-3">
                        <Avatar class="size-10" seed=PERSON attr:aria-hidden="true" />
                        <div class="flex flex-col gap-0.5">
                            <p class="text-sm font-medium">{PERSON}</p>
                            <p class="text-muted-foreground text-xs">"Product designer"</p>
                        </div>
                    </div>
                    <p class="text-muted-foreground">
                        "Leads the design system and the onboarding flow at Atlas Studio."
                    </p>
                </HoverCardContent>
            </HoverCard>
        </div>
    }
}

pub fn render() -> AnyView {
    view! { <HoverCardDemo /> }.into_any()
}
