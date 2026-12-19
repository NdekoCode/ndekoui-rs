use leptos::prelude::*;
use ndekoui_leptos::icons::CreditCardIcon;
use ndekoui_leptos::payment_inputs::use_payment_inputs;
use ndekoui_leptos::use_id;

use crate::components::ui::field::{Field, FieldLabel};
use crate::components::ui::input::Input;

const CARD_ICON: &str = "text-muted-foreground pointer-events-none absolute inset-y-0 start-0 flex w-8 items-center justify-center peer-disabled:opacity-50";

/// A card number that formats itself as you type.
#[component]
pub fn Input48() -> impl IntoView {
    let id = use_id();
    let number_id = format!("{id}-number");
    let payment = use_payment_inputs();
    view! {
        <Field class="w-full max-w-xs">
            <FieldLabel>"Card number"</FieldLabel>
            <div class="relative">
                <Input
                    {..payment.card_number_props()}
                    id=number_id
                    class="peer ps-8 tabular-nums [direction:inherit]"
                />
                <span class=CARD_ICON>
                    <CreditCardIcon class="size-4" />
                </span>
            </div>
        </Field>
    }
}
