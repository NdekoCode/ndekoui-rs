use dioxus::prelude::*;
use ndekoui_dioxus::cn;
use ndekoui_dioxus::icons::{MinusIcon, PlusIcon};

use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};

use super::format::money_of;
use super::model::{BudgetRow, Ledger};
use super::parts::{CARD, CategoryTile, Meter, PageTitle};
use super::top_bar::MonthSwitcher;

fn plan_title_of(unplanned: i64) -> String {
    let amount = money_of(unplanned.abs());
    if unplanned < 0 {
        return format!("{amount} planned beyond income");
    }
    format!("{amount} of income without a plan")
}

fn left_look_of(is_over: bool) -> &'static str {
    if is_over {
        return "text-destructive-ink text-xs tabular-nums";
    }
    "text-muted-foreground text-xs tabular-nums"
}

#[component]
fn BudgetItem(row: BudgetRow, on_step: EventHandler<(usize, i64)>) -> Element {
    let index = row.index;
    let label = row.category.label();
    rsx! {
        li { class: "grid grid-cols-[auto_minmax(0,1fr)_auto] items-center gap-x-3 gap-y-2 py-3 text-[13px]",
            CategoryTile { category: row.category }
            div { class: "flex min-w-0 flex-col",
                span { class: "truncate font-medium", "{label}" }
                span { class: left_look_of(row.is_over), "{row.spent} spent, {row.left}" }
            }
            div { role: "group", "aria-label": "Limit for {label}", class: "flex items-center gap-1",
                Button {
                    variant: ButtonVariant::Ghost,
                    size: ButtonSize::IconSm,
                    aria_label: "Lower the limit by 25 dollars",
                    onclick: move |_| on_step.call((index, -1)),
                    MinusIcon {}
                }
                span { class: "w-20 text-center font-medium tabular-nums", "{row.limit}" }
                Button {
                    variant: ButtonVariant::Ghost,
                    size: ButtonSize::IconSm,
                    aria_label: "Raise the limit by 25 dollars",
                    onclick: move |_| on_step.call((index, 1)),
                    PlusIcon {}
                }
            }
            div { class: "col-span-3",
                Meter { share: row.share, is_over: row.is_over }
            }
        }
    }
}

#[component]
pub fn BudgetPage(ledger: Signal<Ledger>) -> Element {
    let mut ledger = ledger;
    let rows = ledger.read().budget_rows();
    let title = plan_title_of(ledger.read().unplanned());
    let planned = money_of(ledger.read().planned());
    rsx! {
        div { class: "flex flex-wrap items-end justify-between gap-3",
            PageTitle { title, line: "{planned} planned across seven categories" }
            MonthSwitcher { ledger }
        }
        section { "aria-label": "Limits", class: cn(&[CARD, "px-4 py-1"]),
            ul {
                for row in rows {
                    BudgetItem {
                        key: "{row.index}",
                        row,
                        on_step: move |(index, step): (usize, i64)| ledger.write().change_limit(index, step),
                    }
                }
            }
        }
    }
}
