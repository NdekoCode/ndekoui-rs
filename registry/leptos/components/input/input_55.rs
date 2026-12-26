use leptos::prelude::*;
use ndekoui_leptos::input_mask::use_mask_input;

use crate::components::ui::field::{Field, FieldLabel};
use crate::components::ui::input::Input;

const PLATE_MASK: &str = "AA99 AAA";

const PLATE_PLACEHOLDER: &str = "";

#[component]
pub fn Input55() -> impl IntoView {
    let plate_ref = use_mask_input(PLATE_MASK, PLATE_PLACEHOLDER);
    view! {
        <Field class="w-full max-w-xs">
            <FieldLabel>"License plate"</FieldLabel>
            <Input node_ref=plate_ref attr:placeholder="AB12 CDE" />
        </Field>
    }
}
