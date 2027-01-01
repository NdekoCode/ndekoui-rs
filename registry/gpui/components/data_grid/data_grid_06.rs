use gpui::Role;
use ndekoui_gpui::html;
use ndekoui_gpui::icons::{Columns3Icon, RotateCcwIcon};
use ndekoui_gpui::prelude::*;

use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::sortable::Sortable;
use crate::components::ui::switch::Switch;

use super::parts::cells::{
    cell_look, cell_view, grid_card_look, head_look, hint_look, row_look, toolbar_look,
};
use super::parts::orders::{COLUMNS, Column, ORDERS, Order};

fn panel_look() -> Look {
    Look::new()
        .hairline_t()
        .border_color(theme().border)
        .flex()
        .flex_col()
        .gap_2()
        .p_3()
        .transition(Moves::OPACITY, 200, Curve::Default)
        .md(|look| look.hairline_l().w(rems(15.0)).flex_shrink_0().border_t_0())
        .starting(|look| look.opacity(0.0))
}

const VIEWS: [View; 3] = [
    View {
        name: "Everything",
        columns: &COLUMNS,
    },
    View {
        name: "Money",
        columns: &[Column::Customer, Column::Amount, Column::Due],
    },
    View {
        name: "Packing",
        columns: &[
            Column::Due,
            Column::Customer,
            Column::Status,
            Column::Region,
        ],
    },
];

struct View {
    name: &'static str,
    columns: &'static [Column],
}

#[derive(Clone, Copy, Debug, PartialEq)]
struct Choice {
    column: Column,
    is_shown: bool,
}

fn choices_of(columns: &[Column]) -> Vec<Choice> {
    let shown = columns.iter().map(|column| Choice {
        column: *column,
        is_shown: true,
    });
    let hidden = COLUMNS
        .into_iter()
        .filter(|column| !columns.contains(column))
        .map(|column| Choice {
            column,
            is_shown: false,
        });
    shown.chain(hidden).collect()
}

fn shown_of(choices: &[Choice]) -> Vec<Column> {
    let shown = choices.iter().filter(|choice| choice.is_shown);
    shown.map(|choice| choice.column).collect()
}

fn is_only_one(choices: &[Choice], column: Column) -> bool {
    shown_of(choices) == [column]
}

fn show_in(choices: &mut [Choice], column: Column, is_shown: bool) {
    let found = choices.iter_mut().find(|choice| choice.column == column);
    if let Some(choice) = found {
        choice.is_shown = is_shown;
    }
}

fn is_view(choices: &[Choice], view: &View) -> bool {
    shown_of(choices) == view.columns
}

fn count_text_of(choices: &[Choice]) -> String {
    let shown = shown_of(choices).len();
    format!("{shown} of {} columns", choices.len())
}

fn key_of(choice: Choice) -> String {
    choice.column.label().to_string()
}

fn view_button(view: &'static View, choices: Signal<Vec<Choice>>) -> AnyElement {
    let is_current = is_view(&choices.read(), view);
    let variant = view_variant_of(is_current);
    Button::new()
        .key(view.name)
        .variant(variant)
        .size(ButtonSize::Sm)
        .aria_pressed(is_current)
        .on_click({
            let view = view;
            move |_| choices.set(choices_of(view.columns))
        })
        .child(view.name)
        .into_any_element()
}

fn choice_row(choice: Choice, choices: Signal<Vec<Choice>>) -> AnyElement {
    let column = choice.column;
    let is_locked = is_only_one(&choices.read(), column);
    div()
        .look(
            Look::new()
                .flex()
                .h_8()
                .min_w_0()
                .flex_1()
                .items_center()
                .gap_2()
                .pr_2(),
        )
        .child(
            div()
                .look(
                    Look::new()
                        .min_w_0()
                        .flex_1()
                        .truncate()
                        .text_size(px(13.0)),
                )
                .child(column.label()),
        )
        .child(
            Switch::new()
                .checked(choice.is_shown)
                .disabled(is_locked)
                .aria_label(format!("Show {}", column.label()))
                .on_checked_change(move |next| show_in(&mut choices.write(), column, next)),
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
                .look(cn([cell_look(), column.align_look()]))
                .child(cell_view(order, column))
        }))
        .into_any_element()
}

fn view_variant_of(is_current: bool) -> ButtonVariant {
    if is_current {
        return ButtonVariant::Secondary;
    }
    ButtonVariant::Ghost
}

pub struct DataGrid06 {
    key: Key,
}

component!(DataGrid06);
ndekoui_gpui::default_new!(DataGrid06);

#[allow(dead_code)]
impl DataGrid06 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for DataGrid06 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let choices = use_signal(window, cx, || choices_of(&COLUMNS));
        let is_open = use_signal(window, cx, || true);
        let columns = shown_of(&choices.read());
        div()
            .look(cn([grid_card_look(), Look::new().max_w(rems(56.0))]))
            .role(Role::Region)
            .aria_label("Orders with chosen columns")
            .child(
                div()
                    .look(toolbar_look())
                    .child(
                        div()
                            .look(Look::new().flex().flex_wrap().items_center().gap_1())
                            .role(Role::Group)
                            .aria_label("Saved views")
                            .children(VIEWS.iter().map(|view| view_button(view, choices))),
                    )
                    .child(
                        Button::new()
                            .look(Look::new().ml_auto())
                            .variant(ButtonVariant::Outline)
                            .size(ButtonSize::Sm)
                            .aria_expanded(is_open())
                            .on_click({
                                let is_open = is_open.clone();
                                move |_| is_open.toggle()
                            })
                            .child(Columns3Icon::new())
                            .child("Columns"),
                    ),
            )
            .child(
                div()
                    .look(
                        Look::new()
                            .flex()
                            .flex_col_reverse()
                            .md(|look| look.flex_row()),
                    )
                    .child(
                        html::tag()
                            .look(
                                Look::new()
                                    .hairline_t()
                                    .border_color(theme().border)
                                    .min_w_0()
                                    .flex_1()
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
                                    .look(Look::new().w_full().min_w(rems(28.0)))
                                    .child(html::table_part().child(html::table_row().children(
                                        columns.iter().copied().map(|column| {
                                            html::table_cell()
                                                .key(column.label())
                                                .look(cn([head_look(), column.align_look()]))
                                                .child(column.label())
                                        }),
                                    )))
                                    .child(
                                        html::table_part()
                                            .look(Look::new().descendants("tr", |look| {
                                                look.last(|look| {
                                                    look.descendants("td", |look| look.border_b_0())
                                                })
                                            }))
                                            .children(
                                                ORDERS[..7]
                                                    .iter()
                                                    .map(|order| order_row(*order, &columns)),
                                            ),
                                    ),
                            ),
                    )
                    .when(is_open(), |parent| {
                        parent.child(
                            div()
                                .look(panel_look())
                                .role(Role::Complementary)
                                .aria_label("Choose columns")
                                .child(
                                    div()
                                        .look(
                                            Look::new()
                                                .flex()
                                                .h_7()
                                                .items_center()
                                                .justify_between(),
                                        )
                                        .child(
                                            div()
                                                .look(cn([hint_look(), Look::new().tabular()]))
                                                .role(Role::Status)
                                                .child(count_text_of(&choices.read())),
                                        )
                                        .child(
                                            Button::new()
                                                .variant(ButtonVariant::Ghost)
                                                .size(ButtonSize::IconSm)
                                                .aria_label("Bring back the first columns")
                                                .on_click({
                                                    let choices = choices.clone();
                                                    move |_| choices.set(choices_of(&COLUMNS))
                                                })
                                                .child(RotateCcwIcon::new()),
                                        ),
                                )
                                .child(
                                    Sortable::new()
                                        .items(choices())
                                        .aria_label("Columns in order")
                                        .has_handle(true)
                                        .on_reorder({
                                            let choices = choices.clone();
                                            move |next: Vec<Choice>| choices.set(next)
                                        })
                                        .get_key(move |choice: Choice| key_of(choice))
                                        .get_label(move |choice: Choice| key_of(choice))
                                        .render_item(move |choice: Choice| {
                                            choice_row(choice, choices)
                                        }),
                                ),
                        )
                    }),
            )
    }
}
