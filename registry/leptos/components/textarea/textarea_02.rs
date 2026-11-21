use leptos::prelude::*;
use ndekoui_leptos::use_id;

use crate::components::ui::label::Label;
use crate::components::ui::textarea::Textarea;

/// A required field marked with an asterisk after its label.
#[component]
pub fn Textarea02() -> impl IntoView {
    let id = use_id();
    view! {
        <div class="flex w-full max-w-xs flex-col gap-2">
            <Label attr:r#for=id.clone() class="gap-1">
                "Message"
                <span class="text-destructive-ink" aria-hidden="true">"*"</span>
            </Label>
            <Textarea
                attr:id=id.clone()
                attr:placeholder="Tell us what happened"
                attr:required=true
            />
        </div>
    }
}
