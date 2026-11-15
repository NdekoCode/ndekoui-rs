use leptos::prelude::*;

use crate::components::ui::status_orb::{StatusOrb, StatusOrbSize, StatusOrbTone};

/// The same note drawn on the soft info pair.
#[component]
pub fn Alert08() -> impl IntoView {
    view! {
        <div
            role="status"
            class="bg-info/10 text-info-foreground hairline-ring ring-info/25 flex items-start gap-3 rounded-xl px-4 py-2.5"
        >
            <StatusOrb tone=StatusOrbTone::Info size=StatusOrbSize::Sm />
            <p class="py-0.5 text-[13px] leading-5">
                "Invoices are now sent on the first day of each month."
            </p>
        </div>
    }
}
