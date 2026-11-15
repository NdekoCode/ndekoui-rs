use leptos::prelude::*;
use ndekoui_leptos::icons::ChevronRightIcon;

use crate::components::ui::button::{Button, ButtonVariant};

/// A two-line outline button with a title, a hint and a chevron.
#[component]
pub fn Button54() -> impl IntoView {
    view! {
        <Button variant=ButtonVariant::Outline class="h-auto gap-4 px-5 py-3 text-start">
            <span class="flex flex-col gap-1">
                <span>"Talent Agency"</span>
                <span class="text-muted-foreground font-normal whitespace-break-spaces">
                    "Matches for your roster"
                </span>
            </span>
            <ChevronRightIcon
                class="opacity-60 transition-transform group-hover/button:translate-x-0.5"
            />
        </Button>
    }
}
