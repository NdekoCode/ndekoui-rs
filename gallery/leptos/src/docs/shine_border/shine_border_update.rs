//! The update notice of ndekoui's Shine Border page, as
//! `app/docs/shine-border/shine-border-update.tsx` draws it.

use leptos::prelude::*;
use ndekoui_leptos::icons::RocketIcon;

use crate::components::core::shine_border::ShineBorder;
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};

#[component]
pub fn ShineBorderUpdate() -> impl IntoView {
    view! {
        <div class="bg-card hairline-ring ring-border relative w-full max-w-sm rounded-xl p-4 shadow-[0_1px_2px_rgb(0_0_0/0.04)]">
            <div class="flex items-start gap-3">
                <span class="gem-plate flex size-9 shrink-0 items-center justify-center rounded-lg [--gem:var(--primary)]">
                    <RocketIcon class="size-4" />
                </span>
                <div class="min-w-0">
                    <p class="text-sm font-medium">"Version 4.2 is ready"</p>
                    <p class="text-muted-foreground mt-0.5 text-xs">
                        "Restart the app to get offline mode and faster search"
                    </p>
                </div>
            </div>
            <div class="mt-4 flex justify-end gap-2">
                <Button variant=ButtonVariant::Ghost size=ButtonSize::Sm>
                    "Later"
                </Button>
                <Button size=ButtonSize::Sm>"Restart now"</Button>
            </div>
            <ShineBorder />
        </div>
    }
}
