use leptos::prelude::*;
use ndekoui_leptos::icons::ArrowRightIcon;

#[component]
pub fn AnnouncementBar() -> impl IntoView {
    view! {
        <div class="bg-foreground/[0.03] relative z-50 shadow-[0_1px_0_var(--border)]">
            <p class="text-muted-foreground mx-auto flex max-w-6xl flex-wrap items-center justify-center gap-x-2 gap-y-1 px-4 py-2 text-center text-[13px]">
                <span>
                    <span class="text-foreground font-medium">"New: the AI kit. "</span>
                    <span class="max-sm:hidden">"Prompts, answers, agents, runs and reviews."</span>
                </span>
                <a
                    href="/components#ai"
                    class="text-foreground focus-visible:ring-ring/50 inline-flex items-center gap-1 rounded-sm font-medium underline-offset-4 outline-none hover:underline focus-visible:ring-[3px]"
                >
                    "See the AI kit"
                    <ArrowRightIcon class="size-3.5" />
                </a>
            </p>
        </div>
    }
}
