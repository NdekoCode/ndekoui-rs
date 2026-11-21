use leptos::prelude::*;

use crate::components::ui::status_orb::{StatusOrb, StatusOrbSize, StatusOrbTone};

/// The same confirmation drawn on the soft success pair.
#[component]
pub fn Alert06() -> impl IntoView {
    view! {
        <div
            role="status"
            class="bg-success/10 text-success-foreground hairline-ring ring-success/25 flex items-start gap-3 rounded-xl px-4 py-2.5"
        >
            <StatusOrb tone=StatusOrbTone::Success size=StatusOrbSize::Sm />
            <p class="py-0.5 text-[13px] leading-5">"Your changes have been saved."</p>
        </div>
    }
}
