use leptos::prelude::*;
use ndekoui_leptos::use_id;

use crate::components::ui::label::Label;
use crate::components::ui::switch::Switch;

/// A dimmed switch that cannot be changed.
#[component]
pub fn Switch04() -> impl IntoView {
    let id = use_id();
    view! {
        <div class="inline-flex items-center gap-2">
            <Switch id=id.clone() disabled=true />
            <Label attr:r#for=id.clone() class="sr-only">"Single sign-on"</Label>
        </div>
    }
}
