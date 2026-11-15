use leptos::prelude::*;
use ndekoui_leptos::cn;
use ndekoui_leptos::icons::{ArrowRightIcon, EclipseIcon};

use crate::components::lib::recipes::FOCUS_RING;
use crate::components::ui::status_orb::{StatusOrb, StatusOrbSize, StatusOrbTone};

/// A new feature with a learn more link at the end.
#[component]
pub fn Banner04() -> impl IntoView {
    let class = cn(&[
        "group text-primary-ink inline-flex w-fit items-center gap-1 rounded-sm text-[13px] leading-5 font-medium whitespace-nowrap",
        FOCUS_RING,
    ]);
    view! {
        <div
            class="bg-primary/[0.06] hairline-ring ring-primary/15 dark:bg-primary/10 @container w-full rounded-xl px-4 py-3"
        >
            <div class="flex gap-3">
                <StatusOrb
                    tone=StatusOrbTone::Brand
                    size=StatusOrbSize::Sm
                    glyph=|| view! { <EclipseIcon stroke_width=2.25 /> }
                />
                <div
                    class="flex grow flex-col justify-between gap-2 py-0.5 @xl:flex-row @xl:items-center"
                >
                    <p class="text-[13px] leading-5">
                        "Saved views are here: keep your filters and reopen them in one click."
                    </p>
                    <a href="#" class=class>
                        "Learn more"
                        <ArrowRightIcon
                            class="size-4 opacity-60 transition-transform group-hover:translate-x-0.5"
                        />
                    </a>
                </div>
            </div>
        </div>
    }
}
