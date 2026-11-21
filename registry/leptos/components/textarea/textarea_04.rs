use leptos::prelude::*;
use ndekoui_leptos::use_id;

use crate::components::ui::label::Label;
use crate::components::ui::textarea::Textarea;

/// A field that says it is optional beside its label.
#[component]
pub fn Textarea04() -> impl IntoView {
    let id = use_id();
    view! {
        <div class="flex w-full max-w-xs flex-col gap-2">
            <div class="flex items-center justify-between gap-1">
                <Label attr:r#for=id.clone()>"Delivery notes"</Label>
                <span class="text-muted-foreground text-xs">"Optional"</span>
            </div>
            <Textarea attr:id=id.clone() attr:placeholder="Gate code, floor, where to leave it" />
        </div>
    }
}
