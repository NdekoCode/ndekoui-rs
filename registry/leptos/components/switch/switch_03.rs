use leptos::prelude::*;
use ndekoui_leptos::use_id;

use crate::components::ui::label::Label;
use crate::components::ui::switch::Switch;

/// A switch that turns the success hue when it is on.
#[component]
pub fn Switch03() -> impl IntoView {
    let id = use_id();
    view! {
        <div
            class="inline-flex items-center gap-2 [--primary:var(--success)] [--ring:var(--success)]"
        >
            <Switch id=id.clone() default_checked=true />
            <Label attr:r#for=id.clone() class="sr-only">"Accept new orders"</Label>
        </div>
    }
}
