use dioxus::prelude::*;
use ndekoui_dioxus::cn;

use crate::components::ui::company_mark::CompanyMark;
use crate::components::ui::switch::Switch;

use super::format::money_of;
use super::model::Ledger;
use super::parts::{CARD, PageTitle};

const ROW: &str = "flex min-w-0 flex-1 items-center gap-3 transition-colors duration-200";

fn row_look_of(is_active: bool) -> &'static str {
    if is_active {
        return "text-foreground";
    }
    "text-muted-foreground"
}

fn mark_look_of(is_active: bool) -> &'static str {
    if is_active {
        return "size-8 rounded-lg transition-opacity duration-200";
    }
    "size-8 rounded-lg opacity-50 transition-opacity duration-200"
}

fn schedule_of(is_active: bool, day: u32) -> String {
    if is_active {
        return format!("Day {day} of the month");
    }
    "Paused".to_string()
}

#[component]
pub fn SubscriptionsPage(ledger: Signal<Ledger>) -> Element {
    let mut ledger = ledger;
    let items = ledger.read().subscriptions.clone();
    let total = ledger.read().subscription_total();
    let monthly = money_of(total);
    let yearly = money_of(total * 12);
    let paused = money_of(ledger.read().paused_total());
    rsx! {
        PageTitle {
            title: "{monthly} a month",
            line: "{yearly} over a year, {paused} a month paused",
        }
        section { "aria-label": "Subscriptions", class: cn(&[CARD, "px-4 py-1"]),
            ul {
                for item in items {
                    li { key: "{item.id}", class: "flex items-center gap-4 py-3 text-[13px]",
                        div { class: cn(&[ROW, row_look_of(item.is_active)]),
                            CompanyMark { seed: item.name, class: mark_look_of(item.is_active) }
                            span { class: "flex min-w-0 flex-1 flex-col",
                                span { class: "truncate font-medium", "{item.name}" }
                                span { class: "text-muted-foreground truncate text-xs", "{item.note}" }
                            }
                            span { class: "flex flex-col text-end tabular-nums",
                                span { class: "font-medium", {money_of(item.amount)} }
                                span { class: "text-muted-foreground text-xs",
                                    {schedule_of(item.is_active, item.day)}
                                }
                            }
                        }
                        Switch {
                            checked: item.is_active,
                            on_checked_change: move |_: bool| ledger.write().toggle_subscription(item.id),
                            aria_label: "Keep {item.name}",
                        }
                    }
                }
            }
        }
    }
}
