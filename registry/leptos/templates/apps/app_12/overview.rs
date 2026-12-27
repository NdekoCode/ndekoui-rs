use leptos::prelude::*;
use ndekoui_leptos::cn;

use crate::components::ui::button::{Button, ButtonVariant};

use super::day_chart::DayChart;
use super::format::money_of;
use super::model::{Ledger, Page};
use super::parts::{CARD, CategoryTile, Meter, PageTitle};
use super::top_bar::MonthSwitcher;

#[component]
fn FlowFigure(label: &'static str, value: Signal<String>) -> impl IntoView {
    view! {
        <div class="flex min-w-0 flex-col gap-0.5">
            <dt class="text-muted-foreground text-xs">{label}</dt>
            <dd class="text-sm font-medium tabular-nums">{move || value.get()}</dd>
        </div>
    }
}

#[component]
fn AccountsCard(ledger: RwSignal<Ledger>) -> impl IntoView {
    let rows = Memo::new(move |_| ledger.with(Ledger::account_rows));
    let worth = move || money_of(ledger.with(Ledger::net_worth));
    let items = move || {
        let shown = rows.get();
        shown
            .into_iter()
            .map(|row| {
                view! {
                    <li class="flex items-center justify-between gap-3">
                        <span class="flex min-w-0 flex-col">
                            <span class="truncate text-[13px] font-medium">{row.name}</span>
                            <span class="text-muted-foreground truncate text-xs">{row.note}</span>
                        </span>
                        <span class="text-[13px] font-medium tabular-nums">{row.balance}</span>
                    </li>
                }
            })
            .collect_view()
    };
    view! {
        <section aria-label="Accounts" class=cn(&[CARD, "flex flex-col gap-4 p-4"])>
            <div class="flex flex-col gap-0.5">
                <h2 class="text-muted-foreground text-xs">"All accounts, end of month"</h2>
                <p class="text-2xl font-semibold tabular-nums">{worth}</p>
            </div>
            <ul class="flex flex-col gap-3">{items}</ul>
        </section>
    }
}

#[component]
fn UpcomingCard(ledger: RwSignal<Ledger>) -> impl IntoView {
    let upcoming = Memo::new(move |_| ledger.with(Ledger::upcoming));
    let list = move || {
        let shown = upcoming.get();
        let short = ledger.with_untracked(|ledger| ledger.month().short);
        if shown.is_empty() {
            return view! {
                <p class="text-muted-foreground text-[13px]">"No charge left this month."</p>
            }
            .into_any();
        }
        let items = shown
            .into_iter()
            .map(|item| {
                view! {
                    <li class="flex items-center gap-3 text-[13px]">
                        <span class="text-muted-foreground w-12 text-xs tabular-nums">
                            {short} " " {item.day}
                        </span>
                        <span class="min-w-0 flex-1 truncate">{item.name}</span>
                        <span class="tabular-nums">{money_of(item.amount)}</span>
                    </li>
                }
            })
            .collect_view();
        view! { <ul class="flex flex-col gap-2.5">{items}</ul> }.into_any()
    };
    view! {
        <section aria-label="Still to come" class=cn(&[CARD, "flex flex-col gap-3 p-4"])>
            <h2 class="text-sm font-medium">"Still to come"</h2>
            {list}
            <Button
                variant=ButtonVariant::Outline
                class="self-start"
                on_click=move |_| ledger.update(|ledger| ledger.go_to(Page::Subscriptions))
            >
                "See subscriptions"
            </Button>
        </section>
    }
}

#[component]
pub fn OverviewPage(ledger: RwSignal<Ledger>) -> impl IntoView {
    let title = Signal::derive(move || {
        let left = money_of(ledger.with(Ledger::left_to_spend));
        format!("{left} left this month")
    });
    let income = Signal::derive(move || money_of(ledger.with(Ledger::income)));
    let spent = Signal::derive(move || money_of(ledger.with(Ledger::spent)));
    let upcoming = Signal::derive(move || money_of(ledger.with(Ledger::upcoming_total)));
    let rows = Memo::new(move |_| ledger.with(Ledger::budget_rows));
    let items = move || {
        let shown = rows.get();
        shown
            .into_iter()
            .map(|row| {
                let category = row.category;
                view! {
                    <li>
                        <button
                            type="button"
                            on:click=move |_| {
                                ledger.update(|ledger| ledger.show_category(category));
                            }
                            class="hover:bg-foreground/[0.03] focus-visible:ring-ring/25 grid w-full cursor-pointer grid-cols-[auto_minmax(0,1fr)_auto] items-center gap-x-3 rounded-lg px-2 py-2 text-start text-[13px] outline-none transition-colors duration-150 focus-visible:ring-[3px]"
                        >
                            <CategoryTile category=category />
                            <span class="flex min-w-0 flex-col gap-1.5">
                                <span class="truncate font-medium">{category.label()}</span>
                                <Meter share=row.share is_over=row.is_over />
                            </span>
                            <span class="flex w-24 flex-col text-end tabular-nums">
                                <span class="font-medium">{row.spent}</span>
                                <span class="text-muted-foreground text-xs">{row.left}</span>
                            </span>
                        </button>
                    </li>
                }
            })
            .collect_view()
    };
    view! {
        <div class="flex flex-wrap items-end justify-between gap-3">
            <PageTitle
                title=title
                line="Income, minus what was spent and what is still to come"
            />
            <MonthSwitcher ledger=ledger />
        </div>
        <div class="grid gap-4 @4xl:grid-cols-[minmax(0,1fr)_20rem]">
            <div class="flex min-w-0 flex-col gap-4">
                <section aria-label="Spending" class=cn(&[CARD, "flex flex-col gap-5 p-4"])>
                    <dl class="grid grid-cols-3 gap-3">
                        <FlowFigure label="Came in" value=income />
                        <FlowFigure label="Went out" value=spent />
                        <FlowFigure label="Still to come" value=upcoming />
                    </dl>
                    <DayChart ledger=ledger />
                </section>
                <section aria-label="Where it went" class=cn(&[CARD, "p-4"])>
                    <h2 class="mb-2 text-sm font-medium">"Where it went"</h2>
                    <ul class="-mx-2 flex flex-col">{items}</ul>
                </section>
            </div>
            <div class="flex min-w-0 flex-col gap-4">
                <AccountsCard ledger=ledger />
                <UpcomingCard ledger=ledger />
            </div>
        </div>
    }
}
