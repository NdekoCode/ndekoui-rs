use leptos::prelude::*;
use ndekoui_leptos::icons::{ArrowRightIcon, CalendarCheckIcon};

use crate::components::ui::chat_motion::Fold;

use super::data::FEATURE;

#[component]
pub fn FeatureNote(id: String, is_open: Signal<bool>) -> impl IntoView {
    let open = Signal::derive(move || is_open.get());
    let href = FEATURE.href;
    view! {
        <Fold open=open id=id.clone()>
            <div class="pt-6">
                <div class="bg-foreground/[0.04] flex items-start gap-3 rounded-xl p-4">
                    <span
                        class="keycap-3d text-primary-ink flex size-9 shrink-0 items-center justify-center rounded-lg"
                    >
                        <CalendarCheckIcon />
                    </span>
                    <div class="flex min-w-0 flex-col items-start gap-1">
                        <p class="text-sm font-medium">{FEATURE.name}</p>
                        <p class="text-muted-foreground text-[13px] leading-5 text-pretty">
                            {FEATURE.text}
                        </p>
                        <a
                            href=href
                            class="text-primary-ink focus-visible:ring-ring/25 -mx-1 mt-1 inline-flex items-center gap-1 rounded-sm px-1 text-[13px] font-medium underline-offset-4 outline-none hover:underline focus-visible:ring-[3px]"
                        >
                            {FEATURE.link_label}
                            <ArrowRightIcon class="size-3.5" />
                        </a>
                    </div>
                </div>
            </div>
        </Fold>
    }
}
