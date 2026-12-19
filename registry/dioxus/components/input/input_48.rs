use dioxus::prelude::*;
use ndekoui_dioxus::icons::CreditCardIcon;
use ndekoui_dioxus::payment_inputs::use_payment_inputs;
use ndekoui_dioxus::use_id;

use crate::components::ui::field::{Field, FieldLabel};
use crate::components::ui::input::Input;

const CARD_ICON: &str = "text-muted-foreground pointer-events-none absolute inset-y-0 start-0 flex w-8 items-center justify-center peer-disabled:opacity-50";

/// A card number that formats itself as you type.
#[component]
pub fn Input48() -> Element {
    let id = use_id();
    let number_id = format!("{id}-number");
    let payment = use_payment_inputs();
    let attributes = payment.card_number_attributes(&number_id);
    rsx! {
        Field { class: "w-full max-w-xs",
            FieldLabel { "Card number" }
            div { class: "relative",
                Input {
                    id: "{number_id}",
                    class: "peer ps-8 tabular-nums [direction:inherit]",
                    value: payment.card_number(),
                    oninput: move |event| payment.change_card_number(event),
                    attributes,
                }
                span { class: CARD_ICON,
                    CreditCardIcon { class: "size-4" }
                }
            }
        }
    }
}
