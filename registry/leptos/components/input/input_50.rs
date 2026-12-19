use leptos::prelude::*;
use ndekoui_leptos::payment_inputs::use_payment_inputs;
use ndekoui_leptos::use_id;

use crate::components::ui::field::{Field, FieldLabel};
use crate::components::ui::input::Input;

/// A card security code field.
#[component]
pub fn Input50() -> impl IntoView {
    let id = use_id();
    let cvc_id = format!("{id}-cvc");
    let payment = use_payment_inputs();
    view! {
        <Field class="w-full max-w-xs">
            <FieldLabel>"Security code"</FieldLabel>
            <Input
                {..payment.cvc_props()}
                id=cvc_id
                class="tabular-nums [direction:inherit]"
            />
        </Field>
    }
}
