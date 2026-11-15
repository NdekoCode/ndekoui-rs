use leptos::prelude::*;

use crate::components::ui::button::{Button, ButtonVariant};

/// An outline pill with a count on a key cap.
#[component]
pub fn Button15() -> impl IntoView {
    view! {
        <Button variant=ButtonVariant::Outline class="gap-3">
            "Messages"
            <span
                class="keycap-3d text-muted-foreground -me-1 inline-flex h-5 min-w-5 items-center justify-center rounded-[5px] px-1 text-[11px] font-medium tabular-nums"
            >
                "18"
            </span>
        </Button>
    }
}
