use leptos::prelude::*;
use ndekoui_leptos::payment_inputs::use_payment_inputs;
use ndekoui_leptos::use_id;

use crate::components::ui::field::{Field, FieldLabel};
use crate::components::ui::input::Input;

/// A card expiry date that writes itself as `MM / YY`.
#[component]
pub fn Input49() -> impl IntoView {
    let id = use_id();
    let expiry_id = format!("{id}-expiry");
    let payment = use_payment_inputs();
    view! {
        <Field class="w-full max-w-xs">
            <FieldLabel>"Expiry date"</FieldLabel>
            <Input
                {..payment.expiry_date_props()}
                id=expiry_id
                class="tabular-nums [direction:inherit]"
            />
        </Field>
    }
}
