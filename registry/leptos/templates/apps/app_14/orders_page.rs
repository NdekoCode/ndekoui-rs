use leptos::ev;
use leptos::prelude::*;
use ndekoui_leptos::cn;

use crate::components::ui::segments::{Segment, Segments};

use super::dom::focus_later;
use super::model::{OrderRow, Shop};
use super::order_detail::OrderDetail;
use super::parts::{EmptyList, SearchField, StageBadge};

pub const OPEN_ROW: &str =
    "[aria-label='Order list, arrow keys move between orders'] [aria-pressed='true']";

const LIST_SIDE: &str = "min-h-0 min-w-0 flex-1 flex-col gap-4 overflow-y-auto p-4 @2xl:p-5";

const DETAIL_SIDE: &str = "bg-background min-h-0 min-w-0 flex-1 flex-col @5xl:w-[25rem] @5xl:flex-none @5xl:border-l @5xl:border-border";

const ROW: &str = "grid w-full cursor-pointer grid-cols-[minmax(0,1fr)_auto] items-center gap-x-3 gap-y-0.5 rounded-lg px-3 py-2.5 text-start text-[13px] outline-none transition-colors duration-150 focus-visible:ring-[3px] focus-visible:ring-ring/25 @2xl:grid-cols-[4rem_minmax(0,1fr)_5rem_6rem_6rem]";

fn list_side_of(is_detail_shown: bool) -> &'static str {
    if is_detail_shown {
        return "hidden @5xl:flex";
    }
    "flex"
}

fn detail_side_of(is_detail_shown: bool) -> &'static str {
    if is_detail_shown {
        return "flex";
    }
    "hidden @5xl:flex"
}

fn row_look_of(is_open: bool) -> &'static str {
    if is_open {
        return "bg-primary/[0.08]";
    }
    "hover:bg-foreground/[0.03]"
}

fn step_of(key: &str) -> i64 {
    match key {
        "ArrowDown" => 1,
        "ArrowUp" => -1,
        _ => 0,
    }
}

#[component]
fn Figures(shop: RwSignal<Shop>) -> impl IntoView {
    let figures = Memo::new(move |_| shop.with(Shop::figures));
    let cells = move || {
        let shown = figures.get();
        shown
            .into_iter()
            .map(|figure| {
                view! {
                    <div class="flex min-w-0 flex-col gap-0.5">
                        <dt class="text-muted-foreground text-xs">{figure.label}</dt>
                        <dd class="text-lg font-semibold tabular-nums">{figure.value}</dd>
                        <dd class="text-muted-foreground truncate text-xs tabular-nums">
                            {figure.hint}
                        </dd>
                    </div>
                }
            })
            .collect_view()
    };
    view! {
        <dl class="bg-card hairline-ring ring-border grid grid-cols-2 gap-x-4 gap-y-4 rounded-xl px-4 py-3.5 shadow-[0_1px_2px_rgb(0_0_0/0.04)] @2xl:grid-cols-4">
            {cells}
        </dl>
    }
}

#[component]
fn OrderButton(row: OrderRow, on_open: Callback<u32>) -> impl IntoView {
    let number = row.number;
    view! {
        <button
            type="button"
            aria-pressed=row.is_open.to_string()
            on:click=move |_| on_open.run(number)
            class=cn(&[ROW, row_look_of(row.is_open)])
        >
            <span class="text-muted-foreground order-3 text-xs tabular-nums @2xl:order-none @2xl:text-[13px]">
                "#" {row.number}
            </span>
            <span class="order-1 flex min-w-0 flex-col @2xl:order-none">
                <span class="truncate font-medium">{row.customer}</span>
                <span class="text-muted-foreground hidden truncate text-xs tabular-nums @2xl:block">
                    {row.placed}
                </span>
            </span>
            <span class="text-muted-foreground hidden text-xs @2xl:block">{row.items}</span>
            <span class="order-4 justify-self-end @2xl:order-none @2xl:justify-self-start">
                <StageBadge stage=row.stage />
            </span>
            <span class="order-2 text-end font-medium tabular-nums @2xl:order-none">
                {row.total}
            </span>
        </button>
    }
}

#[component]
pub fn OrdersPage(shop: RwSignal<Shop>) -> impl IntoView {
    let is_detail_shown = Memo::new(move |_| shop.with(|shop| shop.is_detail_shown));
    let rows = Memo::new(move |_| shop.with(Shop::order_rows));
    let is_empty = Memo::new(move |_| rows.with(Vec::is_empty));
    let counts = Memo::new(move |_| shop.with(Shop::stage_counts));
    let segments = Signal::derive(move || {
        let shown = counts.get();
        shown
            .into_iter()
            .map(|count| Segment::new(count.id, count.label))
            .collect::<Vec<Segment>>()
    });
    let filter_id = Signal::derive(move || shop.with(Shop::stage_filter_id));
    let query = Signal::derive(move || shop.with(|shop| shop.order_query.clone()));
    let shown_total = Memo::new(move |_| shop.with(Shop::shown_total));
    let change_stage = Callback::new(move |id: String| {
        shop.update(|shop| shop.filter_stage(&id));
    });
    let change_query = Callback::new(move |text: String| {
        shop.update(|shop| shop.order_query = text);
    });
    let clear = Callback::new(move |()| shop.update(Shop::clear_order_filters));
    let open = Callback::new(move |number: u32| shop.update(|shop| shop.open(number)));
    let walk = move |event: ev::KeyboardEvent| {
        let step = step_of(&event.key());
        if step == 0 {
            return;
        }
        event.prevent_default();
        shop.update(|shop| shop.step_open(step));
        focus_later(OPEN_ROW);
    };
    let buttons = move || {
        let shown = rows.get();
        shown
            .into_iter()
            .map(|row| view! { <OrderButton row=row on_open=open /> })
            .collect_view()
    };
    let list = move || {
        if is_empty.get() {
            return view! {
                <EmptyList
                    title="No order matches"
                    line="Try another name, or look at every stage again."
                    action="Show all orders"
                    on_action=clear
                />
            }
            .into_any();
        }
        view! {
            <div
                role="group"
                aria-label="Order list, arrow keys move between orders"
                on:keydown=walk
                class="flex flex-col gap-px"
            >
                {buttons}
            </div>
            <p class="text-muted-foreground flex justify-between px-3 py-2 text-xs">
                "Total shown, without cancelled orders"
                <span class="text-foreground font-medium tabular-nums">
                    {move || shown_total.get()}
                </span>
            </p>
        }
        .into_any()
    };
    view! {
        <div class="flex min-h-0 flex-1">
            <section
                aria-label="Orders"
                class=move || cn(&[LIST_SIDE, list_side_of(is_detail_shown.get())])
            >
                <Figures shop=shop />
                <div class="flex flex-col gap-3 @2xl:flex-row @2xl:items-center @2xl:justify-between">
                    <div class="-mx-1 overflow-x-auto px-1 py-0.5">
                        <Segments
                            label="Stage"
                            value=filter_id
                            segments=segments
                            on_value_change=change_stage
                            class="w-max"
                        />
                    </div>
                    <SearchField
                        label="Search name or number"
                        value=query
                        on_change=change_query
                    />
                </div>
                <div class="bg-card hairline-ring ring-border rounded-xl p-1 shadow-[0_1px_2px_rgb(0_0_0/0.04)]">
                    {list}
                </div>
            </section>
            <section
                aria-label="Order detail"
                class=move || cn(&[DETAIL_SIDE, detail_side_of(is_detail_shown.get())])
            >
                <OrderDetail shop=shop />
            </section>
        </div>
    }
}
