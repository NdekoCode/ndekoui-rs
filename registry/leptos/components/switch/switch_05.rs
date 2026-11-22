use leptos::prelude::*;
use ndekoui_leptos::use_id;

use crate::components::ui::label::Label;
use crate::components::ui::switch::Switch;

const SQUARE_SWITCH: &str = "rounded-sm [&_[data-slot=switch-thumb]]:rounded-[4px]";

/// A switch with a rounded square track and thumb.
#[component]
pub fn Switch05() -> impl IntoView {
    let id = use_id();
    view! {
        <div class="inline-flex items-center gap-2">
            <Switch id=id.clone() class=SQUARE_SWITCH />
            <Label attr:r#for=id.clone() class="sr-only">"Snap to grid"</Label>
        </div>
    }
}
