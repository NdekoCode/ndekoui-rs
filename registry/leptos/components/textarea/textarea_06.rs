use leptos::prelude::*;
use ndekoui_leptos::use_id;

use crate::components::ui::label::Label;
use crate::components::ui::textarea::Textarea;

/// An invalid field with the message that explains the fix.
#[component]
pub fn Textarea06() -> impl IntoView {
    let id = use_id();
    let error_id = format!("{id}-error");
    view! {
        <div class="flex w-full max-w-xs flex-col gap-2">
            <Label attr:r#for=id.clone()>"Feedback"</Label>
            <Textarea
                attr:id=id.clone()
                attr:placeholder="Leave a comment"
                default_value="Hello!"
                attr:aria-invalid="true"
                attr:aria-describedby=error_id.clone()
            />
            <p id=error_id.clone() class="text-destructive-ink text-xs">
                "Write at least 10 characters so we can act on it."
            </p>
        </div>
    }
}
