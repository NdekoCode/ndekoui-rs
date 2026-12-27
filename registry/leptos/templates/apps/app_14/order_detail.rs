use leptos::prelude::*;
use ndekoui_leptos::icons::{ArrowLeftIcon, MapPinIcon};

use crate::components::ui::avatar::Avatar;
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::checkbox::Checkbox;

use super::data::customer_of;
use super::format::money_of;
use super::fulfilment::{FulfilmentCard, StepTrack};
use super::model::{LineRow, Order, Shop, Stage};
use super::parts::{ProductTile, StageBadge};

fn picked_at(shop: &Shop, index: usize) -> bool {
    let order = shop.current();
    let line = order.and_then(|order| order.lines.get(index));
    line.is_some_and(|line| line.is_picked)
}

fn shortage_at(shop: &Shop, index: usize) -> Option<String> {
    let row = shop.line_rows().into_iter().nth(index);
    row.and_then(|row| row.shortage)
}

#[component]
fn LineItem(shop: RwSignal<Shop>, row: LineRow, can_pick: bool) -> impl IntoView {
    let index = row.index;
    let product = row.product;
    let label = format!("Picked {}", product.name);
    let note = format!("{}, {} ordered", product.sku, row.quantity);
    let is_picked = Signal::derive(move || shop.with(|shop| picked_at(shop, index)));
    let shortage = Memo::new(move |_| shop.with(|shop| shortage_at(shop, index)));
    let check = can_pick.then(|| {
        view! {
            <Checkbox
                checked=is_picked
                on_checked_change=move |_: bool| shop.update(|shop| shop.toggle_picked(index))
                attr:aria-label=label
            />
        }
    });
    let note_view = move || {
        if let Some(shortage) = shortage.get() {
            return view! { <span class="text-destructive-ink text-xs">{shortage}</span> }
                .into_any();
        }
        let note = note.clone();
        view! { <span class="text-muted-foreground text-xs tabular-nums">{note}</span> }.into_any()
    };
    view! {
        <li class="flex items-center gap-3 py-2">
            {check} <ProductTile kind=product.kind />
            <div class="flex min-w-0 flex-1 flex-col">
                <span class="truncate text-[13px] font-medium">{product.name}</span>
                {note_view}
            </div>
            <span class="text-[13px] tabular-nums">{row.total}</span>
        </li>
    }
}

#[component]
fn AmountRow(label: &'static str, value: String) -> impl IntoView {
    view! {
        <div class="flex justify-between gap-3">
            <dt class="text-muted-foreground">{label}</dt>
            <dd class="tabular-nums">{value}</dd>
        </div>
    }
}

#[component]
fn OpenOrder(shop: RwSignal<Shop>, order: Order) -> impl IntoView {
    let customer = customer_of(order.customer);
    let rows = shop.with_untracked(Shop::line_rows);
    let can_pick = order.stage == Stage::New;
    let subtotal = money_of(order.subtotal());
    let shipping = money_of(order.shipping);
    let total = money_of(order.total());
    let lines = rows
        .into_iter()
        .map(|row| view! { <LineItem shop=shop row=row can_pick=can_pick /> })
        .collect_view();
    view! {
        <header class="flex shrink-0 items-center gap-2 px-4 py-3">
            <Button
                variant=ButtonVariant::Ghost
                size=ButtonSize::IconSm
                attr:aria-label="Back to the orders"
                on_click=move |_| shop.update(Shop::close_detail)
                class="@5xl:hidden"
            >
                <ArrowLeftIcon />
            </Button>
            <div class="flex min-w-0 flex-1 flex-col">
                <h2 class="text-sm font-medium tabular-nums">"Order #" {order.number}</h2>
                <p class="text-muted-foreground text-xs tabular-nums">"Placed " {order.placed}</p>
            </div>
            <StageBadge stage=order.stage />
        </header>
        <div class="flex min-h-0 flex-1 flex-col gap-5 overflow-y-auto px-4 pb-5">
            <StepTrack stage=order.stage />
            <FulfilmentCard shop=shop order=order />
            <section aria-label="Items">
                <h3 class="text-[13px] font-medium">"Items"</h3>
                <ul class="flex flex-col">{lines}</ul>
                <dl class="bg-foreground/[0.03] mt-2 flex flex-col gap-1.5 rounded-lg px-3 py-2.5 text-[13px]">
                    <AmountRow label="Items" value=subtotal />
                    <AmountRow label="Shipping" value=shipping />
                    <div class="flex justify-between gap-3 font-medium">
                        <dt>"Total"</dt>
                        <dd class="tabular-nums">{total}</dd>
                    </div>
                </dl>
            </section>
            <section aria-label="Customer" class="flex flex-col gap-3">
                <h3 class="text-[13px] font-medium">"Customer"</h3>
                <div class="flex items-center gap-2.5">
                    <Avatar seed=customer.name class="size-8" />
                    <div class="flex min-w-0 flex-1 flex-col">
                        <span class="truncate text-[13px] font-medium">{customer.name}</span>
                        <span class="text-muted-foreground truncate text-xs">{customer.email}</span>
                    </div>
                    <Button
                        variant=ButtonVariant::Ghost
                        size=ButtonSize::Sm
                        on_click=move |_| shop.update(|shop| shop.show_orders_of(customer.name))
                    >
                        "All orders"
                    </Button>
                </div>
                <p class="text-muted-foreground flex items-start gap-2 text-[13px]">
                    <MapPinIcon class="mt-0.5 size-4 shrink-0" />
                    {customer.address}
                    ", "
                    {customer.town}
                </p>
            </section>
        </div>
    }
}

#[component]
pub fn OrderDetail(shop: RwSignal<Shop>) -> impl IntoView {
    let shown = Memo::new(move |_| {
        shop.with(|shop| shop.current().map(|order| (order.number, order.stage)))
    });
    move || {
        let _ = shown.get();
        let current = shop.with_untracked(|shop| shop.current().cloned());
        let Some(order) = current else {
            return view! {
                <div class="text-muted-foreground flex flex-1 items-center justify-center p-8 text-center text-[13px]">
                    "Pick an order to see what it needs"
                </div>
            }
            .into_any();
        };
        view! { <OpenOrder shop=shop order=order /> }.into_any()
    }
}
