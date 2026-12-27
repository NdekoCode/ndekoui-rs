use leptos::prelude::*;
use ndekoui_leptos::cn;
use ndekoui_leptos::icons::XIcon;

use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};

use super::looks::{PANEL_TITLE, move_look_of, side_look_of};
use super::model::{Desk, Fill, LotRow, OrderRow};

const CELL: &str = "py-1.5 text-end tabular-nums";

const EMPTY: &str = "text-muted-foreground px-3 pb-4 text-xs";

#[component]
fn LotLine(row: LotRow, desk: RwSignal<Desk>) -> impl IntoView {
    let index = row.index;
    let close_label = format!("Sell all {}", row.symbol);
    view! {
        <tr class="hairline-t border-border">
            <td class="py-1.5 ps-3">
                <button
                    type="button"
                    on:click=move |_| desk.update(|desk| desk.open_listing(index))
                    class="focus-visible:ring-ring/25 cursor-pointer rounded-sm font-medium underline-offset-4 outline-none hover:underline focus-visible:ring-[3px]"
                >
                    {row.symbol}
                </button>
            </td>
            <td class=CELL>{row.shares}</td>
            <td class=cn(&[CELL, "hidden @lg:table-cell"])>{row.average}</td>
            <td class=cn(&[CELL, "hidden @lg:table-cell"])>{row.value}</td>
            <td class=cn(&[CELL, move_look_of(row.is_gain)])>{row.gain}</td>
            <td class="py-1 ps-3 pe-2 text-end">
                <Button
                    variant=ButtonVariant::Ghost
                    size=ButtonSize::Sm
                    attr:aria-label=close_label
                    on_click=move |_| desk.update(|desk| desk.close_lot(index))
                >
                    "Close"
                </Button>
            </td>
        </tr>
    }
}

#[component]
pub fn Positions(desk: RwSignal<Desk>) -> impl IntoView {
    let rows = Memo::new(move |_| desk.with(Desk::lot_rows));
    let is_empty = Memo::new(move |_| rows.with(Vec::is_empty));
    let lines = move || {
        let shown = rows.get();
        shown
            .into_iter()
            .map(|row| view! { <LotLine row=row desk=desk /> })
            .collect_view()
    };
    let content = move || {
        if is_empty.get() {
            return view! {
                <p class=EMPTY>"Nothing held. A filled buy order shows up here."</p>
            }
            .into_any();
        }
        view! {
            <div class="overflow-x-auto">
                <table class="w-full text-[13px]">
                    <thead class="text-muted-foreground text-xs">
                        <tr>
                            <th scope="col" class="ps-3 pb-1.5 text-start font-normal">
                                "Symbol"
                            </th>
                            <th scope="col" class="pb-1.5 text-end font-normal">
                                "Shares"
                            </th>
                            <th
                                scope="col"
                                class="hidden pb-1.5 text-end font-normal @lg:table-cell"
                            >
                                "Average"
                            </th>
                            <th
                                scope="col"
                                class="hidden pb-1.5 text-end font-normal @lg:table-cell"
                            >
                                "Value"
                            </th>
                            <th scope="col" class="pb-1.5 text-end font-normal">
                                "Gain"
                            </th>
                            <th scope="col" class="pe-3">
                                <span class="sr-only">"Action"</span>
                            </th>
                        </tr>
                    </thead>
                    <tbody>{lines}</tbody>
                </table>
            </div>
        }
        .into_any()
    };
    view! {
        <h2 class=PANEL_TITLE>"Positions"</h2>
        {content}
    }
}

#[component]
fn OrderLine(order: OrderRow, desk: RwSignal<Desk>) -> impl IntoView {
    let id = order.id;
    let cancel_label = format!("Cancel the {} order", order.symbol);
    view! {
        <li class="flex min-h-8 items-center gap-2">
            <span class=side_look_of(order.side)>{order.side.label()}</span>
            <span class="min-w-0 flex-1 truncate tabular-nums">
                {order.symbol} ", " {order.text}
            </span>
            <Button
                variant=ButtonVariant::Ghost
                size=ButtonSize::IconSm
                attr:aria-label=cancel_label
                on_click=move |_| desk.update(|desk| desk.cancel(id))
            >
                <XIcon />
            </Button>
        </li>
    }
}

#[component]
fn FillLine(fill: Fill) -> impl IntoView {
    view! {
        <li class="flex min-h-7 items-center gap-2">
            <span class=side_look_of(fill.side)>{fill.side.label()}</span>
            <span class="min-w-0 flex-1 truncate tabular-nums">{fill.text}</span>
            <span class="text-muted-foreground text-xs tabular-nums">{fill.time}</span>
        </li>
    }
}

#[component]
pub fn Orders(desk: RwSignal<Desk>) -> impl IntoView {
    let orders = Memo::new(move |_| desk.with(Desk::order_rows));
    let fills = Memo::new(move |_| desk.with(|desk| desk.fills.clone()));
    let has_no_order = Memo::new(move |_| orders.with(Vec::is_empty));
    let has_no_fill = Memo::new(move |_| fills.with(Vec::is_empty));
    let order_lines = move || {
        let shown = orders.get();
        shown
            .into_iter()
            .map(|order| view! { <OrderLine order=order desk=desk /> })
            .collect_view()
    };
    let fill_lines = move || {
        let shown = fills.get();
        shown
            .into_iter()
            .map(|fill| view! { <FillLine fill=fill /> })
            .collect_view()
    };
    view! {
        <h2 class=PANEL_TITLE>"Waiting orders"</h2>
        <Show when=move || has_no_order.get()>
            <p class=EMPTY>"No limit order is waiting."</p>
        </Show>
        <ul class="flex flex-col gap-px px-3 text-[13px]">{order_lines}</ul>
        <h2 class=PANEL_TITLE>"Filled this session"</h2>
        <Show when=move || has_no_fill.get()>
            <p class=EMPTY>"Your fills are listed here, newest first."</p>
        </Show>
        <ul class="flex flex-col gap-px px-3 pb-3 text-[13px]">{fill_lines}</ul>
    }
}
