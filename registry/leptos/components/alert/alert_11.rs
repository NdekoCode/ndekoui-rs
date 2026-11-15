use leptos::prelude::*;

use crate::components::ui::status_orb::{StatusOrb, StatusOrbSize, StatusOrbTone};

/// A card that lists the password rules still unmet.
#[component]
pub fn Alert11() -> impl IntoView {
    view! {
        <div
            role="alert"
            class="bg-card hairline-ring ring-border flex items-start gap-3 rounded-xl px-4 py-3 shadow-[0_1px_2px_rgb(0_0_0/0.04)]"
        >
            <StatusOrb tone=StatusOrbTone::Error size=StatusOrbSize::Sm />
            <div class="flex grow flex-col gap-1 py-0.5 text-[13px] leading-5">
                <p class="font-medium">"Password does not meet the requirements:"</p>
                <ul class="text-muted-foreground list-inside list-disc">
                    <li>"At least 8 characters"</li>
                    <li>"At least one special character"</li>
                </ul>
            </div>
        </div>
    }
}
