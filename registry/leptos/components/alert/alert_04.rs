use leptos::prelude::*;

use crate::components::ui::status_orb::{StatusOrb, StatusOrbSize, StatusOrbTone};

/// The same error drawn on the soft destructive pair.
#[component]
pub fn Alert04() -> impl IntoView {
    view! {
        <div
            role="alert"
            class="bg-destructive/10 text-destructive-ink hairline-ring ring-destructive/25 flex items-start gap-3 rounded-xl px-4 py-2.5"
        >
            <StatusOrb tone=StatusOrbTone::Error size=StatusOrbSize::Sm />
            <p class="py-0.5 text-[13px] leading-5">
                "The export failed. Try again in a few minutes."
            </p>
        </div>
    }
}
