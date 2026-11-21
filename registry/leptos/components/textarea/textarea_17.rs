use leptos::prelude::*;
use ndekoui_leptos::use_id;

use crate::components::ui::label::Label;
use crate::components::ui::textarea::Textarea;

/// A field that keeps its height and scrolls instead of growing.
#[component]
pub fn Textarea17() -> impl IntoView {
    let id = use_id();
    view! {
        <div class="flex w-full max-w-xs flex-col gap-2">
            <Label attr:r#for=id.clone()>"Meeting notes"</Label>
            <Textarea
                attr:id=id.clone()
                attr:placeholder="Decisions, owners and next steps"
                class="field-sizing-fixed h-24"
            />
        </div>
    }
}
