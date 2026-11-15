use leptos::prelude::*;

use crate::components::ui::status_orb::{StatusOrb, StatusOrbSize, StatusOrbTone};

/// The same warning drawn on the soft warning pair.
#[component]
pub fn Alert02() -> impl IntoView {
    view! {
        <div
            role="alert"
            class="bg-warning/10 text-warning-foreground hairline-ring ring-warning/25 flex items-start gap-3 rounded-xl px-4 py-2.5"
        >
            <StatusOrb tone=StatusOrbTone::Warning size=StatusOrbSize::Sm />
            <p class="py-0.5 text-[13px] leading-5">
                "Some details are missing from your profile."
            </p>
        </div>
    }
}
