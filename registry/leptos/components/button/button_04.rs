use leptos::prelude::*;
use ndekoui_leptos::icons::ArchiveIcon;

use crate::components::ui::button::Button;

#[component]
pub fn Button04() -> impl IntoView {
    view! {
        <Button>
            <ArchiveIcon class="-ms-1 opacity-60" />
            "Archive"
        </Button>
    }
}
