use gpui::Role;
use ndekoui_gpui::dnd::{
    Activation, CollisionArgs, DndContext, DragEvent, Modifier, Sensors, SortTransition, Sortable,
    SortableContext, SortingStrategy, array_move, closest_center, sortable_keyboard_coordinates,
    use_sortable,
};
use ndekoui_gpui::icons::GripVerticalIcon;
use ndekoui_gpui::prelude::*;

use crate::components::ui::badge::Badge;
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::table::{Table, TableBody, TableCell, TableHead, TableHeader, TableRow};

use super::parts::accounts::{
    ACCOUNT_COLUMNS, ACCOUNTS, Account, AccountColumn, Sorting, currency, direction_of,
    figure_cell_look, next_sorting, sorted_accounts, status_text, status_variant_of,
};
use super::parts::sort_glyph::{SortDirection, SortGlyph};

const ROW_COUNT: usize = 5;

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

fn head_look() -> Look {
    Look::new()
        .relative()
        .whitespace_nowrap()
        .transition(Moves::COLORS, 150, Curve::Default)
        .before(|look| {
            look.bg(theme().border)
                .absolute()
                .top_2()
                .bottom_2()
                .left_0()
                .w(theme().hairline)
        })
        .first(|look| look.before(|look| look.hidden()))
        .when_data("dragging", |look| {
            look.bg(theme().card).shadow_css(&[BoxShadow::new(
                px(0.0),
                px(4.0),
                black().opacity(0.08),
            )
            .blur_radius(px(12.0))])
        })
}

fn head_layout_look() -> Look {
    Look::new().flex().items_center().gap_0p5()
}

fn grip_button_look() -> Look {
    Look::new()
        .text_color(theme().muted_foreground)
        .ml_neg_2()
        .cursor_grab()
        .hover(|look| look.text_color(theme().foreground))
        .in_data("dragging", |look| look.cursor_grabbing())
}

fn sort_button_look() -> Look {
    Look::new()
        .text_color(theme().muted_foreground)
        .gap_1p5()
        .px_1p5()
        .hover(|look| look.text_color(theme().foreground))
}

fn cell_look() -> Look {
    Look::new()
        .truncate()
        .when_data("dragging", |look| look.bg(theme().card))
}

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

fn align_look_of(column: AccountColumn) -> Look {
    if column.is_figure() {
        return figure_cell_look();
    }
    Look::new()
}

fn head_layout_of(column: AccountColumn) -> Look {
    if column.is_figure() {
        return Look::new().justify_between();
    }
    Look::new()
}

fn sort_button_order_of(column: AccountColumn) -> Look {
    if column.is_figure() {
        return Look::new().flex_row_reverse();
    }
    Look::new()
}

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

fn next_sorting_of(current: Option<Sorting>, column: AccountColumn) -> Sorting {
    let Some(current) = current else {
        let direction = first_direction_of(column);
        return Sorting { column, direction };
    };
    next_sorting(current, column)
}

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

fn layer_of(is_dragging: bool) -> i32 {
    if is_dragging {
        return 1;
    }
    0
}

fn sortable_style_of(sortable: Sortable) -> Look {
    let is_dragging = sortable.is_dragging();
    let layer = layer_of(is_dragging);
    Look::new().relative().w(px(COLUMN_SIZE as f32)).z(layer)
}

fn cell_of(account: &'static Account, column: AccountColumn) -> AnyElement {
    match column {
        AccountColumn::Name => div()
            .look(Look::new().font_weight(FontWeight::MEDIUM))
            .child(account.name)
            .into_any_element(),
        AccountColumn::Email => div()
            .look(Look::new().text_color(theme().muted_foreground))
            .child(account.email)
            .into_any_element(),
        AccountColumn::Location => account.location.into_any_element(),
        AccountColumn::Status => {
            let variant = status_variant_of(account.status);
            let text = status_text(account.status);
            Badge::new().variant(variant).child(text).into_any_element()
        }
        AccountColumn::Balance => {
            let balance = f64::from(account.balance);
            let text = currency(balance);
            text.into_any_element()
        }
    }
}

struct DraggableHead {
    key: Key,
    column: AccountColumn,
    sorting: Signal<Option<Sorting>>,
}

component!(DraggableHead);

impl DraggableHead {
    #[track_caller]
    pub fn new(column: AccountColumn, sorting: Signal<Option<Sorting>>) -> Self {
        Self {
            key: Key::here(),
            column,
            sorting,
        }
    }
}

impl RenderOnce for DraggableHead {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            column, sorting, ..
        } = self;

        let id = id_of(column);
        let sortable = use_sortable(window, cx, id.to_string(), Some(TRAVEL));
        let direction = direction_in(sorting(), column);
        let label = column.label();
        let grip_label = format!("Reorder the {label} column");
        let head_layout = cn([head_layout_look(), head_layout_of(column)]);
        let sort_look = cn([sort_button_look(), sort_button_order_of(column)]);
        let style = sortable_style_of(sortable);
        let is_dragging = sortable.is_dragging();
        let dragging = dragging_attribute_of(is_dragging);
        let toggle_sorting = move |_| {
            let current = sorting();
            let next = next_sorting_of(current, column);
            sorting.set(Some(next));
        };
        TableHead::new()
            .look(cn([style, head_look()]))
            .data("dragging", dragging.is_some())
            .data("dragging=true", dragging.is_some())
            .child(
                div()
                    .look(head_layout)
                    .child(
                        Button::new()
                            .look(grip_button_look())
                            .variant(ButtonVariant::Ghost)
                            .size(ButtonSize::IconSm)
                            .role(Role::Button)
                            .tabindex(0)
                            .aria_disabled(false)
                            .aria_pressed(sortable.aria_pressed())
                            .aria_label(grip_label)
                            .child(GripVerticalIcon::new())
                            .carried(sortable.handle()),
                    )
                    .child(
                        Button::new()
                            .look(sort_look)
                            .variant(ButtonVariant::Ghost)
                            .size(ButtonSize::Sm)
                            .on_click(toggle_sorting)
                            .child(label)
                            .child(SortGlyph::new().when_some(direction, |parent, direction| {
                                parent.direction(direction)
                            })),
                    ),
            )
            .carried(sortable)
    }
}

struct DragAlongCell {
    key: Key,
    account: &'static Account,
    column: AccountColumn,
}

component!(DragAlongCell);

impl DragAlongCell {
    #[track_caller]
    pub fn new(account: &'static Account, column: AccountColumn) -> Self {
        Self {
            key: Key::here(),
            account,
            column,
        }
    }
}

impl RenderOnce for DragAlongCell {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            account, column, ..
        } = self;

        let id = id_of(column);
        let sortable = use_sortable(window, cx, id.to_string(), Some(TRAVEL));
        let own_cell_look = cn([cell_look(), align_look_of(column)]);
        let style = sortable_style_of(sortable);
        let is_dragging = sortable.is_dragging();
        let dragging = dragging_attribute_of(is_dragging);
        TableCell::new()
            .look(cn([style, own_cell_look]))
            .data("dragging", dragging.is_some())
            .data("dragging=true", dragging.is_some())
            .child(cell_of(account, column))
            .carried(sortable)
    }
}

pub struct Table16 {
    key: Key,
}

component!(Table16);
ndekoui_gpui::default_new!(Table16);

#[allow(dead_code)]
impl Table16 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Table16 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let dnd_id = use_id(window, cx);
        let sorting = use_signal(window, cx, || None::<Sorting>);
        let order = use_signal(window, cx, || ACCOUNT_COLUMNS.to_vec());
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
        div().look(Look::new().w_full()).child(
            DndContext::new()
                .id(dnd_id)
                .sensors(SENSORS)
                .collision(move |args: CollisionArgs| closest_center(&args))
                .modifier(Modifier::RestrictToHorizontalAxis)
                .on_drag_end(move_column)
                .child(
                    Table::new()
                        .child(
                            TableHeader::new().child(
                                TableRow::new()
                                    .look(Look::new().hover(|look| look.bg(transparent_black())))
                                    .child(
                                        SortableContext::new()
                                            .items(column_ids.clone())
                                            .strategy(SortingStrategy::HorizontalList)
                                            .children(columns.iter().copied().map(|column| {
                                                DraggableHead::new(column, sorting)
                                                    .key(id_of(column))
                                            })),
                                    ),
                            ),
                        )
                        .child(TableBody::new().children(rows.into_iter().map(|account| {
                            TableRow::new().key(account.id).child(
                                SortableContext::new()
                                    .items(column_ids.clone())
                                    .strategy(SortingStrategy::HorizontalList)
                                    .children(columns.iter().copied().map(|column| {
                                        DragAlongCell::new(account, column).key(id_of(column))
                                    })),
                            )
                        }))),
                ),
        )
    }
}
