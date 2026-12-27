use leptos::prelude::*;

use crate::components::ui::button::{Button, ButtonVariant};

#[component]
pub fn Button12() -> impl IntoView {
    view! {
        <div class="inline-flex flex-wrap items-center gap-2">
            <Button variant=ButtonVariant::Ghost>"Cancel"</Button>
            <Button>"Save"</Button>
        </div>
    }
}
