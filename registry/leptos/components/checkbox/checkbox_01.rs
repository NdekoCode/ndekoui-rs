use leptos::prelude::*;
use ndekoui_leptos::use_id;

use crate::components::ui::checkbox::Checkbox;
use crate::components::ui::label::Label;

/// A checkbox with its label beside it.
#[component]
pub fn Checkbox01() -> impl IntoView {
    let id = use_id();
    view! {
        <div class="flex items-center gap-2">
            <Checkbox id=id.clone() />
            <Label attr:r#for=id.clone()>"Remember me"</Label>
        </div>
    }
}
