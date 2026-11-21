use leptos::prelude::*;
use ndekoui_leptos::use_id;

use crate::components::ui::label::Label;
use crate::components::ui::textarea::Textarea;

/// A field that starts at one line and grows up to five.
#[component]
pub fn Textarea19() -> impl IntoView {
    let id = use_id();
    view! {
        <div class="flex w-full max-w-xs flex-col gap-2">
            <Label attr:r#for=id.clone()>"Message"</Label>
            <Textarea
                attr:id=id.clone()
                attr:placeholder="Write a message"
                class="max-h-[6lh] min-h-8 py-1.5"
            />
        </div>
    }
}
