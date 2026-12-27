use dioxus::prelude::*;
use ndekoui_dioxus::cn;
use ndekoui_dioxus::icons::Trash2Icon;

use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::input::Input;

use super::choice_menu::{Choice, ChoiceMenu};
use super::model::{CATEGORIES, Ledger, TransactionRow};
use super::parts::{CARD, CategoryTile, PageTitle};
use super::top_bar::MonthSwitcher;

const ALL: &str = "All categories";

fn amount_look_of(is_income: bool) -> &'static str {
    if is_income {
        return "text-success-foreground w-24 text-end font-medium tabular-nums";
    }
    "w-24 text-end font-medium tabular-nums"
}

pub fn category_choices() -> Vec<Choice> {
    let categories = CATEGORIES.into_iter();
    let choices = categories.map(|category| Choice::new(category.label(), category.label()));
    choices.collect()
}

fn filter_choices() -> Vec<Choice> {
    let mut choices = vec![Choice::new(ALL, ALL)];
    choices.extend(category_choices());
    choices
}

fn filter_value_of(ledger: &Ledger) -> String {
    let Some(category) = ledger.category_filter else {
        return ALL.to_string();
    };
    category.label().to_string()
}

#[component]
fn TransactionItem(row: TransactionRow, ledger: Signal<Ledger>) -> Element {
    let mut ledger = ledger;
    let id = row.id;
    let remove_label = format!("Remove {}", row.payee);
    let menu_label = format!("Category of {}", row.payee);
    rsx! {
        li { class: "flex flex-wrap items-center gap-x-3 gap-y-2 py-2 text-[13px]",
            CategoryTile { category: row.category }
            span { class: "flex min-w-0 flex-1 flex-col",
                span { class: "truncate font-medium", "{row.payee}" }
                span { class: "text-muted-foreground truncate text-xs", "{row.account}" }
            }
            div { class: "order-last flex w-full justify-end gap-1 @2xl:order-none @2xl:w-auto",
                ChoiceMenu {
                    label: menu_label,
                    value: row.category.label(),
                    choices: category_choices(),
                    on_change: move |label: String| ledger.write().move_to_category(id, &label),
                    class: "w-40",
                }
                Button {
                    variant: ButtonVariant::Ghost,
                    size: ButtonSize::Icon,
                    aria_label: remove_label,
                    onclick: move |_| ledger.write().remove(id),
                    Trash2Icon {}
                }
            }
            span { class: amount_look_of(row.is_income), "{row.amount}" }
        }
    }
}

#[component]
pub fn TransactionsPage(ledger: Signal<Ledger>) -> Element {
    let mut ledger = ledger;
    let groups = ledger.read().day_groups();
    let is_empty = groups.is_empty();
    let query = ledger.read().query.clone();
    let filter = filter_value_of(&ledger.read());
    let line = ledger.read().shown_label();
    rsx! {
        div { class: "flex flex-wrap items-end justify-between gap-3",
            PageTitle { title: "Transactions", line }
            MonthSwitcher { ledger }
        }
        div { class: "flex flex-col gap-2 @lg:flex-row",
            Input {
                r#type: "search",
                aria_label: "Search transactions",
                placeholder: "Search a shop or a person",
                value: query,
                on_value_change: move |text: String| ledger.write().query = text,
                class: "@lg:max-w-72",
            }
            ChoiceMenu {
                label: "Category",
                value: filter,
                choices: filter_choices(),
                on_change: move |label: String| ledger.write().filter_by(&label),
                class: "w-full @lg:w-44",
            }
        }
        if is_empty {
            div { class: cn(&[CARD, "flex flex-col items-center gap-1 px-6 py-14 text-center"]),
                p { class: "text-sm font-medium", "Nothing in this view" }
                p { class: "text-muted-foreground text-xs", "No transaction of this month matches the filters." }
                Button {
                    variant: ButtonVariant::Outline,
                    class: "mt-3",
                    onclick: move |_| ledger.write().clear_filters(),
                    "Clear filters"
                }
            }
        } else {
            div { class: "flex flex-col gap-3",
                for group in groups {
                    section {
                        key: "{group.day}",
                        "aria-label": "{group.label}",
                        class: cn(&[CARD, "px-4 py-2.5"]),
                        div { class: "text-muted-foreground flex justify-between text-xs tabular-nums",
                            h2 { "{group.label}" }
                            span { "{group.total}" }
                        }
                        ul {
                            for row in group.rows {
                                TransactionItem { key: "{row.id}", row, ledger }
                            }
                        }
                    }
                }
            }
        }
    }
}
