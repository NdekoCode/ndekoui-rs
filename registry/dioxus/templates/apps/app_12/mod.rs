pub mod budget;
pub mod choice_menu;
pub mod data;
pub mod day_chart;
pub mod dom;
pub mod format;
pub mod glyphs;
pub mod goals;
pub mod model;
pub mod overview;
pub mod parts;
pub mod subscriptions;
pub mod top_bar;
pub mod transaction_form;
pub mod transactions;

use dioxus::prelude::*;

use crate::components::ui::live_region::LiveRegion;

use self::budget::BudgetPage;
use self::dom::keep_focus;
use self::goals::GoalsPage;
use self::model::{Ledger, Page};
use self::overview::OverviewPage;
use self::subscriptions::SubscriptionsPage;
use self::top_bar::TopBar;
use self::transaction_form::TransactionForm;
use self::transactions::TransactionsPage;

fn landings_of(before: Option<&str>, now: Option<&str>) -> Vec<String> {
    let mut landings = Vec::new();
    if now.is_some() {
        landings.push("main form input".to_string());
    }
    if let Some(id) = before {
        landings.push(format!("[data-goal='{id}']"));
    }
    landings
}

#[component]
pub fn App12() -> Element {
    let ledger = use_signal(Ledger::new);
    let page = ledger.read().page;
    let message = ledger.read().spoken.clone();
    let mut last = use_signal(|| ledger.peek().open_goal);
    let mut keep = move || {
        let now = ledger.peek().open_goal;
        let before = last.replace(now);
        keep_focus(landings_of(before, now));
    };
    rsx! {
        div { class: "bg-background text-foreground @container min-h-dvh w-full",
            TopBar { ledger }
            main {
                tabindex: "-1",
                onclick: move |_| keep(),
                class: "outline-none mx-auto flex w-full max-w-6xl flex-col gap-5 px-4 pt-6 pb-12",
                match page {
                    Page::Overview => rsx! {
                        OverviewPage { ledger }
                    },
                    Page::Transactions => rsx! {
                        TransactionsPage { ledger }
                    },
                    Page::Budget => rsx! {
                        BudgetPage { ledger }
                    },
                    Page::Subscriptions => rsx! {
                        SubscriptionsPage { ledger }
                    },
                    Page::Goals => rsx! {
                        GoalsPage { ledger }
                    },
                }
                p { class: "text-muted-foreground text-xs", "Illustrative accounts and amounts." }
            }
            TransactionForm { ledger }
            LiveRegion { message }
        }
    }
}
