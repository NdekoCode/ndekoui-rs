use leptos::prelude::*;
use ndekoui_leptos::icons::ZapIcon;

use crate::components::ui::badge::Badge;

#[component]
pub fn Badge03() -> impl IntoView {
    view! {
        <Badge>
            <ZapIcon class="-ms-0.5 opacity-60" />
            "Pro"
        </Badge>
    }
}
