use leptos::prelude::*;
use ndekoui_leptos::icons::ArrowLeftIcon;

use crate::components::ui::button::{Button, ButtonVariant};

/// A ghost button whose arrow nudges back on hover.
#[component]
pub fn Button08() -> impl IntoView {
    view! {
        <Button variant=ButtonVariant::Ghost>
            <ArrowLeftIcon
                class="-ms-1 opacity-60 transition-transform group-hover/button:-translate-x-0.5"
            />
            "Back"
        </Button>
    }
}
