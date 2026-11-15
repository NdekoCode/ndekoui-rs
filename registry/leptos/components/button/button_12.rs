use leptos::prelude::*;

use crate::components::ui::button::{Button, ButtonVariant};

/// A ghost cancel next to the primary save.
#[component]
pub fn Button12() -> impl IntoView {
    view! {
        <div class="inline-flex items-center gap-2">
            <Button variant=ButtonVariant::Ghost>"Cancel"</Button>
            <Button>"Save"</Button>
        </div>
    }
}
