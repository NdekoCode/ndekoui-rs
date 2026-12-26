use leptos::prelude::*;
use ndekoui_leptos::icons::DownloadIcon;

use crate::components::ui::button::{Button, ButtonVariant};

#[component]
pub fn Button07() -> impl IntoView {
    view! {
        <Button variant=ButtonVariant::Outline>
            "Export"
            <DownloadIcon class="-me-1 opacity-60" />
        </Button>
    }
}
