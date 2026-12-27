use dioxus::prelude::*;
use ndekoui_dioxus::icons::{SendIcon, UndoIcon};

use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::checkbox::Checkbox;

use super::data::PROOFS;
use super::model::{Console, Dispute, Stage, documents_of};

#[component]
fn ProofRow(proof: &'static str, desk: Signal<Console>) -> Element {
    let mut desk = desk;
    let is_checked = desk.read().has_proof(proof);
    rsx! {
        label { class: "flex cursor-pointer items-center gap-2.5 text-[13px]",
            Checkbox {
                checked: is_checked,
                on_checked_change: move |_| desk.write().toggle_proof(proof),
            }
            "{proof}"
        }
    }
}

#[component]
pub fn DisputeCard(dispute: Dispute, desk: Signal<Console>) -> Element {
    let mut desk = desk;
    let count = desk.read().proof_count();
    let is_open = dispute.stage == Stage::Open;
    let is_sent = dispute.stage == Stage::Sent;
    rsx! {
        section { "aria-label": "Dispute", class: "bg-foreground/[0.03] flex flex-col gap-3 rounded-lg p-3",
            div {
                h3 { class: "text-sm font-medium", "{dispute.reason}" }
                if is_open {
                    p { class: "text-warning-foreground text-xs", "{dispute.due}" }
                } else if is_sent {
                    p { class: "text-muted-foreground text-xs", "{documents_of(dispute.sent)} sent, the bank decides within 2 weeks" }
                } else {
                    p { class: "text-muted-foreground text-xs", "You accepted it, the customer has the money back" }
                }
            }
            if is_open {
                fieldset { class: "flex flex-col gap-2.5",
                    legend { class: "text-muted-foreground mb-2 text-xs", "What you can show" }
                    for proof in PROOFS {
                        ProofRow { key: "{proof}", proof, desk }
                    }
                }
                div { class: "flex flex-wrap gap-2",
                    Button {
                        variant: ButtonVariant::Outline,
                        size: ButtonSize::Sm,
                        disabled: count == 0,
                        onclick: move |_| desk.write().send_proofs(),
                        SendIcon {}
                        "Send the answer"
                    }
                    Button {
                        variant: ButtonVariant::Ghost,
                        size: ButtonSize::Sm,
                        class: "text-destructive-ink",
                        onclick: move |_| desk.write().is_accepting = true,
                        UndoIcon {}
                        "Accept and refund"
                    }
                }
            }
        }
    }
}
