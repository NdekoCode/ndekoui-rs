use leptos::ev;
use leptos::prelude::*;
use ndekoui_leptos::cn;
use ndekoui_leptos::icons::{BankIcon, SearchIcon};

use crate::components::ui::badge::{Badge, BadgeVariant};
use crate::components::ui::empty_state::EmptyState;
use crate::components::ui::input::Input;

use super::choice_menu::{Choice, ChoiceMenu};
use super::model::{Console, FILTERS, Payment, Payout, Tab};
use super::money::money_of;

const ROW: &str = "focus-visible:ring-ring/25 grid w-full cursor-pointer grid-cols-[minmax(0,1fr)_auto] items-center gap-x-4 gap-y-0.5 rounded-lg px-3 py-2.5 text-left outline-none transition-colors duration-150 focus-visible:ring-[3px] focus-visible:ring-inset @2xl/list:grid-cols-[minmax(0,1fr)_8rem_7rem_6rem]";

fn row_look_of(is_selected: bool) -> &'static str {
    if is_selected {
        return "bg-foreground/[0.07]";
    }
    "hover:bg-foreground/[0.03]"
}

fn payout_badge_of(has_arrived: bool) -> (&'static str, BadgeVariant) {
    if has_arrived {
        return ("Arrived", BadgeVariant::Success);
    }
    ("On its way", BadgeVariant::Info)
}

fn second_line_of(payment: &Payment, tab: Tab) -> &'static str {
    let dispute = payment.dispute.as_ref();
    match (tab, dispute) {
        (Tab::Disputes, Some(dispute)) => dispute.reason,
        _ => payment.what,
    }
}

fn filter_choices() -> Vec<Choice> {
    let filters = FILTERS.into_iter();
    filters.map(|filter| Choice::new(filter, filter)).collect()
}

#[component]
fn PaymentRow(payment: Payment, desk: RwSignal<Console>) -> impl IntoView {
    let id = payment.id;
    let is_selected = Memo::new(move |_| desk.with(|desk| desk.selected == Some(id)));
    let tab = desk.with_untracked(|desk| desk.tab);
    let (status, variant) = payment.status();
    let second_line = second_line_of(&payment, tab);
    view! {
        <li>
            <button
                type="button"
                data-payment=id
                aria-pressed=move || is_selected.get().to_string()
                on:click=move |_| desk.update(|desk| desk.pick(id))
                class=move || cn(&[ROW, row_look_of(is_selected.get())])
            >
                <span class="row-span-2 min-w-0 @2xl/list:row-span-1">
                    <span class="block truncate text-[13px] font-medium">{payment.who}</span>
                    <span class="text-muted-foreground block truncate text-xs">{second_line}</span>
                </span>
                <span class="text-muted-foreground hidden truncate text-xs @2xl/list:block">
                    {payment.time}
                </span>
                <span class="order-last col-start-2 justify-self-end @2xl/list:order-none @2xl/list:col-start-auto @2xl/list:justify-self-start">
                    <Badge variant=variant>{status}</Badge>
                </span>
                <span class="text-right text-[13px] font-medium tabular-nums">
                    {money_of(payment.cents)}
                </span>
            </button>
        </li>
    }
}

#[component]
fn PayoutRow(payout: Payout) -> impl IntoView {
    let (status, variant) = payout_badge_of(payout.has_arrived);
    view! {
        <li class="flex items-center gap-3 px-3 py-2.5 transition-[opacity,translate] duration-200 starting:-translate-y-1 starting:opacity-0 motion-reduce:transition-none">
            <BankIcon class="text-muted-foreground size-4 shrink-0" />
            <div class="min-w-0 flex-1">
                <p class="truncate text-[13px] font-medium">{payout.day}</p>
                <p class="text-muted-foreground text-xs tabular-nums">
                    "Payout " {payout.id} ", account ending 0618"
                </p>
            </div>
            <Badge variant=variant>{status}</Badge>
            <span class="shrink-0 text-right @lg:w-24 text-[13px] font-medium tabular-nums">
                {money_of(payout.cents)}
            </span>
        </li>
    }
}

#[component]
pub fn PayoutList(desk: RwSignal<Console>) -> impl IntoView {
    let payouts = Memo::new(move |_| desk.with(|desk| desk.payouts.clone()));
    view! {
        <ul aria-label="Payouts" class="min-h-0 flex-1 overflow-y-auto">
            <For each=move || payouts.get() key=|payout| payout.id let:payout>
                <PayoutRow payout=payout />
            </For>
        </ul>
    }
}

#[component]
pub fn PaymentList(desk: RwSignal<Console>) -> impl IntoView {
    let payments = Memo::new(move |_| desk.with(Console::shown));
    let is_empty = move || payments.with(Vec::is_empty);
    let query = Signal::derive(move || desk.with(|desk| desk.query.clone()));
    let tab = Memo::new(move |_| desk.with(|desk| desk.tab));
    let filter = Signal::derive(move || desk.with(|desk| desk.filter.clone()));
    let change_filter =
        Callback::new(move |filter: String| desk.update(|desk| desk.filter = filter));
    let rows = move || {
        let payments = payments.get().into_iter();
        payments
            .map(|payment| view! { <PaymentRow payment=payment desk=desk /> })
            .collect_view()
    };
    view! {
        <div class="@container/list flex min-h-0 flex-1 flex-col gap-2">
            <div class="flex gap-2">
                <div
                    class="relative min-w-0 flex-1 @2xl/list:max-w-72"
                    on:keydown=move |event: ev::KeyboardEvent| event.stop_propagation()
                >
                    <SearchIcon class="text-muted-foreground pointer-events-none absolute top-1/2 left-2.5 size-4 -translate-y-1/2" />
                    <Input
                        attr:r#type="search"
                        attr:aria-label="Search by name, item or number"
                        attr:placeholder="Name, item or number"
                        value=query
                        on_value_change=move |text: String| desk.update(|desk| desk.query = text)
                        class="pl-8"
                    />
                </div>
                <Show when=move || tab.get() == Tab::Payments>
                    <ChoiceMenu
                        label="Status"
                        value=filter
                        choices=filter_choices()
                        on_change=change_filter
                        class="w-28"
                    />
                </Show>
            </div>
            <Show when=is_empty>
                <EmptyState
                    title="Nothing matches"
                    description="Try another name or show every status."
                />
            </Show>
            <ul aria-label=move || tab.get().label() class="min-h-0 flex-1 overflow-y-auto">
                {rows}
            </ul>
        </div>
    }
}
