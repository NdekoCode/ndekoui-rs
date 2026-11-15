use leptos::prelude::*;
use ndekoui_leptos::icons::ChevronDownIcon;

use crate::components::ui::button::Button;

/// A primary pill with a chevron that hints at more choices.
#[component]
pub fn Button11() -> impl IntoView {
    view! {
        <Button>
            "Export"
            <ChevronDownIcon class="-me-1 opacity-60" />
        </Button>
    }
}
