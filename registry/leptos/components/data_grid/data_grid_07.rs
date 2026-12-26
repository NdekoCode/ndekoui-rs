use leptos::ev;
use leptos::prelude::*;
use ndekoui_leptos::cn;
use ndekoui_leptos::icons::{ListFilterIcon, PlusIcon, XIcon};

use crate::components::lib::words::count_of;
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant, button_variants};
use crate::components::ui::dropdown_menu::{
    DropdownMenu, DropdownMenuCheckboxItem, DropdownMenuContent, DropdownMenuItem,
    DropdownMenuTrigger,
};
use crate::components::ui::empty_state::EmptyState;

use super::parts::cells::{CELL, GRID_CARD, HEAD, HINT, ROW, TOOLBAR, cell_view};
use super::parts::orders::{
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

fn has_value(filters: &[Filter], column: Column, value: &str) -> bool {
    let found = filters.iter().find(|filter| filter.column == column);
    found.is_some_and(|filter| filter.values.contains(&value))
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

#[component]
fn Chip(column: Column, filters: RwSignal<Vec<Filter>>) -> impl IntoView {
    let label = column.label();
    let filter = Memo::new(move |previous: Option<&Filter>| {
        let found = filters.with(|filters| {
            let mut candidates = filters.iter();
            candidates.find(|filter| filter.column == column).cloned()
        });
        let held = found.or_else(|| previous.cloned());
        held.unwrap_or(Filter {
            column,
            is_excluding: false,
            values: Vec::new(),
        })
    });
    let verb = move || filter.with(verb_of);
    let items = move || {
        let items = options_of(column).into_iter().map(move |value| {
            let is_checked =
                Signal::derive(move || filters.with(|filters| has_value(filters, column, value)));
            let toggle =
                move |_: bool| filters.update(|filters| toggle_value(filters, column, value));
            view! {
                <DropdownMenuCheckboxItem checked=is_checked on_checked_change=toggle>
                    {value}
                </DropdownMenuCheckboxItem>
            }
        });
        items.collect_view()
    };
    let remove_class = cn(&[
        CHIP_PART,
        "text-muted-foreground hover:text-foreground pr-2.5 pl-1.5 [&_svg]:size-3",
    ]);
    view! {
        <li class=CHIP>
            <span class="text-muted-foreground flex items-center pl-3 pr-1">{label}</span>
            <button
                type="button"
                aria-label=move || format!("{label} {}, switch", verb())
                class=cn(&[CHIP_PART, "text-muted-foreground px-1.5"])
                on:click=move |_| filters.update(|filters| flip_filter(filters, column))
            >
                {verb}
            </button>
            <DropdownMenu>
                <DropdownMenuTrigger
                    class=cn(&[CHIP_PART, "font-medium"])
                    attr:aria-label=format!("Values for {label}")
                >
                    <span class="truncate">{move || filter.with(values_text_of)}</span>
                </DropdownMenuTrigger>
                <DropdownMenuContent>{items()}</DropdownMenuContent>
            </DropdownMenu>
            <button
                type="button"
                aria-label=format!("Remove the {label} filter")
                class=remove_class
                on:click=move |_| filters.update(|filters| drop_filter(filters, column))
            >
                <XIcon />
            </button>
        </li>
    }
}

fn order_row(order: Order) -> impl IntoView {
    let cells = COLUMNS.into_iter().map(move |column| {
        let classes = cn(&[CELL, column.align_class()]);
        view! { <td class=classes>{cell_view(order, column)}</td> }
    });
    view! { <tr class=ROW>{cells.collect_view()}</tr> }
}

#[component]
pub fn DataGrid07() -> impl IntoView {
    let filters = RwSignal::new(first_filters());
    let orders = Memo::new(move |_| filters.with(|filters| kept_orders(filters)));
    let unused = Memo::new(move |_| filters.with(|filters| unused_fields(filters)));
    let columns = Memo::new(move |_| {
        filters.with(|filters| {
            let columns = filters.iter().map(|filter| filter.column);
            columns.collect::<Vec<Column>>()
        })
    });
    let has_filters = move || columns.with(|columns| !columns.is_empty());
    let clear = move |_: ev::MouseEvent| filters.set(Vec::new());
    let add_items = move || {
        let items = unused.get().into_iter().map(move |column| {
            let add =
                move |_: ev::MouseEvent| filters.update(|filters| add_filter(filters, column));
            view! { <DropdownMenuItem on_click=add>{column.label()}</DropdownMenuItem> }
        });
        items.collect_view()
    };
    let heads = COLUMNS.into_iter().map(|column| {
        let classes = cn(&[HEAD, column.align_class()]);
        view! { <th scope="col" class=classes>{column.label()}</th> }
    });
    view! {
        <section aria-label="Orders with filters" class=cn(&[GRID_CARD, "max-w-4xl"])>
            <div class=TOOLBAR>
                <Show when=has_filters>
                    <ul aria-label="Filters" class="contents">
                        <For each=move || columns.get() key=|column| *column let:column>
                            <Chip column=column filters=filters />
                        </For>
                    </ul>
                </Show>
                <Show when=move || unused.with(|unused| !unused.is_empty())>
                    <DropdownMenu>
                        <DropdownMenuTrigger class=button_variants(
                            ButtonVariant::Ghost,
                            ButtonSize::Sm,
                        )>
                            <PlusIcon />
                            "Add filter"
                        </DropdownMenuTrigger>
                        <DropdownMenuContent>{add_items}</DropdownMenuContent>
                    </DropdownMenu>
                </Show>
                <div class="ml-auto flex items-center gap-1">
                    <p role="status" class=cn(&[HINT, "tabular-nums"])>
                        {move || orders.with(|orders| result_text_of(orders))}
                    </p>
                    <Show when=has_filters>
                        <Button variant=ButtonVariant::Ghost size=ButtonSize::Sm on_click=clear>
                            "Clear all"
                        </Button>
                    </Show>
                </div>
            </div>
            <div role="group" tabindex="0" aria-label="Orders" class="hairline-t border-border min-h-80 overflow-x-auto focus-visible:ring-ring/25 outline-none focus-visible:ring-[3px] focus-visible:ring-inset">
                <table class="w-full min-w-2xl border-separate border-spacing-0">
                    <thead>
                        <tr>{heads.collect_view()}</tr>
                    </thead>
                    <tbody>
                        <For each=move || orders.get() key=|order| order.id let:order>
                            {order_row(order)}
                        </For>
                    </tbody>
                </table>
                <Show when=move || orders.with(Vec::is_empty)>
                    <EmptyState
                        title="No order matches"
                        description="Loosen one of the filters above, or start again without any."
                        icon=|| view! { <ListFilterIcon /> }
                    >
                        <Button variant=ButtonVariant::Outline on_click=clear>
                            "Clear filters"
                        </Button>
                    </EmptyState>
                </Show>
            </div>
        </section>
    }
}
