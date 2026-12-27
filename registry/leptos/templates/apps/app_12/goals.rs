use leptos::ev;
use leptos::prelude::*;
use ndekoui_leptos::cn;

use crate::components::ui::auth_card::ErrorPresence;
use crate::components::ui::badge::{Badge, BadgeVariant};
use crate::components::ui::button::{Button, ButtonVariant};
use crate::components::ui::field::{Field, FieldLabel};
use crate::components::ui::input::Input;

use super::format::money_of;
use super::model::{GoalRow, Ledger};
use super::parts::{CARD, Meter, PageTitle};

#[component]
fn GoalForm(ledger: RwSignal<Ledger>) -> impl IntoView {
    let amount = Signal::derive(move || ledger.with(|ledger| ledger.goal_amount.clone()));
    let error = Signal::derive(move || ledger.with(|ledger| ledger.goal_error.clone()));
    let is_invalid = Signal::derive(move || error.get().is_some());
    let submit = move |event: ev::SubmitEvent| {
        event.prevent_default();
        ledger.update(Ledger::add_to_goal);
    };
    view! {
        <form novalidate=true on:submit=submit class="flex flex-col gap-3">
            <Field invalid=is_invalid class="gap-0">
                <FieldLabel class="mb-1.5">"Amount from Everyday"</FieldLabel>
                <Input
                    value=amount
                    attr:placeholder="50"
                    attr:inputmode="decimal"
                    attr:autocomplete="off"
                    on_value_change=move |text: String| {
                        ledger.update(|ledger| ledger.change_goal_amount(text));
                    }
                />
                <ErrorPresence error=error />
            </Field>
            <div class="flex gap-2">
                <Button r#type="submit">"Set aside"</Button>
                <Button
                    r#type="button"
                    variant=ButtonVariant::Ghost
                    on_click=move |_| ledger.update(Ledger::close_goal)
                >
                    "Cancel"
                </Button>
            </div>
        </form>
    }
}

#[component]
fn GoalCard(row: GoalRow, ledger: RwSignal<Ledger>) -> impl IntoView {
    let id = row.id;
    let is_reached = row.is_reached;
    let is_open = Memo::new(move |_| ledger.with(|ledger| ledger.open_goal == Some(id)));
    let badge = is_reached.then(|| {
        view! { <Badge variant=BadgeVariant::Success>"Reached"</Badge> }
    });
    let action = move || {
        if is_open.get() {
            return view! { <GoalForm ledger=ledger /> }.into_any();
        }
        view! {
            <Button
                variant=ButtonVariant::Outline
                class="self-start"
                attr:data-goal=id
                disabled=is_reached
                on_click=move |_| ledger.update(|ledger| ledger.open_goal(id))
            >
                "Set money aside"
            </Button>
        }
        .into_any()
    };
    view! {
        <li class=cn(&[CARD, "flex flex-col gap-4 p-4"])>
            <div class="flex items-start justify-between gap-3">
                <div class="flex min-w-0 flex-col gap-0.5">
                    <h2 class="text-sm font-medium text-balance">{row.name}</h2>
                    <p class="text-muted-foreground text-xs">"For " {row.due}</p>
                </div>
                {badge}
            </div>
            <div class="flex flex-col gap-2">
                <Meter share=row.share />
                <div class="text-muted-foreground flex justify-between gap-2 text-xs tabular-nums">
                    <span>{row.saved}</span>
                    <span>{row.left}</span>
                </div>
            </div>
            {action}
        </li>
    }
}

#[component]
pub fn GoalsPage(ledger: RwSignal<Ledger>) -> impl IntoView {
    let rows = Memo::new(move |_| ledger.with(Ledger::goal_rows));
    let line = Signal::derive(move || {
        let free = money_of(ledger.with(Ledger::free_money));
        format!("Everyday holds {free} today")
    });
    let cards = move || {
        let shown = rows.get();
        shown
            .into_iter()
            .map(|row| view! { <GoalCard row=row ledger=ledger /> })
            .collect_view()
    };
    view! {
        <PageTitle title="Goals" line=line />
        <ul class="grid items-start gap-4 @2xl:grid-cols-2 @5xl:grid-cols-3">{cards}</ul>
    }
}
