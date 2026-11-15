use leptos::prelude::*;

use crate::components::ui::status_orb::{StatusOrb, StatusOrbSize, StatusOrbTone};

/// The unmet password rules on the soft destructive pair.
#[component]
pub fn Alert12() -> impl IntoView {
    view! {
        <div
            role="alert"
            class="bg-destructive/10 text-destructive-ink hairline-ring ring-destructive/25 flex items-start gap-3 rounded-xl px-4 py-3"
        >
            <StatusOrb tone=StatusOrbTone::Error size=StatusOrbSize::Sm />
            <div class="flex grow flex-col gap-1 py-0.5 text-[13px] leading-5">
                <p class="font-medium">"Password does not meet the requirements:"</p>
                <ul class="list-inside list-disc opacity-80">
                    <li>"At least 8 characters"</li>
                    <li>"At least one special character"</li>
                </ul>
            </div>
        </div>
    }
}
