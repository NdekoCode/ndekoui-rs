use leptos::prelude::*;
use ndekoui_leptos::icons::{ArrowRightIcon, MailIcon};

use crate::components::ui::button::{Button, ButtonVariant};

/// A grey pill with a mail icon and an arrow that nudges on hover.
#[component]
pub fn Button10() -> impl IntoView {
    view! {
        <Button variant=ButtonVariant::Secondary>
            <MailIcon class="-ms-1 opacity-60" />
            "Email"
            <ArrowRightIcon
                class="-me-1 opacity-60 transition-transform group-hover/button:translate-x-0.5"
            />
        </Button>
    }
}
