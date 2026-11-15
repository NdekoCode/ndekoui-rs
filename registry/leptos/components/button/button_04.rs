use leptos::prelude::*;
use ndekoui_leptos::icons::ArchiveIcon;

use crate::components::ui::button::Button;

/// A primary pill with a dimmed icon before its label.
#[component]
pub fn Button04() -> impl IntoView {
    view! {
        <Button>
            <ArchiveIcon class="-ms-1 opacity-60" />
            "Archive"
        </Button>
    }
}
