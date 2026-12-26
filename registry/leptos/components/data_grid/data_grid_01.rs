use std::cmp::Ordering;

use leptos::ev;
use leptos::prelude::*;
use ndekoui_leptos::cn;
use ndekoui_leptos::icons::{ArrowDownIcon, ArrowUpDownIcon, ArrowUpIcon, RotateCcwIcon};

use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};

use super::parts::cells::{CELL, GRID_CARD, HEAD, HINT, ROW, TOOLBAR, cell_view};
use super::parts::orders::{COLUMNS, Column, ORDERS, Order, compare, text_of};
use super::parts::resize_edge::{MAX_WIDTH, MIN_WIDTH, ResizeEdge};

const SORT_BUTTON: &str = "hover:text-foreground focus-visible:ring-ring/40 flex h-7 max-w-full cursor-pointer items-center gap-1 rounded-md outline-none transition-colors duration-150 focus-visible:ring-[3px] data-sorted:text-foreground [&_svg]:size-3.5 [&_svg]:shrink-0";

const RANK: &str = "bg-foreground/[0.06] flex size-4 items-center justify-center rounded-sm text-[11px] tabular-nums";

const LETTER_WIDTH: f64 = 7.0;

const CELL_ROOM: f64 = 56.0;

#[derive(Clone, Copy, Debug, PartialEq)]
struct SortKey {
    column: Column,
    is_descending: bool,
}

const FIRST_SORT: SortKey = SortKey {
    column: Column::Due,
    is_descending: false,
};

fn first_width_of(column: Column) -> f64 {
    match column {
        Column::Customer => 190.0,
        Column::Owner => 160.0,
        Column::Amount => 120.0,
        _ => 116.0,
    }
}

fn first_widths() -> Vec<f64> {
    COLUMNS.into_iter().map(first_width_of).collect()
}

fn fitted_width_of(column: Column) -> f64 {
    let texts = ORDERS.iter().map(|order| text_of(order, column));
    let longest = texts.map(|text| text.chars().count()).max();
    let letters = longest.unwrap_or_default() as f64;
    let wanted = letters * LETTER_WIDTH + CELL_ROOM;
    wanted.clamp(MIN_WIDTH, MAX_WIDTH)
}

fn next_direction_of(current: Option<SortKey>, column: Column) -> Option<SortKey> {
    match current {
        None => Some(SortKey {
            column,
            is_descending: false,
        }),
        Some(key) if !key.is_descending => Some(SortKey {
            column,
            is_descending: true,
        }),
        Some(_) => None,
    }
}

fn next_sorting_of(sorting: &[SortKey], column: Column, keeps_others: bool) -> Vec<SortKey> {
    let position = sorting.iter().position(|key| key.column == column);
    let current = position.map(|position| sorting[position]);
    let next = next_direction_of(current, column);
    if !keeps_others {
        return next.into_iter().collect();
    }
    let mut kept = sorting.to_vec();
    match (position, next) {
        (Some(position), Some(next)) => kept[position] = next,
        (Some(position), None) => {
            kept.remove(position);
        }
        (None, Some(next)) => kept.push(next),
        (None, None) => {}
    }
    kept
}

fn compare_by(first: &Order, second: &Order, sorting: &[SortKey]) -> Ordering {
    for key in sorting {
        let order = compare(first, second, key.column);
        if order == Ordering::Equal {
            continue;
        }
        if key.is_descending {
            return order.reverse();
        }
        return order;
    }
    first.id.cmp(&second.id)
}

fn sorted_orders(sorting: &[SortKey]) -> Vec<Order> {
    let mut orders = ORDERS.to_vec();
    orders.sort_by(|first, second| compare_by(first, second, sorting));
    orders
}

fn key_in(sorting: &[SortKey], column: Column) -> Option<SortKey> {
    sorting.iter().find(|key| key.column == column).copied()
}

fn rank_in(sorting: &[SortKey], column: Column) -> Option<usize> {
    if sorting.len() < 2 {
        return None;
    }
    let position = sorting.iter().position(|key| key.column == column)?;
    Some(position + 1)
}

fn aria_sort_of(key: Option<SortKey>) -> &'static str {
    match key {
        None => "none",
        Some(key) if key.is_descending => "descending",
        Some(_) => "ascending",
    }
}

fn sorting_text_of(sorting: &[SortKey]) -> String {
    if sorting.is_empty() {
        return "In order of number".to_string();
    }
    let names: Vec<&str> = sorting.iter().map(|key| key.column.label()).collect();
    format!("Sorted by {}", names.join(", then ").to_lowercase())
}

fn width_style_of(width: f64) -> String {
    format!("width:{width}px")
}

fn table_style_of(widths: &[f64]) -> String {
    let total: f64 = widths.iter().sum();
    format!("width:max(100%,{total}px)")
}

fn present_if(is_present: bool) -> Option<&'static str> {
    is_present.then_some("")
}

fn sort_glyph(key: Option<SortKey>) -> AnyView {
    match key {
        None => view! { <ArrowUpDownIcon class="opacity-40" /> }.into_any(),
        Some(key) if key.is_descending => view! { <ArrowDownIcon /> }.into_any(),
        Some(_) => view! { <ArrowUpIcon /> }.into_any(),
    }
}

fn head_view(
    index: usize,
    column: Column,
    widths: RwSignal<Vec<f64>>,
    sorting: RwSignal<Vec<SortKey>>,
) -> impl IntoView {
    let key = Memo::new(move |_| sorting.with(|sorting| key_in(sorting, column)));
    let rank = move || sorting.with(|sorting| rank_in(sorting, column));
    let width = Signal::derive(move || widths.with(|widths| widths[index]));
    let label = column.label();
    let sort = move |event: ev::MouseEvent| {
        let keeps_others = event.shift_key();
        sorting.update(|sorting| *sorting = next_sorting_of(sorting, column, keeps_others));
    };
    let resize = move |next: f64| widths.update(|widths| widths[index] = next);
    let fit = move |_: ()| widths.update(|widths| widths[index] = fitted_width_of(column));
    view! {
        <th
            scope="col"
            aria-sort=move || aria_sort_of(key.get())
            style=move || width_style_of(width.get())
            class=cn(&[HEAD, "relative", column.align_class()])
        >
            <button
                type="button"
                data-sorted=move || present_if(key.get().is_some())
                class=SORT_BUTTON
                on:click=sort
            >
                <span class="truncate">{label}</span>
                {move || sort_glyph(key.get())}
                {move || rank().map(|rank| view! { <span class=RANK>{rank}</span> })}
            </button>
            <ResizeEdge
                width=width
                label=format!("Width of {label}")
                on_resize=resize
                on_fit=fit
            />
        </th>
    }
}

fn row_view(order: Order) -> impl IntoView {
    let cells = COLUMNS.into_iter().map(move |column| {
        let classes = cn(&[CELL, column.align_class()]);
        view! { <td class=classes>{cell_view(order, column)}</td> }
    });
    view! { <tr class=ROW>{cells.collect_view()}</tr> }
}

#[component]
pub fn DataGrid01() -> impl IntoView {
    let widths = RwSignal::new(first_widths());
    let sorting = RwSignal::new(vec![FIRST_SORT]);
    let is_first = Signal::derive(move || {
        let has_first_widths = widths.with(|widths| *widths == first_widths());
        let has_first_sort = sorting.with(|sorting| *sorting == [FIRST_SORT]);
        has_first_widths && has_first_sort
    });
    let orders = move || sorting.with(|sorting| sorted_orders(sorting));
    let reset = move |_: ev::MouseEvent| {
        widths.set(first_widths());
        sorting.set(vec![FIRST_SORT]);
    };
    let heads = COLUMNS
        .into_iter()
        .enumerate()
        .map(|(index, column)| head_view(index, column, widths, sorting));
    view! {
        <section aria-label="Orders" class=cn(&[GRID_CARD, "max-w-4xl"])>
            <div class=TOOLBAR>
                <h3 class="text-sm font-medium">"Orders"</h3>
                <p role="status" class=HINT>
                    {move || sorting.with(|sorting| sorting_text_of(sorting))}
                </p>
                <Button
                    variant=ButtonVariant::Ghost
                    size=ButtonSize::Sm
                    class="ml-auto"
                    disabled=is_first
                    on_click=reset
                >
                    <RotateCcwIcon />
                    "Reset layout"
                </Button>
            </div>
            <div class="hairline-t border-border overflow-x-auto">
                <table
                    class="table-fixed border-separate border-spacing-0"
                    style=move || widths.with(|widths| table_style_of(widths))
                >
                    <thead>
                        <tr>{heads.collect_view()}</tr>
                    </thead>
                    <tbody class="[&>tr:last-child>td]:border-b-0">
                        <For each=orders key=|order| order.id let:order>
                            {row_view(order)}
                        </For>
                    </tbody>
                </table>
            </div>
            <p class=cn(&[HINT, "hairline-t border-border px-3 py-2"])>
                "Hold Shift to sort by a second column. Double click an edge to fit its content."
            </p>
        </section>
    }
}
