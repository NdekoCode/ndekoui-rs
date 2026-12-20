use dioxus::prelude::*;
use ndekoui_dioxus::cn;
use ndekoui_dioxus::dnd::{
    Activation, CollisionArgs, DndContext, DragEvent, Modifier, Sensors, SortTransition, Sortable,
    SortableContext, SortingStrategy, array_move, closest_center, sortable_keyboard_coordinates,
    use_sortable,
};
use ndekoui_dioxus::icons::GripVerticalIcon;
use ndekoui_dioxus::use_id;

use self::parts::accounts::{
    ACCOUNT_COLUMNS, ACCOUNTS, Account, AccountColumn, FIGURE_CELL, Sorting, currency,
    direction_of, next_sorting, sorted_accounts, status_text, status_variant_of,
};
use self::parts::sort_glyph::{SortDirection, SortGlyph, aria_sort_of};
use crate::components::badge::Badge;
use crate::components::button::{Button, ButtonSize, ButtonVariant};
use crate::components::table::{Table, TableBody, TableCell, TableHead, TableHeader, TableRow};

/// The table shows the first accounts of the list.
const ROW_COUNT: usize = 5;

/// TanStack's default column size, in pixels.
const COLUMN_SIZE: u32 = 150;

const TRAVEL: SortTransition = SortTransition {
    duration_ms: 200,
    easing: "cubic-bezier(0.23, 1, 0.32, 1)",
};

const SENSORS: Sensors = Sensors {
    mouse: Activation::Immediate,
    touch: Activation::Immediate,
    keyboard: Some(sortable_keyboard_coordinates),
};

const HEAD_CLASS: &str = "before:bg-border data-dragging:bg-card relative whitespace-nowrap transition-[background-color] before:absolute before:inset-y-2 before:start-0 before:w-(--hairline) first:before:hidden data-dragging:shadow-[0_4px_12px_rgb(0_0_0/0.08)]";

const HEAD_LAYOUT: &str = "flex items-center gap-0.5";

const GRIP_BUTTON: &str = "text-muted-foreground hover:text-foreground -ms-2 cursor-grab in-data-dragging:cursor-grabbing";

const SORT_BUTTON: &str = "text-muted-foreground hover:text-foreground gap-1.5 px-1.5";

const CELL_CLASS: &str = "data-dragging:bg-card truncate";

/// The column's id, which the drag and drop knows it by.
fn id_of(column: AccountColumn) -> &'static str {
    match column {
        AccountColumn::Name => "name",
        AccountColumn::Email => "email",
        AccountColumn::Location => "location",
        AccountColumn::Status => "status",
        AccountColumn::Balance => "balance",
    }
}

fn ids_of(order: &[AccountColumn]) -> Vec<String> {
    let ids = order.iter().map(|column| id_of(*column).to_string());
    ids.collect()
}

fn index_of(order: &[AccountColumn], id: &str) -> Option<usize> {
    let mut columns = order.iter();
    columns.position(|column| id_of(*column) == id)
}

fn align_class_of(column: AccountColumn) -> &'static str {
    if column.is_figure() {
        return FIGURE_CELL;
    }
    ""
}

fn head_layout_of(column: AccountColumn) -> &'static str {
    if column.is_figure() {
        return "justify-between";
    }
    ""
}

fn sort_button_order_of(column: AccountColumn) -> &'static str {
    if column.is_figure() {
        return "flex-row-reverse";
    }
    ""
}

/// The direction TanStack sorts a column in first: text from A, figures
/// from the largest.
fn first_direction_of(column: AccountColumn) -> SortDirection {
    if column.is_figure() {
        return SortDirection::Descending;
    }
    SortDirection::Ascending
}

fn direction_in(sorting: Option<Sorting>, column: AccountColumn) -> Option<SortDirection> {
    let sorting = sorting?;
    direction_of(sorting, column)
}

/// The sorting after a click on `column`'s head. Nothing is sorted at
/// first, and a sorted column never goes back to unsorted.
fn next_sorting_of(current: Option<Sorting>, column: AccountColumn) -> Sorting {
    let Some(current) = current else {
        let direction = first_direction_of(column);
        return Sorting { column, direction };
    };
    next_sorting(current, column)
}

/// The rows in `sorting`'s order, or in the list's order when nothing is
/// sorted.
fn rows_of(sorting: Option<Sorting>) -> Vec<&'static Account> {
    let first_accounts = &ACCOUNTS[..ROW_COUNT];
    let accounts: Vec<&'static Account> = first_accounts.iter().collect();
    let Some(sorting) = sorting else {
        return accounts;
    };
    sorted_accounts(&accounts, sorting)
}

fn dragging_attribute_of(is_dragging: bool) -> Option<&'static str> {
    if is_dragging {
        return Some("");
    }
    None
}

fn layer_of(is_dragging: bool) -> u8 {
    if is_dragging {
        return 1;
    }
    0
}

/// The style of a sortable head or cell, in React's order; the values
/// React leaves undefined are left out.
fn sortable_style_of(sortable: Sortable) -> String {
    let mut style = String::from("position:relative");
    if let Some(transform) = sortable.transform() {
        let part = format!(";transform:{transform}");
        style.push_str(&part);
    }
    if let Some(transition) = sortable.transition() {
        let part = format!(";transition:{transition}");
        style.push_str(&part);
    }
    let is_dragging = sortable.is_dragging();
    let layer = layer_of(is_dragging);
    let part = format!(";width:{COLUMN_SIZE}px;z-index:{layer}");
    style.push_str(&part);
    style
}

fn cell_of(account: &'static Account, column: AccountColumn) -> Element {
    match column {
        AccountColumn::Name => rsx! {
            span { class: "font-medium", "{account.name}" }
        },
        AccountColumn::Email => rsx! {
            span { class: "text-muted-foreground", "{account.email}" }
        },
        AccountColumn::Location => rsx! { "{account.location}" },
        AccountColumn::Status => {
            let variant = status_variant_of(account.status);
            let text = status_text(account.status);
            rsx! {
                Badge { variant, "{text}" }
            }
        }
        AccountColumn::Balance => {
            let balance = f64::from(account.balance);
            let text = currency(balance);
            rsx! { "{text}" }
        }
    }
}

/// A column head: a grip that drags the column and a button that sorts by
/// it.
#[component]
fn DraggableHead(column: AccountColumn, mut sorting: Signal<Option<Sorting>>) -> Element {
    let id = id_of(column);
    let sortable = use_sortable(id.to_string(), Some(TRAVEL));
    let direction = direction_in(sorting(), column);
    let label = column.label();
    let grip_label = format!("Reorder the {label} column");
    let head_layout = cn(&[HEAD_LAYOUT, head_layout_of(column)]);
    let sort_class = cn(&[SORT_BUTTON, sort_button_order_of(column)]);
    let style = sortable_style_of(sortable);
    let is_dragging = sortable.is_dragging();
    let dragging = dragging_attribute_of(is_dragging);
    let toggle_sorting = move |_| {
        let current = sorting();
        let next = next_sorting_of(current, column);
        sorting.set(Some(next));
    };
    rsx! {
        TableHead {
            "data-ndekoui-dnd": sortable.mark(),
            style,
            "aria-sort": aria_sort_of(direction),
            "data-dragging": dragging,
            class: HEAD_CLASS,
            div { class: head_layout,
                Button {
                    variant: ButtonVariant::Ghost,
                    size: ButtonSize::IconSm,
                    class: GRIP_BUTTON,
                    role: "button",
                    tabindex: 0,
                    "aria-disabled": "false",
                    "aria-pressed": sortable.aria_pressed(),
                    "aria-roledescription": "sortable",
                    "aria-describedby": sortable.described_by(),
                    "data-ndekoui-dnd-handle": sortable.handle_mark(),
                    "aria-label": grip_label,
                    GripVerticalIcon {}
                }
                Button {
                    variant: ButtonVariant::Ghost,
                    size: ButtonSize::Sm,
                    onclick: toggle_sorting,
                    class: sort_class,
                    "{label}"
                    SortGlyph { direction }
                }
            }
        }
    }
}

/// A cell that follows its column while the column is dragged.
#[component]
fn DragAlongCell(account: &'static Account, column: AccountColumn) -> Element {
    let id = id_of(column);
    let sortable = use_sortable(id.to_string(), Some(TRAVEL));
    let cell_class = cn(&[CELL_CLASS, align_class_of(column)]);
    let style = sortable_style_of(sortable);
    let is_dragging = sortable.is_dragging();
    let dragging = dragging_attribute_of(is_dragging);
    rsx! {
        TableCell {
            "data-ndekoui-dnd": sortable.mark(),
            style,
            "data-dragging": dragging,
            class: cell_class,
            {cell_of(account, column)}
        }
    }
}

/// Accounts whose columns reorder by dragging their grip, with the mouse,
/// a finger or the keyboard, and sort with a click on their head.
#[component]
pub fn Table16() -> Element {
    let dnd_id = use_id();
    let sorting = use_signal(|| None::<Sorting>);
    let mut order = use_signal(|| ACCOUNT_COLUMNS.to_vec());
    let columns = order();
    let column_ids = ids_of(&columns);
    let rows = rows_of(sorting());
    let move_column = move |event: DragEvent| {
        let Some(over) = event.over else {
            return;
        };
        if event.active == over.id {
            return;
        }
        let current = order();
        let Some(from) = index_of(&current, &event.active) else {
            return;
        };
        let Some(to) = index_of(&current, &over.id) else {
            return;
        };
        let moved = array_move(&current, from, to);
        order.set(moved);
    };
    rsx! {
        div { class: "w-full",
            DndContext {
                id: dnd_id,
                sensors: SENSORS,
                collision: move |args: CollisionArgs| closest_center(&args),
                modifier: Modifier::RestrictToHorizontalAxis,
                on_drag_end: move_column,
                Table {
                    TableHeader {
                        TableRow { class: "hover:bg-transparent",
                            SortableContext {
                                items: column_ids.clone(),
                                strategy: SortingStrategy::HorizontalList,
                                for column in columns.iter().copied() {
                                    DraggableHead {
                                        key: "{id_of(column)}",
                                        column,
                                        sorting,
                                    }
                                }
                            }
                        }
                    }
                    TableBody {
                        for account in rows {
                            TableRow { key: "{account.id}",
                                SortableContext {
                                    items: column_ids.clone(),
                                    strategy: SortingStrategy::HorizontalList,
                                    for column in columns.iter().copied() {
                                        DragAlongCell {
                                            key: "{id_of(column)}",
                                            account,
                                            column,
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }
    }
}

/// The parts this component shares with others of its category.
pub mod parts;
