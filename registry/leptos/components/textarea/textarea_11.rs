use leptos::prelude::*;
use ndekoui_leptos::use_id;

use crate::components::ui::button::{Button, ButtonVariant};
use crate::components::ui::label::Label;
use crate::components::ui::textarea::Textarea;

/// A field with its send button aligned to the end.
#[component]
pub fn Textarea11() -> impl IntoView {
    let id = use_id();
    view! {
        <div class="flex w-full max-w-xs flex-col gap-2">
            <Label attr:r#for=id.clone()>"Comment"</Label>
            <Textarea attr:id=id.clone() attr:placeholder="Leave a comment" />
            <div class="flex justify-end">
                <Button variant=ButtonVariant::Outline>"Send comment"</Button>
            </div>
        </div>
    }
}
