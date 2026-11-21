use leptos::prelude::*;
use ndekoui_leptos::use_id;

use crate::components::ui::checkbox::Checkbox;
use crate::components::ui::label::Label;

const STRUCK_LABEL: &str = concat!(
    "line-through decoration-transparent peer-data-checked:decoration-current ",
    "transition-[text-decoration-color] duration-150 ease-(--ease-out-strong)",
);

/// A task whose label is struck through once it is done.
#[component]
pub fn Checkbox05() -> impl IntoView {
    let id = use_id();
    view! {
        <div class="flex items-center gap-2">
            <Checkbox id=id.clone() default_checked=true />
            <Label attr:r#for=id.clone() class=STRUCK_LABEL>"Draft the release notes"</Label>
        </div>
    }
}
