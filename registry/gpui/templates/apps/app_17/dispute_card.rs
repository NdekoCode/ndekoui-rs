use gpui::Role;
use ndekoui_gpui::html;
use ndekoui_gpui::icons::{SendIcon, UndoIcon};
use ndekoui_gpui::prelude::*;

use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::checkbox::Checkbox;

use super::data::PROOFS;
use super::model::{Console, Dispute, Stage, documents_of};

struct ProofRow {
    key: Key,
    proof: &'static str,
    desk: Signal<Console>,
}

component!(ProofRow);

impl ProofRow {
    #[track_caller]
    pub fn new(desk: Signal<Console>) -> Self {
        Self {
            key: Key::here(),
            proof: "",
            desk,
        }
    }

    pub fn proof(mut self, proof: &'static str) -> Self {
        self.proof = proof;
        self
    }
}

impl RenderOnce for ProofRow {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { proof, desk, .. } = self;

        let desk = desk;
        let is_checked = desk.read().has_proof(proof);
        html::label()
            .look(
                Look::new()
                    .flex()
                    .cursor_pointer()
                    .items_center()
                    .gap_2p5()
                    .text_size(px(13.0)),
            )
            .child(Checkbox::new().checked(is_checked).on_checked_change({
                let proof = proof;
                move |_| desk.write().toggle_proof(proof)
            }))
            .child(proof)
    }
}

pub struct DisputeCard {
    key: Key,
    dispute: Dispute,
    desk: Signal<Console>,
}

component!(DisputeCard);

#[allow(dead_code)]
impl DisputeCard {
    #[track_caller]
    pub fn new(dispute: Dispute, desk: Signal<Console>) -> Self {
        Self {
            key: Key::here(),
            dispute,
            desk,
        }
    }
}

impl RenderOnce for DisputeCard {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { dispute, desk, .. } = self;

        let desk = desk;
        let count = desk.read().proof_count();
        let is_open = dispute.stage == Stage::Open;
        let is_sent = dispute.stage == Stage::Sent;
        div()
            .look(
                Look::new()
                    .bg(theme().foreground.opacity(0.03))
                    .flex()
                    .flex_col()
                    .gap_3()
                    .rounded(theme().radius_lg)
                    .p_3(),
            )
            .role(Role::Region)
            .aria_label("Dispute")
            .child(
                div()
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .text_sm()
                                    .line_height(rems(1.25))
                                    .font_weight(FontWeight::MEDIUM),
                            )
                            .child(dispute.reason),
                    )
                    .map(|parent| {
                        if is_open {
                            return parent.child(
                                div()
                                    .look(
                                        Look::new()
                                            .text_color(theme().warning_foreground)
                                            .text_xs()
                                            .line_height(rems(1.0)),
                                    )
                                    .child(dispute.due),
                            );
                        }
                        if is_sent {
                            return parent.child(
                                div()
                                    .look(
                                        Look::new()
                                            .text_color(theme().muted_foreground)
                                            .text_xs()
                                            .line_height(rems(1.0)),
                                    )
                                    .child(format!(
                                        "{} sent, the bank decides within 2 weeks",
                                        documents_of(dispute.sent)
                                    )),
                            );
                        }
                        parent.child(
                            div()
                                .look(
                                    Look::new()
                                        .text_color(theme().muted_foreground)
                                        .text_xs()
                                        .line_height(rems(1.0)),
                                )
                                .child("You accepted it, the customer has the money back"),
                        )
                    }),
            )
            .when(is_open, |parent| {
                parent
                    .child(
                        div()
                            .look(Look::new().flex().flex_col().gap_2p5())
                            .role(Role::Group)
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .text_color(theme().muted_foreground)
                                            .mb_2()
                                            .text_xs()
                                            .line_height(rems(1.0)),
                                    )
                                    .child("What you can show"),
                            )
                            .children(
                                PROOFS
                                    .into_iter()
                                    .map(|proof| ProofRow::new(desk).key(proof).proof(proof)),
                            ),
                    )
                    .child(
                        div()
                            .look(Look::new().flex().flex_wrap().gap_2())
                            .child(
                                Button::new()
                                    .variant(ButtonVariant::Outline)
                                    .size(ButtonSize::Sm)
                                    .disabled(count == 0)
                                    .on_click({
                                        let desk = desk.clone();
                                        move |_| desk.write().send_proofs()
                                    })
                                    .child(SendIcon::new())
                                    .child("Send the answer"),
                            )
                            .child(
                                Button::new()
                                    .look(Look::new().text_color(theme().destructive_ink))
                                    .variant(ButtonVariant::Ghost)
                                    .size(ButtonSize::Sm)
                                    .on_click(move |_| desk.write().is_accepting = true)
                                    .child(UndoIcon::new())
                                    .child("Accept and refund"),
                            ),
                    )
            })
    }
}
