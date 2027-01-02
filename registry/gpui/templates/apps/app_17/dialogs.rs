use ndekoui_gpui::control;
use ndekoui_gpui::control::prevent_default;
use ndekoui_gpui::icons::UndoIcon;
use ndekoui_gpui::prelude::*;
use ndekoui_gpui::text_field::FormEvent;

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

pub struct RefundDialog {
    key: Key,
    desk: Signal<Console>,
}

component!(RefundDialog);

#[allow(dead_code)]
impl RefundDialog {
    #[track_caller]
    pub fn new(desk: Signal<Console>) -> Self {
        Self {
            key: Key::here(),
            desk,
        }
    }
}

impl RenderOnce for RefundDialog {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { desk, .. } = self;

        let desk = desk;
        let payment = desk.read().current();
        let who = payment.as_ref().map_or("", |payment| payment.who);
        let left = payment.as_ref().map_or(0, |payment| payment.left());
        let is_open = desk.read().is_refunding;
        let amount = desk.read().amount.clone();
        let error = desk.read().error.clone();
        let reason = desk.read().reason.clone();
        let send = {
            let desk = desk.clone();
            move |_: FormEvent| {
                prevent_default();
                desk.write().refund();
            }
        };
        Dialog::new()
            .open(is_open)
            .on_open_change({
                let desk = desk.clone();
                move |next: bool| desk.write().is_refunding = next
            })
            .child(
                DialogContent::new()
                    .look(Look::new().max_w_96())
                    .child(control::form(
                        send,
                        div()
                            .look(Look::new().flex().flex_col().gap_5())
                            .child(
                                DialogHeader::new()
                                    .child(DialogTitle::new().child(format!("Refund {who}")))
                                    .child(DialogDescription::new().child(format!(
                                        "Up to {} can go back, on the card they paid with.",
                                        money_of(left)
                                    ))),
                            )
                            .child(
                                Field::new()
                                    .look(Look::new().gap_0())
                                    .invalid(error.is_some())
                                    .child(
                                        FieldLabel::new()
                                            .look(Look::new().mb_1p5())
                                            .child("Amount in dollars"),
                                    )
                                    .child(
                                        Input::new()
                                            .look(Look::new().tabular())
                                            .value(amount)
                                            .on_value_change({
                                                let desk = desk.clone();
                                                move |text: String| desk.write().change_amount(text)
                                            }),
                                    )
                                    .child(ErrorPresence::new().error(error)),
                            )
                            .child(
                                div()
                                    .look(Look::new().flex().flex_col().items_start().gap_1p5())
                                    .child(
                                        div()
                                            .look(
                                                Look::new()
                                                    .text_size(px(13.0))
                                                    .font_weight(FontWeight::MEDIUM),
                                            )
                                            .child("Reason"),
                                    )
                                    .child(
                                        Segments::new()
                                            .label("Reason")
                                            .value(reason)
                                            .segments(reason_segments())
                                            .on_value_change({
                                                let desk = desk.clone();
                                                move |reason: String| desk.write().reason = reason
                                            }),
                                    ),
                            )
                            .child(
                                DialogFooter::new()
                                    .child(
                                        Button::new()
                                            .variant(ButtonVariant::Outline)
                                            .on_click(move |_| desk.write().is_refunding = false)
                                            .child("Keep the payment"),
                                    )
                                    .child(
                                        Button::new()
                                            .r#type("submit")
                                            .variant(ButtonVariant::Destructive)
                                            .child(UndoIcon::new())
                                            .child("Refund"),
                                    ),
                            ),
                    )),
            )
    }
}

pub struct AcceptDialog {
    key: Key,
    desk: Signal<Console>,
}

component!(AcceptDialog);

#[allow(dead_code)]
impl AcceptDialog {
    #[track_caller]
    pub fn new(desk: Signal<Console>) -> Self {
        Self {
            key: Key::here(),
            desk,
        }
    }
}

impl RenderOnce for AcceptDialog {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { desk, .. } = self;

        let desk = desk;
        let is_open = desk.read().is_accepting;
        AlertDialog::new()
            .open(is_open)
            .on_open_change({
                let desk = desk.clone();
                move |next: bool| desk.write().is_accepting = next
            })
            .child(
                AlertDialogContent::new()
                    .child(
                        AlertDialogHeader::new()
                            .child(AlertDialogTitle::new().child("Accept this dispute"))
                            .child(
                                AlertDialogDescription::new()
                                    .child(
                                        "The customer gets the whole amount back, and you can no longer send documents.",
                                    ),
                            ),
                    )
                    .child(
                        AlertDialogFooter::new()
                            .child(AlertDialogCancel::new().child("Keep it open"))
                            .child(
                                AlertDialogAction::new()
                                    .variant(ButtonVariant::Destructive)
                                    .on_click(move |_| desk.write().accept_dispute())
                                    .child(UndoIcon::new())
                                    .child("Accept and refund"),
                            ),
                    ),
            )
    }
}

pub struct PayoutDialog {
    key: Key,
    desk: Signal<Console>,
}

component!(PayoutDialog);

#[allow(dead_code)]
impl PayoutDialog {
    #[track_caller]
    pub fn new(desk: Signal<Console>) -> Self {
        Self {
            key: Key::here(),
            desk,
        }
    }
}

impl RenderOnce for PayoutDialog {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { desk, .. } = self;

        let desk = desk;
        let is_open = desk.read().is_paying_out;
        let available = desk.read().available;
        AlertDialog::new()
            .open(is_open)
            .on_open_change({
                let desk = desk.clone();
                move |next: bool| desk.write().is_paying_out = next
            })
            .child(
                AlertDialogContent::new()
                    .child(
                        AlertDialogHeader::new()
                            .child(
                                AlertDialogTitle::new()
                                    .child("Pay out to account ending 0618"),
                            )
                            .child(
                                AlertDialogDescription::new()
                                    .child(
                                        "The whole balance leaves now and arrives Thursday. Refunds wait until new payments come in.",
                                    ),
                            ),
                    )
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .text_2xl()
                                    .line_height(rems(2.0))
                                    .font_weight(FontWeight::SEMIBOLD)
                                    .tabular(),
                            )
                            .child(money_of(available)),
                    )
                    .child(
                        AlertDialogFooter::new()
                            .child(AlertDialogCancel::new().child("Not now"))
                            .child(
                                AlertDialogAction::new()
                                    .on_click(move |_| desk.write().pay_out())
                                    .child("Pay out"),
                            ),
                    ),
            )
    }
}
