use dioxus::prelude::*;
use ndekoui_dioxus::payment_inputs::use_payment_inputs;
use ndekoui_dioxus::use_id;

use crate::components::ui::field::{Field, FieldLabel};
use crate::components::ui::input::Input;

/// A card security code field.
#[component]
pub fn Input50() -> Element {
    let id = use_id();
    let cvc_id = format!("{id}-cvc");
    let payment = use_payment_inputs();
    let attributes = payment.cvc_attributes(&cvc_id);
    rsx! {
        Field { class: "w-full max-w-xs",
            FieldLabel { "Security code" }
            Input {
                id: "{cvc_id}",
                class: "tabular-nums [direction:inherit]",
                value: payment.cvc(),
                oninput: move |event| payment.change_cvc(event),
                onkeydown: move |event| payment.leave_cvc(event),
                attributes,
            }
        }
    }
}
