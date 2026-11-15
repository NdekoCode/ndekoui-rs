use leptos::prelude::*;
use ndekoui_leptos::cn;
use ndekoui_leptos::icons::ArrowRightIcon;

use crate::components::lib::recipes::FOCUS_RING;
use crate::components::ui::status_orb::{StatusOrb, StatusOrbSize, StatusOrbTone};

/// A warning on its soft pair with a link that leads to the fix.
#[component]
pub fn Alert10() -> impl IntoView {
    let class = cn(&[
        "group inline-flex items-center gap-1 rounded-sm text-[13px] leading-5 font-medium whitespace-nowrap",
        FOCUS_RING,
    ]);
    view! {
        <div
            role="alert"
            class="bg-warning/10 text-warning-foreground hairline-ring ring-warning/25 flex items-start gap-3 rounded-xl px-4 py-2.5"
        >
            <StatusOrb tone=StatusOrbTone::Warning size=StatusOrbSize::Sm />
            <div class="flex grow justify-between gap-3 py-0.5">
                <p class="text-[13px] leading-5">"Some details are missing from your profile."</p>
                <a href="#" class=class>
                    "Complete profile"
                    <ArrowRightIcon
                        class="size-4 opacity-60 transition-transform group-hover:translate-x-0.5"
                    />
                </a>
            </div>
        </div>
    }
}
