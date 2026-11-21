use leptos::prelude::*;

use crate::components::ui::status_orb::{StatusOrb, StatusOrbSize, StatusOrbTone};

/// A card with an info orb for a quick note.
#[component]
pub fn Alert07() -> impl IntoView {
    view! {
        <div
            role="status"
            class="bg-card hairline-ring ring-border flex items-start gap-3 rounded-xl px-4 py-2.5 shadow-[0_1px_2px_rgb(0_0_0/0.04)]"
        >
            <StatusOrb tone=StatusOrbTone::Info size=StatusOrbSize::Sm />
            <p class="py-0.5 text-[13px] leading-5">
                "Invoices are now sent on the first day of each month."
            </p>
        </div>
    }
}
