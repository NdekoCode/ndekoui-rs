use leptos::prelude::*;
use ndekoui_leptos::cn;
use ndekoui_leptos::dnd::{
    Activation, CollisionArgs, DndContext, DragEvent, Modifier, Sensors, SortTransition, Sortable,
    SortableContext, SortingStrategy, array_move, closest_center, sortable_keyboard_coordinates,
    use_sortable,
};
use ndekoui_leptos::icons::GripVerticalIcon;
use ndekoui_leptos::use_id;

use crate::components::ui::badge::Badge;
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::table::{Table, TableBody, TableCell, TableHead, TableHeader, TableRow};

use super::parts::accounts::{
    ACCOUNT_COLUMNS, ACCOUNTS, Account, AccountColumn, FIGURE_CELL, Sorting, currency,
    direction_of, next_sorting, sorted_accounts, status_text, status_variant_of,
};
use super::parts::sort_glyph::{SortDirection, SortGlyph, aria_sort_of};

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

fn cell_of(account: &'static Account, column: AccountColumn) -> AnyView {
    match column {
        AccountColumn::Name => view! { <span class="font-medium">{account.name}</span> }.into_any(),
        AccountColumn::Email => {
            view! { <span class="text-muted-foreground">{account.email}</span> }.into_any()
        }
        AccountColumn::Location => account.location.into_any(),
        AccountColumn::Status => {
            let variant = status_variant_of(account.status);
            let text = status_text(account.status);
            view! { <Badge variant=variant>{text}</Badge> }.into_any()
        }
        AccountColumn::Balance => {
            let balance = f64::from(account.balance);
            let text = currency(balance);
            text.into_any()
        }
    }
}

/// A column head: a grip that drags the column and a button that sorts by
/// it.
#[component]
fn DraggableHead(column: AccountColumn, sorting: RwSignal<Option<Sorting>>) -> impl IntoView {
    let id = id_of(column);
    let sortable = use_sortable(id.to_string(), Some(TRAVEL));
    let direction = Signal::derive(move || direction_in(sorting.get(), column));
    let label = column.label();
    let grip_label = format!("Reorder the {label} column");
    let head_layout = cn(&[HEAD_LAYOUT, head_layout_of(column)]);
    let sort_class = cn(&[SORT_BUTTON, sort_button_order_of(column)]);
    let toggle_sorting = move |_| {
        let current = sorting.get_untracked();
        let next = next_sorting_of(current, column);
        sorting.set(Some(next));
    };
    view! {
        <TableHead
            attr:data-ndekoui-dnd=move || sortable.mark()
            attr:style=move || sortable_style_of(sortable)
            attr:aria-sort=move || aria_sort_of(direction.get())
            attr:data-dragging=move || dragging_attribute_of(sortable.is_dragging())
            class=HEAD_CLASS
        >
            <div class=head_layout>
                <Button
                    variant=ButtonVariant::Ghost
                    size=ButtonSize::IconSm
                    class=GRIP_BUTTON
                    role="button"
                    tabindex=0
                    attr:aria-disabled="false"
                    attr:aria-pressed=move || sortable.aria_pressed()
                    attr:aria-roledescription="sortable"
                    attr:aria-describedby=sortable.described_by()
                    attr:data-ndekoui-dnd-handle=move || sortable.handle_mark()
                    attr:aria-label=grip_label
                >
                    <GripVerticalIcon />
                </Button>
                <Button
                    variant=ButtonVariant::Ghost
                    size=ButtonSize::Sm
                    on_click=toggle_sorting
                    class=sort_class
                >
                    {label}
                    <SortGlyph direction=direction />
                </Button>
            </div>
        </TableHead>
    }
}

/// A cell that follows its column while the column is dragged.
#[component]
fn DragAlongCell(account: &'static Account, column: AccountColumn) -> impl IntoView {
    let id = id_of(column);
    let sortable = use_sortable(id.to_string(), Some(TRAVEL));
    let cell_class = cn(&[CELL_CLASS, align_class_of(column)]);
    view! {
        <TableCell
            attr:data-ndekoui-dnd=move || sortable.mark()
            attr:style=move || sortable_style_of(sortable)
            attr:data-dragging=move || dragging_attribute_of(sortable.is_dragging())
            class=cell_class
        >
            {cell_of(account, column)}
        </TableCell>
    }
}

/// Accounts whose columns reorder by dragging their grip, with the mouse,
/// a finger or the keyboard, and sort with a click on their head.
#[component]
pub fn Table16() -> impl IntoView {
    let dnd_id = use_id();
    let sorting = RwSignal::new(None::<Sorting>);
    let order = RwSignal::new(ACCOUNT_COLUMNS.to_vec());
    let column_ids = Signal::derive(move || order.with(|order| ids_of(order)));
    let rows = Memo::new(move |_| rows_of(sorting.get()));
    let collision = Callback::new(|args: CollisionArgs| closest_center(&args));
    let move_column = move |event: DragEvent| {
        let Some(over) = event.over else {
            return;
        };
        if event.active == over.id {
            return;
        }
        let current = order.get_untracked();
        let Some(from) = index_of(&current, &event.active) else {
            return;
        };
        let Some(to) = index_of(&current, &over.id) else {
            return;
        };
        let moved = array_move(&current, from, to);
        order.set(moved);
    };
    view! {
        <div class="w-full">
            <DndContext
                id=dnd_id
                sensors=SENSORS
                collision=collision
                modifier=Modifier::RestrictToHorizontalAxis
                on_drag_end=move_column
            >
                <Table>
                    <TableHeader>
                        <TableRow class="hover:bg-transparent">
                            <SortableContext
                                items=column_ids
                                strategy=SortingStrategy::HorizontalList
                            >
                                <For each=move || order.get() key=|column| id_of(*column) let:column>
                                    <DraggableHead column=column sorting=sorting />
                                </For>
                            </SortableContext>
                        </TableRow>
                    </TableHeader>
                    <TableBody>
                        <For each=move || rows.get() key=|account| account.id let:account>
                            <TableRow>
                                <SortableContext
                                    items=column_ids
                                    strategy=SortingStrategy::HorizontalList
                                >
                                    <For
                                        each=move || order.get()
                                        key=|column| id_of(*column)
                                        let:column
                                    >
                                        <DragAlongCell account=account column=column />
                                    </For>
                                </SortableContext>
                            </TableRow>
                        </For>
                    </TableBody>
                </Table>
            </DndContext>
        </div>
    }
}
