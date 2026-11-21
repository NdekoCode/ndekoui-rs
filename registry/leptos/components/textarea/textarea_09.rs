use leptos::prelude::*;
use ndekoui_leptos::use_id;

use crate::components::ui::label::Label;
use crate::components::ui::textarea::Textarea;

/// A dimmed field and label that cannot be edited.
#[component]
pub fn Textarea09() -> impl IntoView {
    let id = use_id();
    view! {
        <div class="group flex w-full max-w-xs flex-col gap-2">
            <Label attr:r#for=id.clone() class="group-has-disabled:opacity-50">"Comment"</Label>
            <Textarea
                attr:id=id.clone()
                attr:disabled=true
                attr:placeholder="Comments are closed"
            />
        </div>
    }
}
