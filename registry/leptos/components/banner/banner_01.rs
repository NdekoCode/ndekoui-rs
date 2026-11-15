use leptos::prelude::*;

use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};

/// A raised notice that asks to accept or decline cookies.
#[component]
pub fn Banner01() -> impl IntoView {
    view! {
        <div
            role="region"
            aria-label="Cookie consent"
            class="surface-raised @container w-full rounded-xl px-4 py-3"
        >
            <div class="flex flex-col justify-between gap-3 @xl:flex-row @xl:items-center">
                <p class="text-[13px]">
                    "We use cookies to improve your experience, measure site usage and show content that fits you."
                </p>
                <div class="flex flex-wrap gap-2">
                    <Button size=ButtonSize::Sm>"Accept"</Button>
                    <Button variant=ButtonVariant::Outline size=ButtonSize::Sm>"Decline"</Button>
                </div>
            </div>
        </div>
    }
}
