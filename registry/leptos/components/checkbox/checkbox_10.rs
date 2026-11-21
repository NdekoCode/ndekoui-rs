use leptos::prelude::*;
use ndekoui_leptos::use_id;

use crate::components::ui::checkbox::Checkbox;
use crate::components::ui::label::Label;

/// A full-width row with the label first and the box at the end.
#[component]
pub fn Checkbox10() -> impl IntoView {
    let id = use_id();
    view! {
        <div class="flex w-full items-center justify-between gap-2">
            <Checkbox id=id.clone() class="order-1" />
            <Label attr:r#for=id.clone()>"Show completed tasks"</Label>
        </div>
    }
}
