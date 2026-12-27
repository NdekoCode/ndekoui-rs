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

use leptos::prelude::*;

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
pub fn App12() -> impl IntoView {
    let ledger = RwSignal::new(Ledger::new());
    let page = Memo::new(move |_| ledger.with(|ledger| ledger.page));
    let message = Signal::derive(move || ledger.with(|ledger| ledger.spoken.clone()));
    let last = StoredValue::new(ledger.with_untracked(|ledger| ledger.open_goal));
    let keep = move || {
        let now = ledger.with_untracked(|ledger| ledger.open_goal);
        let before = last.get_value();
        last.set_value(now);
        keep_focus(landings_of(before, now));
    };
    let content = move || match page.get() {
        Page::Overview => view! { <OverviewPage ledger=ledger /> }.into_any(),
        Page::Transactions => view! { <TransactionsPage ledger=ledger /> }.into_any(),
        Page::Budget => view! { <BudgetPage ledger=ledger /> }.into_any(),
        Page::Subscriptions => view! { <SubscriptionsPage ledger=ledger /> }.into_any(),
        Page::Goals => view! { <GoalsPage ledger=ledger /> }.into_any(),
    };
    view! {
        <div class="bg-background text-foreground @container min-h-dvh w-full">
            <TopBar ledger=ledger />
            <main
                tabindex="-1"
                on:click=move |_| keep()
                class="outline-none mx-auto flex w-full max-w-6xl flex-col gap-5 px-4 pt-6 pb-12">
                {content} <p class="text-muted-foreground text-xs">"Illustrative accounts and amounts."</p>
            </main>
            <TransactionForm ledger=ledger />
            <LiveRegion message=message />
        </div>
    }
}
