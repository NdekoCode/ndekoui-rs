use dioxus::prelude::*;
use ndekoui_dioxus::cn;
use ndekoui_dioxus::icons::{ListFilterIcon, PlusIcon, XIcon};

use crate::components::words::count_of;
use crate::components::button::{Button, ButtonSize, ButtonVariant, button_variants};
use crate::components::dropdown_menu::{
    DropdownMenu, DropdownMenuCheckboxItem, DropdownMenuContent, DropdownMenuItem,
    DropdownMenuTrigger,
};
use crate::components::empty_state::EmptyState;

use self::parts::cells::{CELL, GRID_CARD, HEAD, HINT, ROW, TOOLBAR, cell_view};
use self::parts::orders::{
    COLUMNS, Column, ORDERS, OWNERS, Order, REGIONS, STATUSES, amount_text, text_of, total_of,
};

const FIELDS: [Column; 4] = [
    Column::Status,
    Column::Region,
    Column::Owner,
    Column::Amount,
];

const BANDS: [&str; 3] = ["Under $2,000", "$2,000 to $5,000", "Over $5,000"];

const CHIP: &str = "hairline-ring ring-border bg-card flex h-7 max-w-full items-stretch overflow-hidden rounded-full text-xs shadow-[0_1px_2px_rgb(0_0_0/0.04)] transition-[opacity,scale] duration-200 ease-(--ease-out-strong) starting:scale-95 starting:opacity-0";

const CHIP_PART: &str = "hover:bg-foreground/5 focus-visible:bg-foreground/10 flex min-w-0 cursor-pointer items-center px-2 outline-none transition-colors duration-150";

#[derive(Clone, Debug, PartialEq)]
struct Filter {
    column: Column,
    is_excluding: bool,
    values: Vec<&'static str>,
}

fn first_filters() -> Vec<Filter> {
    vec![Filter {
        column: Column::Status,
        is_excluding: false,
        values: vec!["Packed", "Shipped"],
    }]
}

fn options_of(column: Column) -> Vec<&'static str> {
    match column {
        Column::Status => STATUSES.into_iter().map(|status| status.label()).collect(),
        Column::Region => REGIONS.to_vec(),
        Column::Owner => OWNERS.to_vec(),
        _ => BANDS.to_vec(),
    }
}

fn band_of(amount: u32) -> &'static str {
    match amount {
        0..2000 => BANDS[0],
        2000..=5000 => BANDS[1],
        _ => BANDS[2],
    }
}

fn value_of(order: &Order, column: Column) -> String {
    if column == Column::Amount {
        return band_of(order.amount).to_string();
    }
    text_of(order, column)
}

fn keeps(filter: &Filter, order: &Order) -> bool {
    if filter.values.is_empty() {
        return true;
    }
    let value = value_of(order, filter.column);
    let is_among = filter.values.iter().any(|wanted| *wanted == value);
    is_among != filter.is_excluding
}

fn kept_orders(filters: &[Filter]) -> Vec<Order> {
    let kept = ORDERS
        .into_iter()
        .filter(|order| filters.iter().all(|filter| keeps(filter, order)));
    kept.collect()
}

fn unused_fields(filters: &[Filter]) -> Vec<Column> {
    let used: Vec<Column> = filters.iter().map(|filter| filter.column).collect();
    let unused = FIELDS.into_iter().filter(|column| !used.contains(column));
    unused.collect()
}

fn find_filter(filters: &mut [Filter], column: Column) -> Option<&mut Filter> {
    filters.iter_mut().find(|filter| filter.column == column)
}

fn add_filter(filters: &mut Vec<Filter>, column: Column) {
    filters.push(Filter {
        column,
        is_excluding: false,
        values: vec![options_of(column)[0]],
    });
}

fn flip_filter(filters: &mut [Filter], column: Column) {
    if let Some(filter) = find_filter(filters, column) {
        filter.is_excluding = !filter.is_excluding;
    }
}

fn toggle_value(filters: &mut [Filter], column: Column, value: &'static str) {
    let Some(filter) = find_filter(filters, column) else {
        return;
    };
    if filter.values.contains(&value) {
        filter.values.retain(|kept| *kept != value);
        return;
    }
    filter.values.push(value);
}

fn drop_filter(filters: &mut Vec<Filter>, column: Column) {
    filters.retain(|filter| filter.column != column);
}

fn verb_of(filter: &Filter) -> &'static str {
    if filter.is_excluding {
        return "is not";
    }
    "is"
}

fn values_text_of(filter: &Filter) -> String {
    match filter.values.as_slice() {
        [] => "any".to_string(),
        [only] => (*only).to_string(),
        [first, second] => format!("{first} or {second}"),
        [first, rest @ ..] => format!("{first} and {} more", rest.len()),
    }
}

fn result_text_of(orders: &[Order]) -> String {
    let count = count_of(orders.len(), "order", None);
    let total = amount_text(total_of(orders));
    format!("{count}, {total}")
}

fn chip_view(filter: Filter, mut filters: Signal<Vec<Filter>>) -> Element {
    let column = filter.column;
    let label = column.label();
    rsx! {
        li { key: "{label}", class: CHIP,
            span { class: "text-muted-foreground flex items-center pl-3 pr-1", "{label}" }
            button {
                r#type: "button",
                aria_label: "{label} {verb_of(&filter)}, switch",
                class: cn(&[CHIP_PART, "text-muted-foreground px-1.5"]),
                onclick: move |_| flip_filter(&mut filters.write(), column),
                {verb_of(&filter)}
            }
            DropdownMenu {
                DropdownMenuTrigger { class: cn(&[CHIP_PART, "font-medium"]), aria_label: "Values for {label}",
                    span { class: "truncate", {values_text_of(&filter)} }
                }
                DropdownMenuContent {
                    for value in options_of(column) {
                        DropdownMenuCheckboxItem {
                            key: "{value}",
                            checked: filter.values.contains(&value),
                            on_checked_change: move |_| toggle_value(&mut filters.write(), column, value),
                            "{value}"
                        }
                    }
                }
            }
            button {
                r#type: "button",
                aria_label: "Remove the {label} filter",
                class: cn(&[CHIP_PART, "text-muted-foreground hover:text-foreground pr-2.5 pl-1.5 [&_svg]:size-3"]),
                onclick: move |_| drop_filter(&mut filters.write(), column),
                XIcon {}
            }
        }
    }
}

fn order_row(order: Order) -> Element {
    rsx! {
        tr { key: "{order.id}", class: ROW,
            for column in COLUMNS {
                td { key: "{column.label()}", class: cn(&[CELL, column.align_class()]), {cell_view(order, column)} }
            }
        }
    }
}

#[component]
pub fn DataGrid07() -> Element {
    let mut filters = use_signal(first_filters);
    let orders = kept_orders(&filters.read());
    let unused = unused_fields(&filters.read());
    let has_filters = !filters.read().is_empty();
    rsx! {
        section { aria_label: "Orders with filters", class: cn(&[GRID_CARD, "max-w-4xl"]),
            div { class: TOOLBAR,
                if has_filters {
                    ul { aria_label: "Filters", class: "contents",
                        {filters().into_iter().map(|filter| chip_view(filter, filters))}
                    }
                }
                if !unused.is_empty() {
                    DropdownMenu {
                        DropdownMenuTrigger { class: button_variants(ButtonVariant::Ghost, ButtonSize::Sm),
                            PlusIcon {}
                            "Add filter"
                        }
                        DropdownMenuContent {
                            for column in unused {
                                DropdownMenuItem {
                                    key: "{column.label()}",
                                    onclick: move |_| add_filter(&mut filters.write(), column),
                                    "{column.label()}"
                                }
                            }
                        }
                    }
                }
                div { class: "ml-auto flex items-center gap-1",
                    p { role: "status", class: cn(&[HINT, "tabular-nums"]), {result_text_of(&orders)} }
                    if has_filters {
                        Button {
                            variant: ButtonVariant::Ghost,
                            size: ButtonSize::Sm,
                            onclick: move |_| filters.set(Vec::new()),
                            "Clear all"
                        }
                    }
                }
            }
            div { role: "group", tabindex: "0", aria_label: "Orders", class: "hairline-t border-border min-h-80 overflow-x-auto focus-visible:ring-ring/25 outline-none focus-visible:ring-[3px] focus-visible:ring-inset",
                table { class: "w-full min-w-2xl border-separate border-spacing-0",
                    thead {
                        tr {
                            for column in COLUMNS {
                                th { key: "{column.label()}", scope: "col", class: cn(&[HEAD, column.align_class()]), "{column.label()}" }
                            }
                        }
                    }
                    tbody { {orders.iter().map(|order| order_row(*order))} }
                }
                if orders.is_empty() {
                    EmptyState {
                        title: "No order matches",
                        description: "Loosen one of the filters above, or start again without any.",
                        icon: rsx! {
                            ListFilterIcon {}
                        },
                        Button { variant: ButtonVariant::Outline, onclick: move |_| filters.set(Vec::new()), "Clear filters" }
                    }
                }
            }
        }
    }
}

/// The parts this component shares with others of its category.
pub mod parts;
