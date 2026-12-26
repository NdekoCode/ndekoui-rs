use leptos::prelude::*;
use ndekoui_leptos::icons::PlusIcon;

use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};

#[component]
pub fn Button20() -> impl IntoView {
    view! {
        <Button variant=ButtonVariant::Outline size=ButtonSize::Icon attr:aria-label="Add item">
            <PlusIcon />
        </Button>
    }
}
