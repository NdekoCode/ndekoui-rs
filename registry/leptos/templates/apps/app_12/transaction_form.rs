use leptos::ev;
use leptos::prelude::*;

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
use super::model::{Draft, Ledger};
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
pub fn TransactionForm(ledger: RwSignal<Ledger>) -> impl IntoView {
    let is_adding = Signal::derive(move || ledger.with(|ledger| ledger.is_adding));
    let draft = Memo::new(move |_| ledger.with(|ledger| ledger.draft.clone()));
    let kind = Signal::derive(move || {
        let is_income = draft.with(|draft| draft.is_income);
        kind_of(is_income).to_string()
    });
    let payee = Signal::derive(move || draft.with(|draft| draft.payee.clone()));
    let payee_error = Signal::derive(move || draft.with(|draft| draft.payee_error.clone()));
    let has_payee_error = Signal::derive(move || payee_error.get().is_some());
    let amount = Signal::derive(move || draft.with(|draft| draft.amount.clone()));
    let amount_error = Signal::derive(move || draft.with(|draft| draft.amount_error.clone()));
    let has_amount_error = Signal::derive(move || amount_error.get().is_some());
    let category = Signal::derive(move || draft.with(category_label_of));
    let account = Signal::derive(move || draft.with(|draft| draft.account.to_string()));
    let segments = Signal::derive(kind_segments);
    let categories = Signal::derive(category_choices);
    let accounts = Signal::derive(account_choices);
    let change_kind = Callback::new(move |id: String| {
        ledger.update(|ledger| ledger.change_kind(&id));
    });
    let change_category = Callback::new(move |label: String| {
        ledger.update(|ledger| ledger.change_draft_category(&label));
    });
    let change_account = Callback::new(move |id: String| {
        ledger.update(|ledger| ledger.change_draft_account(&id));
    });
    let change_open = Callback::new(move |is_open: bool| {
        if !is_open {
            ledger.update(Ledger::stop_adding);
        }
    });
    let submit = move |event: ev::SubmitEvent| {
        event.prevent_default();
        ledger.update(Ledger::save_draft);
    };
    view! {
        <Dialog open=is_adding on_open_change=change_open>
            <DialogContent class="max-w-sm">
                <DialogHeader>
                    <DialogTitle>"Add a transaction"</DialogTitle>
                    <DialogDescription>
                        "It is dated today and counts in the budget at once."
                    </DialogDescription>
                </DialogHeader>
                <form novalidate=true on:submit=submit class="flex flex-col gap-4">
                    <Segments
                        label="Direction"
                        value=kind
                        segments=segments
                        on_value_change=change_kind
                    />
                    <Field invalid=has_payee_error class="gap-0">
                        <FieldLabel class="mb-1.5">"Who with"</FieldLabel>
                        <Input
                            value=payee
                            attr:placeholder="Greenbasket Market"
                            attr:autocomplete="off"
                            on_value_change=move |text: String| {
                                ledger.update(|ledger| ledger.change_payee(text));
                            }
                        />
                        <ErrorPresence error=payee_error />
                    </Field>
                    <Field invalid=has_amount_error class="gap-0">
                        <FieldLabel class="mb-1.5">"Amount in dollars"</FieldLabel>
                        <Input
                            value=amount
                            attr:placeholder="24.50"
                            attr:inputmode="decimal"
                            attr:autocomplete="off"
                            on_value_change=move |text: String| {
                                ledger.update(|ledger| ledger.change_amount(text));
                            }
                        />
                        <ErrorPresence error=amount_error />
                    </Field>
                    <div class="grid grid-cols-2 gap-2">
                        <ChoiceMenu
                            label="Category"
                            value=category
                            choices=categories
                            on_change=change_category
                            class="w-full"
                        />
                        <ChoiceMenu
                            label="Account"
                            value=account
                            choices=accounts
                            on_change=change_account
                            class="w-full"
                        />
                    </div>
                    <div class="flex justify-end gap-2">
                        <Button
                            r#type="button"
                            variant=ButtonVariant::Ghost
                            on_click=move |_| ledger.update(Ledger::stop_adding)
                        >
                            "Cancel"
                        </Button>
                        <Button r#type="submit">"Add"</Button>
                    </div>
                </form>
            </DialogContent>
        </Dialog>
    }
}

fn category_label_of(draft: &Draft) -> String {
    draft.category.label().to_string()
}
