//! One line of news at the top of the home page, as
//! `app/_home/announcement-bar.tsx` draws it: above the header, across the
//! window.

use leptos::prelude::*;
use ndekoui_leptos::icons::ArrowRightIcon;

#[component]
pub fn AnnouncementBar() -> impl IntoView {
    view! {
        <div class="dark bg-background text-foreground relative z-50 shadow-[0_1px_0_var(--border)]">
            <p class="mx-auto flex max-w-6xl flex-wrap items-center justify-center gap-x-2 gap-y-1 px-4 py-2 text-center text-[13px]">
                <span class="text-muted-foreground">
                    "New: the AI kit, with prompts, answers, agents, runs and reviews"
                </span>
                <a
                    href="/components#ai"
                    class="focus-visible:ring-ring/50 inline-flex items-center gap-1 rounded-sm font-medium underline-offset-4 outline-none hover:underline focus-visible:ring-[3px]"
                >
                    "See the AI kit"
                    <ArrowRightIcon class="size-3.5" />
                </a>
            </p>
        </div>
    }
}
