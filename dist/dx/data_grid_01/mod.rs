use std::cmp::Ordering;

use dioxus::prelude::*;
use ndekoui_dioxus::cn;
use ndekoui_dioxus::icons::{ArrowDownIcon, ArrowUpDownIcon, ArrowUpIcon, RotateCcwIcon};

use crate::components::button::{Button, ButtonSize, ButtonVariant};

use self::parts::cells::{CELL, GRID_CARD, HEAD, HINT, ROW, TOOLBAR, cell_view};
use self::parts::orders::{COLUMNS, Column, ORDERS, Order, compare, text_of};
use self::parts::resize_edge::{MAX_WIDTH, MIN_WIDTH, ResizeEdge};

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

fn sort_glyph(key: Option<SortKey>) -> Element {
    match key {
        None => rsx! {
            ArrowUpDownIcon { class: "opacity-40" }
        },
        Some(key) if key.is_descending => rsx! {
            ArrowDownIcon {}
        },
        Some(_) => rsx! {
            ArrowUpIcon {}
        },
    }
}

fn head_view(
    index: usize,
    column: Column,
    mut widths: Signal<Vec<f64>>,
    mut sorting: Signal<Vec<SortKey>>,
) -> Element {
    let key = key_in(&sorting.read(), column);
    let rank = rank_in(&sorting.read(), column);
    let width = widths.read()[index];
    let label = column.label();
    let sort = move |event: MouseEvent| {
        let keeps_others = event.modifiers().shift();
        let next = next_sorting_of(&sorting.peek(), column, keeps_others);
        sorting.set(next);
    };
    rsx! {
        th {
            key: "{label}",
            scope: "col",
            aria_sort: aria_sort_of(key),
            style: width_style_of(width),
            class: cn(&[HEAD, "relative", column.align_class()]),
            button {
                r#type: "button",
                "data-sorted": present_if(key.is_some()),
                class: SORT_BUTTON,
                onclick: sort,
                span { class: "truncate", "{label}" }
                {sort_glyph(key)}
                if let Some(rank) = rank {
                    span { class: RANK, "{rank}" }
                }
            }
            ResizeEdge {
                width,
                label: "Width of {label}",
                on_resize: move |next: f64| widths.write()[index] = next,
                on_fit: move |_| widths.write()[index] = fitted_width_of(column),
            }
        }
    }
}

fn row_view(order: Order) -> Element {
    rsx! {
        tr { key: "{order.id}", class: ROW,
            for column in COLUMNS {
                td {
                    key: "{column.label()}",
                    class: cn(&[CELL, column.align_class()]),
                    {cell_view(order, column)}
                }
            }
        }
    }
}

#[component]
pub fn DataGrid01() -> Element {
    let mut widths = use_signal(first_widths);
    let mut sorting = use_signal(|| vec![FIRST_SORT]);
    let is_first = *widths.read() == first_widths() && *sorting.read() == [FIRST_SORT];
    let orders = sorted_orders(&sorting.read());
    let reset = move |_| {
        widths.set(first_widths());
        sorting.set(vec![FIRST_SORT]);
    };
    rsx! {
        section { aria_label: "Orders", class: cn(&[GRID_CARD, "max-w-4xl"]),
            div { class: TOOLBAR,
                h3 { class: "text-sm font-medium", "Orders" }
                p { role: "status", class: HINT, {sorting_text_of(&sorting.read())} }
                Button {
                    variant: ButtonVariant::Ghost,
                    size: ButtonSize::Sm,
                    class: "ml-auto",
                    disabled: is_first,
                    onclick: reset,
                    RotateCcwIcon {}
                    "Reset layout"
                }
            }
            div { class: "hairline-t border-border overflow-x-auto",
                table {
                    class: "table-fixed border-separate border-spacing-0",
                    style: table_style_of(&widths.read()),
                    thead {
                        tr { {COLUMNS.into_iter().enumerate().map(|(index, column)| head_view(index, column, widths, sorting))} }
                    }
                    tbody { class: "[&>tr:last-child>td]:border-b-0", {orders.into_iter().map(row_view)} }
                }
            }
            p { class: cn(&[HINT, "hairline-t border-border px-3 py-2"]),
                "Hold Shift to sort by a second column. Double click an edge to fit its content."
            }
        }
    }
}

/// The parts this component shares with others of its category.
pub mod parts;
