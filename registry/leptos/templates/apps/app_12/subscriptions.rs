use leptos::prelude::*;
use ndekoui_leptos::cn;

use crate::components::ui::company_mark::CompanyMark;
use crate::components::ui::switch::Switch;

use super::format::money_of;
use super::model::{Ledger, Subscription};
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

fn is_kept(ledger: &Ledger, id: &str) -> bool {
    let mut subscriptions = ledger.subscriptions.iter();
    subscriptions.any(|item| item.id == id && item.is_active)
}

#[component]
fn SubscriptionItem(item: Subscription, ledger: RwSignal<Ledger>) -> impl IntoView {
    let id = item.id;
    let day = item.day;
    let is_active = Signal::derive(move || ledger.with(|ledger| is_kept(ledger, id)));
    let mark_class = Signal::derive(move || Some(mark_look_of(is_active.get()).to_string()));
    let switch_label = format!("Keep {}", item.name);
    view! {
        <li class="flex items-center gap-4 py-3 text-[13px]">
            <div class=move || cn(&[ROW, row_look_of(is_active.get())])>
                <CompanyMark seed=item.name class=mark_class />
                <span class="flex min-w-0 flex-1 flex-col">
                    <span class="truncate font-medium">{item.name}</span>
                    <span class="text-muted-foreground truncate text-xs">{item.note}</span>
                </span>
                <span class="flex flex-col text-end tabular-nums">
                    <span class="font-medium">{money_of(item.amount)}</span>
                    <span class="text-muted-foreground text-xs">
                        {move || schedule_of(is_active.get(), day)}
                    </span>
                </span>
            </div>
            <Switch
                checked=is_active
                on_checked_change=move |_: bool| {
                    ledger.update(|ledger| ledger.toggle_subscription(id));
                }
                attr:aria-label=switch_label
            />
        </li>
    }
}

#[component]
pub fn SubscriptionsPage(ledger: RwSignal<Ledger>) -> impl IntoView {
    let title = Signal::derive(move || {
        let monthly = money_of(ledger.with(Ledger::subscription_total));
        format!("{monthly} a month")
    });
    let line = Signal::derive(move || {
        let total = ledger.with(Ledger::subscription_total);
        let yearly = money_of(total * 12);
        let paused = money_of(ledger.with(Ledger::paused_total));
        format!("{yearly} over a year, {paused} a month paused")
    });
    let subscriptions = ledger.with_untracked(|ledger| ledger.subscriptions.clone());
    let items = subscriptions
        .into_iter()
        .map(|item| view! { <SubscriptionItem item=item ledger=ledger /> })
        .collect_view();
    view! {
        <PageTitle title=title line=line />
        <section aria-label="Subscriptions" class=cn(&[CARD, "px-4 py-1"])>
            <ul>{items}</ul>
        </section>
    }
}
