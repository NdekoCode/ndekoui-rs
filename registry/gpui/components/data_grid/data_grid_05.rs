use gpui::Role;
use ndekoui_gpui::html;
use ndekoui_gpui::icons::ChevronRightIcon;
use ndekoui_gpui::prelude::*;

use crate::components::lib::words::count_of;
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::segments::{Segment, Segments};

use super::parts::cells::{
    cell_look, cell_view, grid_card_look, head_look, row_look, toolbar_look,
};
use super::parts::orders::{Column, ORDERS, Order, amount_text, text_of, total_of};

const GROUPINGS: [Column; 3] = [Column::Status, Column::Region, Column::Owner];

fn group_row_look() -> Look {
    Look::new()
        .bg(theme().foreground.opacity(0.025))
        .transition(Moves::COLORS, 150, Curve::Default)
        .hover(|look| look.bg(theme().foreground.opacity(0.045)))
}

fn group_cell_look() -> Look {
    Look::new()
        .hairline_b()
        .border_color(theme().border)
        .h_10()
        .px_3()
        .text_size(px(13.0))
}

fn fold_look() -> Look {
    Look::new()
        .flex()
        .w_full()
        .cursor_pointer()
        .items_center()
        .gap_2()
        .rounded(theme().radius_md)
        .text_left()
        .focus_visible(|look| look.ring(px(3.0), theme().ring.opacity(0.4)))
        .svg_look(|look| look.size_4())
}

fn chevron_look() -> Look {
    Look::new()
        .text_color(theme().muted_foreground)
        .transition(Moves::MOVE, 200, Curve::OutStrong)
        .in_data("aria-expanded", |look| look.rotate(90.0))
        .motion_reduce(|look| look.no_transition())
}

fn share_look() -> Look {
    Look::new()
        .bg(theme().primary)
        .block()
        .h_1()
        .origin(0.0, 0.5)
        .rounded_full()
        .transition(Moves::MOVE, 200, Curve::Default)
        .motion_reduce(|look| look.no_transition())
}

fn total_cell_look() -> Look {
    Look::new()
        .h_11()
        .px_3()
        .text_size(px(13.0))
        .font_weight(FontWeight::SEMIBOLD)
}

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

fn share_style_of(orders: &[Order]) -> Look {
    let part = f64::from(total_of(orders));
    let whole = f64::from(total_of(&ORDERS));
    let share = part / whole;
    Look::new().scale_x(share as f32)
}

fn share_text_of(orders: &[Order]) -> String {
    let part = f64::from(total_of(orders));
    let whole = f64::from(total_of(&ORDERS));
    let percent = (part / whole * 100.0).round();
    format!("{percent}% of the total")
}

fn group_head(group: &Group, is_open: bool, closed: Signal<Vec<String>>) -> AnyElement {
    let name = group.name.clone();
    let toggle = move |_| {
        let next = toggled(&closed.peek(), &name);
        closed.set(next);
    };
    html::table_row()
        .look(group_row_look())
        .child(
            html::table_cell()
                .look(cn([
                    group_cell_look(),
                    Look::new().text_left().font_weight(FontWeight::MEDIUM),
                ]))
                .colspan(2)
                .child(
                    html::button()
                        .look(fold_look())
                        .aria_expanded(is_open)
                        .on_click(toggle)
                        .child(ChevronRightIcon::new().look(chevron_look()))
                        .child(div().look(Look::new().truncate()).child(group.name.clone()))
                        .child(
                            div()
                                .look(
                                    Look::new()
                                        .text_color(theme().muted_foreground)
                                        .flex_shrink_0()
                                        .text_xs()
                                        .line_height(rems(1.0))
                                        .font_weight(FontWeight::NORMAL)
                                        .tabular(),
                                )
                                .child(count_of(group.orders.len(), "order", None)),
                        ),
                ),
        )
        .child(
            html::table_cell().look(group_cell_look()).child(
                div()
                    .look(
                        Look::new()
                            .bg(theme().foreground.opacity(0.06))
                            .block()
                            .w_full()
                            .max_w(rems(7.0))
                            .overflow_hidden()
                            .rounded_full(),
                    )
                    .role(Role::Image)
                    .aria_label(share_text_of(&group.orders))
                    .child(div().look(cn([share_look(), share_style_of(&group.orders)]))),
            ),
        )
        .child(
            html::table_cell()
                .look(cn([
                    group_cell_look(),
                    Look::new()
                        .text_right()
                        .font_weight(FontWeight::MEDIUM)
                        .tabular(),
                ]))
                .child(amount_text(total_of(&group.orders))),
        )
        .into_any_element()
}

fn order_row(order: Order, columns: &[Column]) -> AnyElement {
    html::table_row()
        .key(order.id.to_string())
        .look(row_look())
        .children(columns.iter().copied().map(|column| {
            html::table_cell()
                .key(column.label())
                .look(cn([
                    cell_look(),
                    Look::new().first(|look| look.pl_9()),
                    column.align_look(),
                ]))
                .child(cell_view(order, column))
        }))
        .into_any_element()
}

fn group_view(group: Group, columns: &[Column], closed: Signal<Vec<String>>) -> AnyElement {
    let is_open = !closed.read().contains(&group.name);
    html::table_part()
        .key(group.name.clone())
        .child(group_head(&group, is_open, closed))
        .when(is_open, |parent| {
            parent.children(group.orders.iter().map(|order| order_row(*order, columns)))
        })
        .into_any_element()
}

pub struct DataGrid05 {
    key: Key,
}

component!(DataGrid05);
ndekoui_gpui::default_new!(DataGrid05);

#[allow(dead_code)]
impl DataGrid05 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for DataGrid05 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let grouping = use_signal(window, cx, || Column::Status);
        let closed = use_signal(window, cx, || vec!["Draft".to_string()]);
        let columns = shown_columns(grouping());
        let has_closed = !closed.read().is_empty();
        let choose = {
            let closed = closed.clone();
            let grouping = grouping.clone();
            move |value: String| {
                grouping.set(grouping_of(&value));
                closed.set(Vec::new());
            }
        };
        let fold_all = {
            let closed = closed.clone();
            let grouping = grouping.clone();
            move |_| {
                let next = closed_after_all(&closed.peek(), grouping());
                closed.set(next);
            }
        };
        div()
            .look(cn([grid_card_look(), Look::new().max_w(rems(48.0))]))
            .role(Role::Region)
            .aria_label("Orders by group")
            .child(
                div()
                    .look(toolbar_look())
                    .child(
                        Segments::new()
                            .label("Group orders by")
                            .value(grouping().label())
                            .segments(grouping_segments())
                            .on_value_change(choose),
                    )
                    .child(
                        Button::new()
                            .look(Look::new().ml_auto())
                            .variant(ButtonVariant::Ghost)
                            .size(ButtonSize::Sm)
                            .on_click(fold_all)
                            .child(fold_label_of(has_closed)),
                    ),
            )
            .child(
                html::tag()
                    .look(
                        Look::new()
                            .hairline_t()
                            .border_color(theme().border)
                            .overflow_x_scroll()
                            .focus_visible(|look| {
                                look.ring(px(3.0), theme().ring.opacity(0.25)).ring_inset()
                            }),
                    )
                    .role(Role::Group)
                    .tabindex(0)
                    .aria_label("Orders")
                    .child(
                        html::table()
                            .data("table-fixed", true)
                            .look(Look::new().w_full().min_w(rems(42.0)))
                            .child(html::table_part().child(html::table_row().children(
                                columns.iter().copied().map(|column| {
                                    html::table_cell()
                                        .key(column.label())
                                        .look(cn([head_look(), column.align_look()]))
                                        .child(column.label())
                                }),
                            )))
                            .children(
                                groups_by(grouping())
                                    .into_iter()
                                    .map(|group| group_view(group, &columns, closed)),
                            )
                            .child(
                                html::table_part().child(
                                    html::table_row()
                                        .child(
                                            html::table_cell()
                                                .look(cn([
                                                    total_cell_look(),
                                                    Look::new().text_left(),
                                                ]))
                                                .colspan(3)
                                                .child(format!("Total of {} orders", ORDERS.len())),
                                        )
                                        .child(
                                            html::table_cell()
                                                .look(cn([
                                                    total_cell_look(),
                                                    Look::new().text_right().tabular(),
                                                ]))
                                                .child(amount_text(total_of(&ORDERS))),
                                        ),
                                ),
                            ),
                    ),
            )
    }
}
