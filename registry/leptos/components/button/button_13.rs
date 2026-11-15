use leptos::prelude::*;
use ndekoui_leptos::icons::LoaderIcon;

use crate::components::ui::button::Button;

/// A disabled pill with a spinning loader while work runs.
#[component]
pub fn Button13() -> impl IntoView {
    view! {
        <Button disabled=true>
            <LoaderIcon class="-ms-1 animate-spin" />
            "Saving"
        </Button>
    }
}
