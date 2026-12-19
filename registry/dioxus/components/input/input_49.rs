use dioxus::prelude::*;
use ndekoui_dioxus::payment_inputs::use_payment_inputs;
use ndekoui_dioxus::use_id;

use crate::components::ui::field::{Field, FieldLabel};
use crate::components::ui::input::Input;

/// A card expiry date that writes itself as `MM / YY`.
#[component]
pub fn Input49() -> Element {
    let id = use_id();
    let expiry_id = format!("{id}-expiry");
    let payment = use_payment_inputs();
    let attributes = payment.expiry_date_attributes(&expiry_id);
    rsx! {
        Field { class: "w-full max-w-xs",
            FieldLabel { "Expiry date" }
            Input {
                id: "{expiry_id}",
                class: "tabular-nums [direction:inherit]",
                value: payment.expiry_date(),
                oninput: move |event| payment.change_expiry_date(event),
                onkeydown: move |event| payment.leave_expiry_date(event),
                attributes,
            }
        }
    }
}
