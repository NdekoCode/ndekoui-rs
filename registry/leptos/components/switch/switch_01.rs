use leptos::prelude::*;
use ndekoui_leptos::use_id;

use crate::components::ui::label::Label;
use crate::components::ui::switch::Switch;

/// A switch named for screen readers only.
#[component]
pub fn Switch01() -> impl IntoView {
    let id = use_id();
    view! {
        <div class="inline-flex items-center gap-2">
            <Switch id=id.clone() />
            <Label attr:r#for=id.clone() class="sr-only">"Enable notifications"</Label>
        </div>
    }
}
