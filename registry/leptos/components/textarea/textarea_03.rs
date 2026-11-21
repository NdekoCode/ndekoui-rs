use leptos::prelude::*;
use ndekoui_leptos::use_id;

use crate::components::ui::label::Label;
use crate::components::ui::textarea::Textarea;

/// A field with a short hint below, read out with the field.
#[component]
pub fn Textarea03() -> impl IntoView {
    let id = use_id();
    let hint_id = format!("{id}-hint");
    view! {
        <div class="flex w-full max-w-xs flex-col gap-2">
            <Label attr:r#for=id.clone()>"Bug report"</Label>
            <Textarea
                attr:id=id.clone()
                attr:placeholder="What did you expect, and what happened instead?"
                attr:aria-describedby=hint_id.clone()
            />
            <p id=hint_id.clone() class="text-muted-foreground text-xs">
                "Steps to reproduce help us fix it faster."
            </p>
        </div>
    }
}
