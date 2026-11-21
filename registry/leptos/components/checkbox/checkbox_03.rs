use leptos::prelude::*;
use ndekoui_leptos::use_id;

use crate::components::ui::checkbox::Checkbox;
use crate::components::ui::label::Label;

/// A checked box filled with the success hue instead of the primary.
#[component]
pub fn Checkbox03() -> impl IntoView {
    let id = use_id();
    view! {
        <div class="flex items-center gap-2 [--primary:var(--success)] [--ring:var(--success)]">
            <Checkbox id=id.clone() default_checked=true />
            <Label attr:r#for=id.clone()>"Mark invoice as paid"</Label>
        </div>
    }
}
