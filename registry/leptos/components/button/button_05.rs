use leptos::prelude::*;
use ndekoui_leptos::icons::TrashIcon;

use crate::components::ui::button::{Button, ButtonVariant};

#[component]
pub fn Button05() -> impl IntoView {
    view! {
        <Button variant=ButtonVariant::Destructive>
            <TrashIcon class="-ms-1 opacity-60" />
            "Delete"
        </Button>
    }
}
