use leptos::prelude::*;
use ndekoui_leptos::use_id;

use crate::components::ui::button::{Button, ButtonVariant};
use crate::components::ui::label::Label;
use crate::components::ui::textarea::Textarea;

/// A field with a send button as wide as the field.
#[component]
pub fn Textarea12() -> impl IntoView {
    let id = use_id();
    view! {
        <div class="flex w-full max-w-xs flex-col gap-2">
            <Label attr:r#for=id.clone()>"Comment"</Label>
            <Textarea attr:id=id.clone() attr:placeholder="Leave a comment" />
            <Button variant=ButtonVariant::Outline class="w-full">"Send comment"</Button>
        </div>
    }
}
