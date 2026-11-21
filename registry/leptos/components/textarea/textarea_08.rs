use leptos::prelude::*;
use ndekoui_leptos::use_id;

use crate::components::ui::label::Label;
use crate::components::ui::textarea::Textarea;

/// A field that starts at two lines before it grows.
#[component]
pub fn Textarea08() -> impl IntoView {
    let id = use_id();
    view! {
        <div class="flex w-full max-w-xs flex-col gap-2">
            <Label attr:r#for=id.clone()>"Reply"</Label>
            <Textarea
                attr:id=id.clone()
                attr:placeholder="Write a short reply"
                class="min-h-12"
                attr:rows=2
            />
        </div>
    }
}
