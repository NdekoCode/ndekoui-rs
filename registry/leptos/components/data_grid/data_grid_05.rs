use leptos::ev;
use leptos::prelude::*;
use ndekoui_leptos::cn;
use ndekoui_leptos::icons::ChevronRightIcon;

use crate::components::lib::words::count_of;
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::segments::{Segment, Segments};

use super::parts::cells::{CELL, GRID_CARD, HEAD, ROW, TOOLBAR, cell_view};
use super::parts::orders::{Column, ORDERS, Order, amount_text, text_of, total_of};

const GROUPINGS: [Column; 3] = [Column::Status, Column::Region, Column::Owner];

const GROUP_ROW: &str =
    "bg-foreground/[0.025] hover:bg-foreground/[0.045] transition-colors duration-150";

const GROUP_CELL: &str = "hairline-b border-border h-10 px-3 text-[13px]";

const FOLD: &str = "focus-visible:ring-ring/40 flex w-full cursor-pointer items-center gap-2 rounded-md text-left outline-none focus-visible:ring-[3px] [&_svg]:size-4";

const CHEVRON: &str = "text-muted-foreground transition-transform duration-200 ease-(--ease-out-strong) motion-reduce:transition-none in-aria-expanded:rotate-90";

const SHARE: &str = "bg-primary block h-1 origin-left rounded-full transition-transform duration-200 motion-reduce:transition-none";

const TOTAL_CELL: &str = "h-11 px-3 text-[13px] font-semibold";

#[derive(Clone, Debug, PartialEq)]
struct Group {
    name: String,
    orders: Vec<Order>,
}

fn grouping_of(value: &str) -> Column {
    let found = GROUPINGS.into_iter().find(|column| column.label() == value);
    found.unwrap_or(Column::Status)
}

fn grouping_segments() -> Vec<Segment> {
    let segments = GROUPINGS
        .into_iter()
        .map(|column| Segment::new(column.label(), column.label()));
    segments.collect()
}

fn groups_by(column: Column) -> Vec<Group> {
    let mut groups: Vec<Group> = Vec::new();
    for order in ORDERS {
        let name = text_of(&order, column);
        let known = groups.iter_mut().find(|group| group.name == name);
        match known {
            Some(group) => group.orders.push(order),
            None => groups.push(Group {
                name,
                orders: vec![order],
            }),
        }
    }
    groups.sort_by_key(|group| std::cmp::Reverse(total_of(&group.orders)));
    groups
}

fn shown_columns(grouping: Column) -> Vec<Column> {
    let columns = [
        Column::Customer,
        Column::Region,
        Column::Status,
        Column::Owner,
        Column::Amount,
    ];
    columns
        .into_iter()
        .filter(|column| *column != grouping)
        .collect()
}

fn toggled(closed: &[String], name: &str) -> Vec<String> {
    let mut next = closed.to_vec();
    if closed.iter().any(|kept| kept == name) {
        next.retain(|kept| kept != name);
        return next;
    }
    next.push(name.to_string());
    next
}

fn closed_after_all(closed: &[String], grouping: Column) -> Vec<String> {
    if !closed.is_empty() {
        return Vec::new();
    }
    let groups = groups_by(grouping).into_iter();
    groups.map(|group| group.name).collect()
}

fn fold_label_of(has_closed: bool) -> &'static str {
    if has_closed {
        return "Open every group";
    }
    "Close every group"
}

fn share_style_of(orders: &[Order]) -> String {
    let part = f64::from(total_of(orders));
    let whole = f64::from(total_of(&ORDERS));
    let share = part / whole;
    format!("transform:scaleX({share:.3})")
}

fn share_text_of(orders: &[Order]) -> String {
    let part = f64::from(total_of(orders));
    let whole = f64::from(total_of(&ORDERS));
    let percent = (part / whole * 100.0).round();
    format!("{percent}% of the total")
}

fn group_head(group: &Group, closed: RwSignal<Vec<String>>) -> impl IntoView + use<> {
    let name = StoredValue::new(group.name.clone());
    let is_open = move || {
        let name = name.get_value();
        closed.with(|closed| !closed.contains(&name))
    };
    let toggle = move |_: ev::MouseEvent| {
        let name = name.get_value();
        closed.update(|closed| *closed = toggled(closed, &name));
    };
    view! {
        <tr class=GROUP_ROW>
            <th scope="rowgroup" colspan="2" class=cn(&[GROUP_CELL, "text-left font-medium"])>
                <button
                    type="button"
                    aria-expanded=move || is_open().to_string()
                    class=FOLD
                    on:click=toggle
                >
                    <ChevronRightIcon class=CHEVRON />
                    <span class="truncate">{name.get_value()}</span>
                    <span class="text-muted-foreground shrink-0 text-xs font-normal tabular-nums">
                        {count_of(group.orders.len(), "order", None)}
                    </span>
                </button>
            </th>
            <td class=GROUP_CELL>
                <span
                    role="img"
                    aria-label=share_text_of(&group.orders)
                    class="bg-foreground/[0.06] block w-full max-w-28 overflow-hidden rounded-full"
                >
                    <span class=SHARE style=share_style_of(&group.orders)></span>
                </span>
            </td>
            <td class=cn(
                &[GROUP_CELL, "text-right font-medium tabular-nums"],
            )>{amount_text(total_of(&group.orders))}</td>
        </tr>
    }
}

fn order_row(order: Order, columns: &[Column]) -> impl IntoView + use<> {
    let cells = columns.iter().copied().map(|column| {
        let classes = cn(&[CELL, "first:pl-9", column.align_class()]);
        view! { <td class=classes>{cell_view(order, column)}</td> }
    });
    view! { <tr class=ROW>{cells.collect_view()}</tr> }
}

fn group_view(group: Group, columns: Vec<Column>, closed: RwSignal<Vec<String>>) -> impl IntoView {
    let head = group_head(&group, closed);
    let group = StoredValue::new(group);
    let columns = StoredValue::new(columns);
    let is_open = Memo::new(move |_| {
        let name = group.with_value(|group| group.name.clone());
        closed.with(|closed| !closed.contains(&name))
    });
    let rows = move || {
        let columns = columns.get_value();
        let orders = group.with_value(|group| group.orders.clone()).into_iter();
        orders
            .map(|order| order_row(order, &columns))
            .collect_view()
    };
    view! {
        <tbody>
            {head}
            <Show when=move || is_open.get()>{rows()}</Show>
        </tbody>
    }
}

#[component]
pub fn DataGrid05() -> impl IntoView {
    let grouping = RwSignal::new(Column::Status);
    let closed = RwSignal::new(vec!["Draft".to_string()]);
    let choose = move |value: String| {
        closed.set(Vec::new());
        grouping.set(grouping_of(&value));
    };
    let fold_all = move |_: ev::MouseEvent| {
        let grouping = grouping.get_untracked();
        closed.update(|closed| *closed = closed_after_all(closed, grouping));
    };
    let fold_label = move || fold_label_of(closed.with(|closed| !closed.is_empty()));
    let heads = move || {
        let columns = shown_columns(grouping.get()).into_iter();
        let heads = columns.map(|column| {
            let classes = cn(&[HEAD, column.align_class()]);
            view! { <th scope="col" class=classes>{column.label()}</th> }
        });
        heads.collect_view()
    };
    let groups = move || {
        let grouping = grouping.get();
        let columns = shown_columns(grouping);
        let groups = groups_by(grouping).into_iter();
        groups
            .map(|group| group_view(group, columns.clone(), closed))
            .collect_view()
    };
    view! {
        <section aria-label="Orders by group" class=cn(&[GRID_CARD, "max-w-3xl"])>
            <div class=TOOLBAR>
                <Segments
                    label="Group orders by"
                    value=Signal::derive(move || grouping.get().label().to_string())
                    segments=grouping_segments()
                    on_value_change=choose
                />
                <Button
                    variant=ButtonVariant::Ghost
                    size=ButtonSize::Sm
                    class="ml-auto"
                    on_click=fold_all
                >
                    {fold_label}
                </Button>
            </div>
            <div role="group" tabindex="0" aria-label="Orders" class="hairline-t border-border overflow-x-auto focus-visible:ring-ring/25 outline-none focus-visible:ring-[3px] focus-visible:ring-inset">
                <table class="w-full min-w-2xl table-fixed border-separate border-spacing-0">
                    <thead>
                        <tr>{heads}</tr>
                    </thead>
                    {groups}
                    <tfoot>
                        <tr>
                            <th scope="row" colspan="3" class=cn(&[TOTAL_CELL, "text-left"])>
                                {format!("Total of {} orders", ORDERS.len())}
                            </th>
                            <td class=cn(
                                &[TOTAL_CELL, "text-right tabular-nums"],
                            )>{amount_text(total_of(&ORDERS))}</td>
                        </tr>
                    </tfoot>
                </table>
            </div>
        </section>
    }
}
