use dioxus::prelude::*;
use ndekoui_dioxus::cn;

use crate::components::ui::button::{Button, ButtonVariant};

use super::day_chart::DayChart;
use super::format::money_of;
use super::model::{Ledger, Page};
use super::parts::{CARD, CategoryTile, Meter, PageTitle};
use super::top_bar::MonthSwitcher;

#[component]
fn FlowFigure(label: &'static str, value: String) -> Element {
    rsx! {
        div { class: "flex min-w-0 flex-col gap-0.5",
            dt { class: "text-muted-foreground text-xs", "{label}" }
            dd { class: "text-sm font-medium tabular-nums", "{value}" }
        }
    }
}

#[component]
fn AccountsCard(ledger: Signal<Ledger>) -> Element {
    let rows = ledger.read().account_rows();
    let worth = money_of(ledger.read().net_worth());
    rsx! {
        section { "aria-label": "Accounts", class: cn(&[CARD, "flex flex-col gap-4 p-4"]),
            div { class: "flex flex-col gap-0.5",
                h2 { class: "text-muted-foreground text-xs", "All accounts, end of month" }
                p { class: "text-2xl font-semibold tabular-nums", "{worth}" }
            }
            ul { class: "flex flex-col gap-3",
                for row in rows {
                    li { key: "{row.name}", class: "flex items-center justify-between gap-3",
                        span { class: "flex min-w-0 flex-col",
                            span { class: "truncate text-[13px] font-medium", "{row.name}" }
                            span { class: "text-muted-foreground truncate text-xs", "{row.note}" }
                        }
                        span { class: "text-[13px] font-medium tabular-nums", "{row.balance}" }
                    }
                }
            }
        }
    }
}

#[component]
fn UpcomingCard(ledger: Signal<Ledger>) -> Element {
    let mut ledger = ledger;
    let upcoming = ledger.read().upcoming();
    let is_empty = upcoming.is_empty();
    let short = ledger.read().month().short;
    rsx! {
        section { "aria-label": "Still to come", class: cn(&[CARD, "flex flex-col gap-3 p-4"]),
            h2 { class: "text-sm font-medium", "Still to come" }
            if is_empty {
                p { class: "text-muted-foreground text-[13px]", "No charge left this month." }
            } else {
                ul { class: "flex flex-col gap-2.5",
                    for item in upcoming {
                        li { key: "{item.id}", class: "flex items-center gap-3 text-[13px]",
                            span { class: "text-muted-foreground w-12 text-xs tabular-nums", "{short} {item.day}" }
                            span { class: "min-w-0 flex-1 truncate", "{item.name}" }
                            span { class: "tabular-nums", {money_of(item.amount)} }
                        }
                    }
                }
            }
            Button {
                variant: ButtonVariant::Outline,
                class: "self-start",
                onclick: move |_| ledger.write().go_to(Page::Subscriptions),
                "See subscriptions"
            }
        }
    }
}

#[component]
pub fn OverviewPage(ledger: Signal<Ledger>) -> Element {
    let mut ledger = ledger;
    let left = money_of(ledger.read().left_to_spend());
    let income = money_of(ledger.read().income());
    let spent = money_of(ledger.read().spent());
    let upcoming = money_of(ledger.read().upcoming_total());
    let rows = ledger.read().budget_rows();
    rsx! {
        div { class: "flex flex-wrap items-end justify-between gap-3",
            PageTitle {
                title: "{left} left this month",
                line: "Income, minus what was spent and what is still to come",
            }
            MonthSwitcher { ledger }
        }
        div { class: "grid gap-4 @4xl:grid-cols-[minmax(0,1fr)_20rem]",
            div { class: "flex min-w-0 flex-col gap-4",
                section { "aria-label": "Spending", class: cn(&[CARD, "flex flex-col gap-5 p-4"]),
                    dl { class: "grid grid-cols-3 gap-3",
                        FlowFigure { label: "Came in", value: income }
                        FlowFigure { label: "Went out", value: spent }
                        FlowFigure { label: "Still to come", value: upcoming }
                    }
                    DayChart { ledger }
                }
                section { "aria-label": "Where it went", class: cn(&[CARD, "p-4"]),
                    h2 { class: "mb-2 text-sm font-medium", "Where it went" }
                    ul { class: "-mx-2 flex flex-col",
                        for row in rows {
                            li { key: "{row.index}",
                                button {
                                    r#type: "button",
                                    onclick: move |_| ledger.write().show_category(row.category),
                                    class: "hover:bg-foreground/[0.03] focus-visible:ring-ring/25 grid w-full cursor-pointer grid-cols-[auto_minmax(0,1fr)_auto] items-center gap-x-3 rounded-lg px-2 py-2 text-start text-[13px] outline-none transition-colors duration-150 focus-visible:ring-[3px]",
                                    CategoryTile { category: row.category }
                                    span { class: "flex min-w-0 flex-col gap-1.5",
                                        span { class: "truncate font-medium", "{row.category.label()}" }
                                        Meter { share: row.share, is_over: row.is_over }
                                    }
                                    span { class: "flex w-24 flex-col text-end tabular-nums",
                                        span { class: "font-medium", "{row.spent}" }
                                        span { class: "text-muted-foreground text-xs", "{row.left}" }
                                    }
                                }
                            }
                        }
                    }
                }
            }
            div { class: "flex min-w-0 flex-col gap-4",
                AccountsCard { ledger }
                UpcomingCard { ledger }
            }
        }
    }
}
