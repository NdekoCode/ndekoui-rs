use dioxus::prelude::*;
use ndekoui_dioxus::cn;

use crate::components::ui::auth_card::ErrorPresence;
use crate::components::ui::badge::{Badge, BadgeVariant};
use crate::components::ui::button::{Button, ButtonVariant};
use crate::components::ui::field::{Field, FieldLabel};
use crate::components::ui::input::Input;

use super::format::money_of;
use super::model::{GoalRow, Ledger};
use super::parts::{CARD, Meter, PageTitle};

#[component]
fn GoalForm(ledger: Signal<Ledger>) -> Element {
    let mut ledger = ledger;
    let amount = ledger.read().goal_amount.clone();
    let error = ledger.read().goal_error.clone();
    let submit = move |event: FormEvent| {
        event.prevent_default();
        ledger.write().add_to_goal();
    };
    rsx! {
        form { novalidate: true, onsubmit: submit, class: "flex flex-col gap-3",
            Field { invalid: error.is_some(), class: "gap-0",
                FieldLabel { class: "mb-1.5", "Amount from Everyday" }
                Input {
                    value: amount,
                    placeholder: "50",
                    inputmode: "decimal",
                    autocomplete: "off",
                    on_value_change: move |text: String| ledger.write().change_goal_amount(text),
                }
                ErrorPresence { error }
            }
            div { class: "flex gap-2",
                Button { r#type: "submit", "Set aside" }
                Button {
                    r#type: "button",
                    variant: ButtonVariant::Ghost,
                    onclick: move |_| ledger.write().close_goal(),
                    "Cancel"
                }
            }
        }
    }
}

#[component]
fn GoalCard(row: GoalRow, is_open: bool, ledger: Signal<Ledger>) -> Element {
    let mut ledger = ledger;
    let id = row.id;
    rsx! {
        li { class: cn(&[CARD, "flex flex-col gap-4 p-4"]),
            div { class: "flex items-start justify-between gap-3",
                div { class: "flex min-w-0 flex-col gap-0.5",
                    h2 { class: "text-sm font-medium text-balance", "{row.name}" }
                    p { class: "text-muted-foreground text-xs", "For {row.due}" }
                }
                if row.is_reached {
                    Badge { variant: BadgeVariant::Success, "Reached" }
                }
            }
            div { class: "flex flex-col gap-2",
                Meter { share: row.share }
                div { class: "text-muted-foreground flex justify-between gap-2 text-xs tabular-nums",
                    span { "{row.saved}" }
                    span { "{row.left}" }
                }
            }
            if is_open {
                GoalForm { ledger }
            } else {
                Button {
                    variant: ButtonVariant::Outline,
                    class: "self-start",
                    "data-goal": id,
                    disabled: row.is_reached,
                    onclick: move |_| ledger.write().open_goal(id),
                    "Set money aside"
                }
            }
        }
    }
}

#[component]
pub fn GoalsPage(ledger: Signal<Ledger>) -> Element {
    let rows = ledger.read().goal_rows();
    let open = ledger.read().open_goal;
    let free = money_of(ledger.read().free_money());
    rsx! {
        PageTitle { title: "Goals", line: "Everyday holds {free} today" }
        ul { class: "grid items-start gap-4 @2xl:grid-cols-2 @5xl:grid-cols-3",
            for row in rows {
                GoalCard { key: "{row.id}", is_open: open == Some(row.id), row, ledger }
            }
        }
    }
}
