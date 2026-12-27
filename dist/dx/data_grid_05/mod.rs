use dioxus::prelude::*;
use ndekoui_dioxus::cn;
use ndekoui_dioxus::icons::ChevronRightIcon;

use crate::components::words::count_of;
use crate::components::button::{Button, ButtonSize, ButtonVariant};
use crate::components::segments::{Segment, Segments};

use self::parts::cells::{CELL, GRID_CARD, HEAD, ROW, TOOLBAR, cell_view};
use self::parts::orders::{Column, ORDERS, Order, amount_text, text_of, total_of};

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

fn group_head(group: &Group, is_open: bool, mut closed: Signal<Vec<String>>) -> Element {
    let name = group.name.clone();
    let toggle = move |_| {
        let next = toggled(&closed.peek(), &name);
        closed.set(next);
    };
    rsx! {
        tr { class: GROUP_ROW,
            th { scope: "rowgroup", colspan: "2", class: cn(&[GROUP_CELL, "text-left font-medium"]),
                button {
                    r#type: "button",
                    aria_expanded: "{is_open}",
                    class: FOLD,
                    onclick: toggle,
                    ChevronRightIcon { class: CHEVRON }
                    span { class: "truncate", "{group.name}" }
                    span { class: "text-muted-foreground shrink-0 text-xs font-normal tabular-nums", {count_of(group.orders.len(), "order", None)} }
                }
            }
            td { class: GROUP_CELL,
                span { role: "img", aria_label: share_text_of(&group.orders), class: "bg-foreground/[0.06] block w-full max-w-28 overflow-hidden rounded-full",
                    span { class: SHARE, style: share_style_of(&group.orders) }
                }
            }
            td { class: cn(&[GROUP_CELL, "text-right font-medium tabular-nums"]), {amount_text(total_of(&group.orders))} }
        }
    }
}

fn order_row(order: Order, columns: &[Column]) -> Element {
    rsx! {
        tr { key: "{order.id}", class: ROW,
            for column in columns.iter().copied() {
                td {
                    key: "{column.label()}",
                    class: cn(&[CELL, "first:pl-9", column.align_class()]),
                    {cell_view(order, column)}
                }
            }
        }
    }
}

fn group_view(group: Group, columns: &[Column], closed: Signal<Vec<String>>) -> Element {
    let is_open = !closed.read().contains(&group.name);
    rsx! {
        tbody { key: "{group.name}",
            {group_head(&group, is_open, closed)}
            if is_open {
                {group.orders.iter().map(|order| order_row(*order, columns))}
            }
        }
    }
}

#[component]
pub fn DataGrid05() -> Element {
    let mut grouping = use_signal(|| Column::Status);
    let mut closed = use_signal(|| vec!["Draft".to_string()]);
    let columns = shown_columns(grouping());
    let has_closed = !closed.read().is_empty();
    let choose = move |value: String| {
        grouping.set(grouping_of(&value));
        closed.set(Vec::new());
    };
    let fold_all = move |_| {
        let next = closed_after_all(&closed.peek(), grouping());
        closed.set(next);
    };
    rsx! {
        section { aria_label: "Orders by group", class: cn(&[GRID_CARD, "max-w-3xl"]),
            div { class: TOOLBAR,
                Segments {
                    label: "Group orders by",
                    value: grouping().label(),
                    segments: grouping_segments(),
                    on_value_change: choose,
                }
                Button {
                    variant: ButtonVariant::Ghost,
                    size: ButtonSize::Sm,
                    class: "ml-auto",
                    onclick: fold_all,
                    {fold_label_of(has_closed)}
                }
            }
            div { role: "group", tabindex: "0", aria_label: "Orders", class: "hairline-t border-border overflow-x-auto focus-visible:ring-ring/25 outline-none focus-visible:ring-[3px] focus-visible:ring-inset",
                table { class: "w-full min-w-2xl table-fixed border-separate border-spacing-0",
                    thead {
                        tr {
                            for column in columns.iter().copied() {
                                th { key: "{column.label()}", scope: "col", class: cn(&[HEAD, column.align_class()]), "{column.label()}" }
                            }
                        }
                    }
                    {groups_by(grouping()).into_iter().map(|group| group_view(group, &columns, closed))}
                    tfoot {
                        tr {
                            th { scope: "row", colspan: "3", class: cn(&[TOTAL_CELL, "text-left"]), "Total of {ORDERS.len()} orders" }
                            td { class: cn(&[TOTAL_CELL, "text-right tabular-nums"]), {amount_text(total_of(&ORDERS))} }
                        }
                    }
                }
            }
        }
    }
}

/// The parts this component shares with others of its category.
pub mod parts;
