use ndekoui_gpui::control;
use ndekoui_gpui::control::prevent_default;
use ndekoui_gpui::prelude::*;
use ndekoui_gpui::text_field::FormEvent;

use crate::components::ui::auth_card::ErrorPresence;
use crate::components::ui::button::{Button, ButtonVariant};
use crate::components::ui::dialog::{
    Dialog, DialogContent, DialogDescription, DialogHeader, DialogTitle,
};
use crate::components::ui::field::{Field, FieldLabel};
use crate::components::ui::input::Input;
use crate::components::ui::segments::{Segment, Segments};

use super::choice_menu::{Choice, ChoiceMenu};
use super::data::ACCOUNTS;
use super::model::Ledger;
use super::transactions::category_choices;

fn kind_segments() -> Vec<Segment> {
    vec![Segment::new("out", "Spent"), Segment::new("in", "Received")]
}

fn kind_of(is_income: bool) -> &'static str {
    if is_income {
        return "in";
    }
    "out"
}

fn account_choices() -> Vec<Choice> {
    let accounts = ACCOUNTS.iter();
    let choices = accounts.map(|account| Choice::new(account.id, account.name));
    choices.collect()
}

pub struct TransactionForm {
    key: Key,
    ledger: Signal<Ledger>,
}

component!(TransactionForm);

#[allow(dead_code)]
impl TransactionForm {
    #[track_caller]
    pub fn new(ledger: Signal<Ledger>) -> Self {
        Self {
            key: Key::here(),
            ledger,
        }
    }
}

impl RenderOnce for TransactionForm {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { ledger, .. } = self;

        let ledger = ledger;
        let is_adding = ledger.read().is_adding;
        let draft = ledger.read().draft.clone();
        let submit = {
            let ledger = ledger.clone();
            move |_: FormEvent| {
                prevent_default();
                ledger.write().save_draft();
            }
        };
        Dialog::new()
            .open(is_adding)
            .on_open_change({
                let ledger = ledger.clone();
                move |is_open: bool| {
                    if !is_open {
                        ledger.write().stop_adding();
                    }
                }
            })
            .child(
                DialogContent::new()
                    .look(Look::new().max_w_96())
                    .child(
                        DialogHeader::new()
                            .child(DialogTitle::new().child("Add a transaction"))
                            .child(
                                DialogDescription::new()
                                    .child("It is dated today and counts in the budget at once."),
                            ),
                    )
                    .child(control::form(
                        submit,
                        div()
                            .look(Look::new().flex().flex_col().gap_4())
                            .child(
                                Segments::new()
                                    .label("Direction")
                                    .value(kind_of(draft.is_income))
                                    .segments(kind_segments())
                                    .on_value_change({
                                        let ledger = ledger.clone();
                                        move |id: String| ledger.write().change_kind(&id)
                                    }),
                            )
                            .child(
                                Field::new()
                                    .look(Look::new().gap_0())
                                    .invalid(draft.payee_error.is_some())
                                    .child(
                                        FieldLabel::new()
                                            .look(Look::new().mb_1p5())
                                            .child("Who with"),
                                    )
                                    .child(
                                        Input::new()
                                            .value(draft.payee.clone())
                                            .placeholder("Greenbasket Market")
                                            .on_value_change({
                                                let ledger = ledger.clone();
                                                move |text: String| {
                                                    ledger.write().change_payee(text)
                                                }
                                            }),
                                    )
                                    .child(ErrorPresence::new().error(draft.payee_error)),
                            )
                            .child(
                                Field::new()
                                    .look(Look::new().gap_0())
                                    .invalid(draft.amount_error.is_some())
                                    .child(
                                        FieldLabel::new()
                                            .look(Look::new().mb_1p5())
                                            .child("Amount in dollars"),
                                    )
                                    .child(
                                        Input::new()
                                            .value(draft.amount.clone())
                                            .placeholder("24.50")
                                            .on_value_change({
                                                let ledger = ledger.clone();
                                                move |text: String| {
                                                    ledger.write().change_amount(text)
                                                }
                                            }),
                                    )
                                    .child(ErrorPresence::new().error(draft.amount_error)),
                            )
                            .child(
                                div()
                                    .look(Look::new().grid().grid_cols(2).gap_2())
                                    .child(
                                        ChoiceMenu::new(category_choices())
                                            .look(Look::new().w_full())
                                            .label("Category")
                                            .value(draft.category.label())
                                            .on_change({
                                                let ledger = ledger.clone();
                                                move |label: String| {
                                                    ledger.write().change_draft_category(&label)
                                                }
                                            }),
                                    )
                                    .child(
                                        ChoiceMenu::new(account_choices())
                                            .look(Look::new().w_full())
                                            .label("Account")
                                            .value(draft.account)
                                            .on_change({
                                                let ledger = ledger.clone();
                                                move |id: String| {
                                                    ledger.write().change_draft_account(&id)
                                                }
                                            }),
                                    ),
                            )
                            .child(
                                div()
                                    .look(Look::new().flex().justify_end().gap_2())
                                    .child(
                                        Button::new()
                                            .r#type("button")
                                            .variant(ButtonVariant::Ghost)
                                            .on_click(move |_| ledger.write().stop_adding())
                                            .child("Cancel"),
                                    )
                                    .child(Button::new().r#type("submit").child("Add")),
                            ),
                    )),
            )
    }
}
