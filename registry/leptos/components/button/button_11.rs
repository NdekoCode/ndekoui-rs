use leptos::prelude::*;
use ndekoui_leptos::icons::ChevronDownIcon;

use crate::components::ui::button::Button;

#[component]
pub fn Button11() -> impl IntoView {
    view! {
        <Button>
            "Export"
            <ChevronDownIcon class="-me-1 opacity-60" />
        </Button>
    }
}
