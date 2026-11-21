use leptos::prelude::*;
use ndekoui_leptos::use_id;

use crate::components::ui::checkbox::Checkbox;
use crate::components::ui::label::Label;

/// A checkbox and its label dimmed because they cannot be changed.
#[component]
pub fn Checkbox04() -> impl IntoView {
    let id = use_id();
    view! {
        <div class="flex items-center gap-2">
            <Checkbox id=id.clone() disabled=true />
            <Label
                attr:r#for=id.clone()
                class="peer-data-disabled:cursor-not-allowed peer-data-disabled:opacity-50"
            >
                "Sync with calendar"
            </Label>
        </div>
    }
}
