use leptos::prelude::*;
use ndekoui_leptos::use_id;

use crate::components::ui::label::Label;
use crate::components::ui::textarea::Textarea;

/// A small label that sits on the top edge of the field.
#[component]
pub fn Textarea13() -> impl IntoView {
    let id = use_id();
    view! {
        <div class="group relative w-full max-w-xs">
            <Label
                attr:r#for=id.clone()
                class="bg-card absolute start-1.5 top-0 z-10 -translate-y-1/2 px-1 text-xs group-has-disabled:opacity-50"
            >
                "Cover letter"
            </Label>
            <Textarea attr:id=id.clone() />
        </div>
    }
}
