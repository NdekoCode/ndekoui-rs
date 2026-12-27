use dioxus::prelude::*;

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

#[component]
pub fn TransactionForm(ledger: Signal<Ledger>) -> Element {
    let mut ledger = ledger;
    let is_adding = ledger.read().is_adding;
    let draft = ledger.read().draft.clone();
    let submit = move |event: FormEvent| {
        event.prevent_default();
        ledger.write().save_draft();
    };
    rsx! {
        Dialog {
            open: is_adding,
            on_open_change: move |is_open: bool| {
                if !is_open {
                    ledger.write().stop_adding();
                }
            },
            DialogContent { class: "max-w-sm",
                DialogHeader {
                    DialogTitle { "Add a transaction" }
                    DialogDescription { "It is dated today and counts in the budget at once." }
                }
                form { novalidate: true, onsubmit: submit, class: "flex flex-col gap-4",
                    Segments {
                        label: "Direction",
                        value: kind_of(draft.is_income),
                        segments: kind_segments(),
                        on_value_change: move |id: String| ledger.write().change_kind(&id),
                    }
                    Field { invalid: draft.payee_error.is_some(), class: "gap-0",
                        FieldLabel { class: "mb-1.5", "Who with" }
                        Input {
                            value: draft.payee,
                            placeholder: "Greenbasket Market",
                            autocomplete: "off",
                            on_value_change: move |text: String| ledger.write().change_payee(text),
                        }
                        ErrorPresence { error: draft.payee_error }
                    }
                    Field { invalid: draft.amount_error.is_some(), class: "gap-0",
                        FieldLabel { class: "mb-1.5", "Amount in dollars" }
                        Input {
                            value: draft.amount,
                            placeholder: "24.50",
                            inputmode: "decimal",
                            autocomplete: "off",
                            on_value_change: move |text: String| ledger.write().change_amount(text),
                        }
                        ErrorPresence { error: draft.amount_error }
                    }
                    div { class: "grid grid-cols-2 gap-2",
                        ChoiceMenu {
                            label: "Category",
                            value: draft.category.label(),
                            choices: category_choices(),
                            on_change: move |label: String| ledger.write().change_draft_category(&label),
                            class: "w-full",
                        }
                        ChoiceMenu {
                            label: "Account",
                            value: draft.account,
                            choices: account_choices(),
                            on_change: move |id: String| ledger.write().change_draft_account(&id),
                            class: "w-full",
                        }
                    }
                    div { class: "flex justify-end gap-2",
                        Button {
                            r#type: "button",
                            variant: ButtonVariant::Ghost,
                            onclick: move |_| ledger.write().stop_adding(),
                            "Cancel"
                        }
                        Button { r#type: "submit", "Add" }
                    }
                }
            }
        }
    }
}
