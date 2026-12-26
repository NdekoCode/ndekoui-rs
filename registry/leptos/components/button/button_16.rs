use leptos::prelude::*;
use ndekoui_leptos::icons::PrinterIcon;

use crate::components::ui::button::{Button, ButtonVariant};
use crate::components::ui::kbd::Kbd;

#[component]
pub fn Button16() -> impl IntoView {
    view! {
        <Button variant=ButtonVariant::Outline>
            <PrinterIcon class="-ms-1 opacity-60" />
            "Print"
            <Kbd class="ms-1 -me-1">"⌘P"</Kbd>
        </Button>
    }
}
