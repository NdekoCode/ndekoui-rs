use leptos::prelude::*;
use ndekoui_leptos::cn;
use ndekoui_leptos::icons::{ArrowRightIcon, MailIcon};

use crate::components::lib::recipes::FOCUS_RING;
use crate::components::ui::status_orb::{StatusOrb, StatusOrbSize, StatusOrbTone};

/// A centred announcement that links to the news.
#[component]
pub fn Banner02() -> impl IntoView {
    let class = cn(&[
        "group inline-flex items-center gap-2.5 rounded-md",
        FOCUS_RING,
    ]);
    view! {
        <div
            class="bg-primary/[0.06] hairline-ring ring-primary/15 dark:bg-primary/10 w-full rounded-xl px-4 py-2.5"
        >
            <p class="flex justify-center text-[13px]">
                <a href="#" class=class>
                    <StatusOrb
                        tone=StatusOrbTone::Brand
                        size=StatusOrbSize::Sm
                        glyph=|| view! { <MailIcon stroke_width=2.25 /> }
                    />
                    "Introducing transactional and marketing emails"
                    <ArrowRightIcon
                        class="size-4 shrink-0 opacity-60 transition-transform group-hover:translate-x-0.5"
                    />
                </a>
            </p>
        </div>
    }
}
