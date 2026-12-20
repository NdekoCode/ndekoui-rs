use dioxus::prelude::*;
use ndekoui_dioxus::cn;
use ndekoui_dioxus::icons::WalletIcon;
use ndekoui_dioxus::payment_inputs::use_payment_inputs;
use ndekoui_dioxus::use_id;

use self::parts::card_mark::CardMark;
use crate::components::button::{Button, ButtonSize, ButtonVariant, button_variants};
use crate::components::checkbox::Checkbox;
use crate::components::dialog::{
    Dialog, DialogContent, DialogDescription, DialogHeader, DialogTitle, DialogTrigger,
};
use crate::components::input::Input;
use crate::components::label::Label;

const ICON_TILE: &str =
    "keycap-3d text-muted-foreground flex size-10 shrink-0 items-center justify-center rounded-lg";

/// Card number, expiry and CVC that format as you type.
#[component]
pub fn Dialog16() -> Element {
    let id = use_id();
    let name_id = format!("{id}-name");
    let number_id = format!("{id}-number");
    let expiry_id = format!("{id}-expiry");
    let cvc_id = format!("{id}-cvc");
    let default_id = format!("{id}-default");
    let payment = use_payment_inputs();
    let card_number_attributes = payment.card_number_attributes(&number_id);
    let expiry_date_attributes = payment.expiry_date_attributes(&expiry_id);
    let cvc_attributes = payment.cvc_attributes(&cvc_id);
    let class = cn(&[&button_variants(
        ButtonVariant::Outline,
        ButtonSize::Default,
    )]);
    rsx! {
        Dialog {
            DialogTrigger { class, "Update card" }
            DialogContent { class: "max-w-md",
                div { class: "flex flex-col gap-4",
                    span { "aria-hidden": "true", class: ICON_TILE,
                        WalletIcon { class: "size-5" }
                    }
                    DialogHeader {
                        DialogTitle { "Update your card" }
                        DialogDescription { "The new card replaces the Visa ending in 4242 for the next invoices." }
                    }
                }
                form { class: "flex flex-col gap-5",
                    div { class: "flex flex-col gap-4",
                        div { class: "grid gap-2",
                            Label { r#for: "{name_id}", "Name on card" }
                            Input {
                                id: "{name_id}",
                                autocomplete: "cc-name",
                                placeholder: "Amara Okafor",
                                required: true,
                            }
                        }
                        div { class: "grid gap-2",
                            Label { r#for: "{number_id}", "Card number" }
                            div { class: "relative",
                                Input {
                                    id: "{number_id}",
                                    class: "peer pe-9 [direction:inherit]",
                                    value: payment.card_number(),
                                    oninput: move |event| payment.change_card_number(event),
                                    onmounted: move |_| payment.mount_card_number(),
                                    attributes: card_number_attributes,
                                }
                                CardMark { card_type: payment.card_type() }
                            }
                        }
                        div { class: "flex gap-4",
                            div { class: "grid flex-1 gap-2",
                                Label { r#for: "{expiry_id}", "Expiry date" }
                                Input {
                                    id: "{expiry_id}",
                                    class: "[direction:inherit]",
                                    value: payment.expiry_date(),
                                    oninput: move |event| payment.change_expiry_date(event),
                                    onkeydown: move |event| payment.leave_expiry_date(event),
                                    onmounted: move |_| payment.mount_expiry_date(),
                                    attributes: expiry_date_attributes,
                                }
                            }
                            div { class: "grid flex-1 gap-2",
                                Label { r#for: "{cvc_id}", "CVC" }
                                Input {
                                    id: "{cvc_id}",
                                    class: "[direction:inherit]",
                                    value: payment.cvc(),
                                    oninput: move |event| payment.change_cvc(event),
                                    onkeydown: move |event| payment.leave_cvc(event),
                                    onmounted: move |_| payment.mount_cvc(),
                                    attributes: cvc_attributes,
                                }
                            }
                        }
                    }
                    div { class: "flex items-center gap-2",
                        Checkbox { id: "{default_id}" }
                        Label {
                            r#for: "{default_id}",
                            class: "text-muted-foreground font-normal",
                            "Use it as the default payment method"
                        }
                    }
                    Button {
                        r#type: "button",
                        size: ButtonSize::Lg,
                        class: "w-full",
                        "Update card"
                    }
                }
            }
        }
    }
}

/// The parts this component shares with others of its category.
pub mod parts;
