use dioxus::prelude::*;
use ndekoui_dioxus::icons::UndoIcon;

use crate::components::ui::alert_dialog::{
    AlertDialog, AlertDialogAction, AlertDialogCancel, AlertDialogContent, AlertDialogDescription,
    AlertDialogFooter, AlertDialogHeader, AlertDialogTitle,
};
use crate::components::ui::auth_card::ErrorPresence;
use crate::components::ui::button::{Button, ButtonVariant};
use crate::components::ui::dialog::{
    Dialog, DialogContent, DialogDescription, DialogFooter, DialogHeader, DialogTitle,
};
use crate::components::ui::field::{Field, FieldLabel};
use crate::components::ui::input::Input;
use crate::components::ui::segments::{Segment, Segments};

use super::data::REASONS;
use super::model::Console;
use super::money::money_of;

fn reason_segments() -> Vec<Segment> {
    let reasons = REASONS.into_iter();
    reasons.map(|reason| Segment::new(reason, reason)).collect()
}

#[component]
pub fn RefundDialog(desk: Signal<Console>) -> Element {
    let mut desk = desk;
    let payment = desk.read().current();
    let who = payment.as_ref().map_or("", |payment| payment.who);
    let left = payment.as_ref().map_or(0, |payment| payment.left());
    let is_open = desk.read().is_refunding;
    let amount = desk.read().amount.clone();
    let error = desk.read().error.clone();
    let reason = desk.read().reason.clone();
    let send = move |event: FormEvent| {
        event.prevent_default();
        desk.write().refund();
    };
    rsx! {
        Dialog {
            open: is_open,
            on_open_change: move |next: bool| desk.write().is_refunding = next,
            DialogContent { class: "max-w-sm",
                form { novalidate: true, onsubmit: send, class: "flex flex-col gap-5",
                    DialogHeader {
                        DialogTitle { "Refund {who}" }
                        DialogDescription { "Up to {money_of(left)} can go back, on the card they paid with." }
                    }
                    Field { invalid: error.is_some(), class: "gap-0",
                        FieldLabel { class: "mb-1.5", "Amount in dollars" }
                        Input {
                            inputmode: "decimal",
                            autocomplete: "off",
                            value: amount,
                            on_value_change: move |text: String| desk.write().change_amount(text),
                            class: "tabular-nums",
                        }
                        ErrorPresence { error }
                    }
                    div { class: "flex flex-col items-start gap-1.5",
                        span { class: "text-[13px] font-medium", "Reason" }
                        Segments {
                            label: "Reason",
                            value: reason,
                            segments: reason_segments(),
                            on_value_change: move |reason: String| desk.write().reason = reason,
                        }
                    }
                    DialogFooter {
                        Button {
                            variant: ButtonVariant::Outline,
                            onclick: move |_| desk.write().is_refunding = false,
                            "Keep the payment"
                        }
                        Button { r#type: "submit", variant: ButtonVariant::Destructive,
                            UndoIcon {}
                            "Refund"
                        }
                    }
                }
            }
        }
    }
}

#[component]
pub fn AcceptDialog(desk: Signal<Console>) -> Element {
    let mut desk = desk;
    let is_open = desk.read().is_accepting;
    rsx! {
        AlertDialog {
            open: is_open,
            on_open_change: move |next: bool| desk.write().is_accepting = next,
            AlertDialogContent {
                AlertDialogHeader {
                    AlertDialogTitle { "Accept this dispute" }
                    AlertDialogDescription { "The customer gets the whole amount back, and you can no longer send documents." }
                }
                AlertDialogFooter {
                    AlertDialogCancel { "Keep it open" }
                    AlertDialogAction {
                        variant: ButtonVariant::Destructive,
                        onclick: move |_| desk.write().accept_dispute(),
                        UndoIcon {}
                        "Accept and refund"
                    }
                }
            }
        }
    }
}

#[component]
pub fn PayoutDialog(desk: Signal<Console>) -> Element {
    let mut desk = desk;
    let is_open = desk.read().is_paying_out;
    let available = desk.read().available;
    rsx! {
        AlertDialog {
            open: is_open,
            on_open_change: move |next: bool| desk.write().is_paying_out = next,
            AlertDialogContent {
                AlertDialogHeader {
                    AlertDialogTitle { "Pay out to account ending 0618" }
                    AlertDialogDescription { "The whole balance leaves now and arrives Thursday. Refunds wait until new payments come in." }
                }
                p { class: "text-2xl font-semibold tabular-nums", "{money_of(available)}" }
                AlertDialogFooter {
                    AlertDialogCancel { "Not now" }
                    AlertDialogAction { onclick: move |_| desk.write().pay_out(), "Pay out" }
                }
            }
        }
    }
}
