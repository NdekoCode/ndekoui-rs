use leptos::prelude::*;
use ndekoui_leptos::use_id;

use crate::components::ui::label::Label;
use crate::components::ui::textarea::Textarea;

/// A labelled field that grows with its text.
#[component]
pub fn Textarea01() -> impl IntoView {
    let id = use_id();
    view! {
        <div class="flex w-full max-w-xs flex-col gap-2">
            <Label attr:r#for=id.clone()>"Comment"</Label>
            <Textarea attr:id=id.clone() attr:placeholder="Leave a comment" />
        </div>
    }
}
