use std::cmp::Ordering;

use gpui::{ClickEvent, Role};
use ndekoui_gpui::html;
use ndekoui_gpui::icons::{ArrowDownIcon, ArrowUpDownIcon, ArrowUpIcon, RotateCcwIcon};
use ndekoui_gpui::prelude::*;

use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};

use super::parts::cells::{
    cell_look, cell_view, grid_card_look, head_look, hint_look, row_look, toolbar_look,
};
use super::parts::orders::{COLUMNS, Column, ORDERS, Order, compare, text_of};
use super::parts::resize_edge::{MAX_WIDTH, MIN_WIDTH, ResizeEdge};

fn sort_button_look() -> Look {
    Look::new()
        .flex()
        .h_7()
        .max_w_full()
        .cursor_pointer()
        .items_center()
        .gap_1()
        .rounded(theme().radius_md)
        .transition(Moves::COLORS, 150, Curve::Default)
        .hover(|look| look.text_color(theme().foreground))
        .focus_visible(|look| look.ring(px(3.0), theme().ring.opacity(0.4)))
        .when_data("sorted", |look| look.text_color(theme().foreground))
        .svg_look(|look| look.size_3p5().flex_shrink_0())
}

fn rank_look() -> Look {
    Look::new()
        .bg(theme().foreground.opacity(0.06))
        .flex()
        .size_4()
        .items_center()
        .justify_center()
        .rounded(theme().radius_sm)
        .text_size(px(11.0))
        .tabular()
}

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

fn sorting_text_of(sorting: &[SortKey]) -> String {
    if sorting.is_empty() {
        return "In order of number".to_string();
    }
    let names: Vec<&str> = sorting.iter().map(|key| key.column.label()).collect();
    format!("Sorted by {}", names.join(", then ").to_lowercase())
}

fn width_style_of(width: f64) -> Look {
    Look::new().w(px(width as f32))
}

fn table_style_of(widths: &[f64]) -> Look {
    let total: f64 = widths.iter().sum();
    Look::new().w_full().min_w(px(total as f32))
}

fn present_if(is_present: bool) -> Option<&'static str> {
    is_present.then_some("")
}

fn sort_glyph(key: Option<SortKey>) -> AnyElement {
    match key {
        None => ArrowUpDownIcon::new()
            .look(Look::new().opacity(0.4))
            .into_any_element(),
        Some(key) if key.is_descending => ArrowDownIcon::new().into_any_element(),
        Some(_) => ArrowUpIcon::new().into_any_element(),
    }
}

fn head_view(
    index: usize,
    column: Column,
    widths: Signal<Vec<f64>>,
    sorting: Signal<Vec<SortKey>>,
) -> AnyElement {
    let key = key_in(&sorting.read(), column);
    let rank = rank_in(&sorting.read(), column);
    let width = widths.read()[index];
    let label = column.label();
    let sort = {
        let column = column.clone();
        move |event: ClickEvent| {
            let keeps_others = event.modifiers().shift;
            let next = next_sorting_of(&sorting.peek(), column, keeps_others);
            sorting.set(next);
        }
    };
    html::table_cell()
        .key(label)
        .look(cn([
            width_style_of(width),
            cn([head_look(), Look::new().relative(), column.align_look()]),
        ]))
        .child(
            html::button()
                .look(sort_button_look())
                .data("sorted", present_if(key.is_some()).is_some())
                .on_click(sort)
                .child(div().look(Look::new().truncate()).child(label))
                .child(sort_glyph(key))
                .when_some(rank, |parent, rank| {
                    parent.child(div().look(rank_look()).child(rank.to_string()))
                }),
        )
        .child(
            ResizeEdge::new()
                .width(width)
                .label(format!("Width of {label}"))
                .on_resize({
                    let index = index.clone();
                    let widths = widths.clone();
                    move |next: f64| widths.write()[index] = next
                })
                .on_fit(move |_| widths.write()[index] = fitted_width_of(column)),
        )
        .into_any_element()
}

fn row_view(order: Order) -> AnyElement {
    html::table_row()
        .key(order.id.to_string())
        .look(row_look())
        .children(COLUMNS.into_iter().map(|column| {
            html::table_cell()
                .key(column.label())
                .look(cn([cell_look(), column.align_look()]))
                .child(cell_view(order, column))
        }))
        .into_any_element()
}

pub struct DataGrid01 {
    key: Key,
}

component!(DataGrid01);
ndekoui_gpui::default_new!(DataGrid01);

#[allow(dead_code)]
impl DataGrid01 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for DataGrid01 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let widths = use_signal(window, cx, first_widths);
        let sorting = use_signal(window, cx, || vec![FIRST_SORT]);
        let is_first = *widths.read() == first_widths() && *sorting.read() == [FIRST_SORT];
        let orders = sorted_orders(&sorting.read());
        let reset = {
            let sorting = sorting.clone();
            let widths = widths.clone();
            move |_| {
                widths.set(first_widths());
                sorting.set(vec![FIRST_SORT]);
            }
        };
        div()
            .look(cn([grid_card_look(), Look::new().max_w(rems(56.0))]))
            .role(Role::Region)
            .aria_label("Orders")
            .child(
                div()
                    .look(toolbar_look())
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .text_sm()
                                    .line_height(rems(1.25))
                                    .font_weight(FontWeight::MEDIUM),
                            )
                            .child("Orders"),
                    )
                    .child(
                        div()
                            .look(hint_look())
                            .role(Role::Status)
                            .child(sorting_text_of(&sorting.read())),
                    )
                    .child(
                        Button::new()
                            .look(Look::new().ml_auto())
                            .variant(ButtonVariant::Ghost)
                            .size(ButtonSize::Sm)
                            .disabled(is_first)
                            .on_click(reset)
                            .child(RotateCcwIcon::new())
                            .child("Reset layout"),
                    ),
            )
            .child(
                div()
                    .look(
                        Look::new()
                            .hairline_t()
                            .border_color(theme().border)
                            .overflow_x_scroll(),
                    )
                    .child(
                        html::table()
                            .data("table-fixed", true)
                            .look(cn([Look::new(), table_style_of(&widths.read())]))
                            .child(
                                html::table_part()
                                    .child(
                                        html::table_row()
                                            .children(
                                                COLUMNS
                                                    .into_iter()
                                                    .enumerate()
                                                    .map(|(index, column)| head_view(
                                                        index,
                                                        column,
                                                        widths,
                                                        sorting,
                                                    )),
                                            ),
                                    ),
                            )
                            .child(
                                html::table_part()
                                    .look(
                                        Look::new()
                                            .descendants(
                                                "tr",
                                                |look| {
                                                    look
                                                        .last(|look| {
                                                            look.descendants("td", |look| look.border_b_0())
                                                        })
                                                },
                                            ),
                                    )
                                    .children(orders.into_iter().map(row_view)),
                            ),
                    ),
            )
            .child(
                div()
                    .look(
                        cn([
                            hint_look(),
                            Look::new()
                                .hairline_t()
                                .border_color(theme().border)
                                .px_3()
                                .py_2(),
                        ]),
                    )
                    .child(
                        "Hold Shift to sort by a second column. Double click an edge to fit its content.",
                    ),
            )
    }
}
