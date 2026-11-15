use leptos::prelude::*;
use ndekoui_leptos::icons::XIcon;

use crate::components::ui::button::{Button, ButtonVariant};

/// A grey pill with a cross icon for dismissing.
#[component]
pub fn Button06() -> impl IntoView {
    view! {
        <Button variant=ButtonVariant::Secondary>
            <XIcon class="-ms-1 opacity-60" />
            "Dismiss"
        </Button>
    }
}
