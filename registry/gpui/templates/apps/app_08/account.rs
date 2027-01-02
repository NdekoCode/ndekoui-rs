use gpui::Role;
use ndekoui_gpui::drawing::{RenderRoots, Roots, roots};
use ndekoui_gpui::html;
use ndekoui_gpui::icons::XIcon;
use ndekoui_gpui::prelude::*;

use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};

use super::looks::{move_look_of, panel_title_look, side_look_of};
use super::model::{Desk, LotRow};

fn cell_look() -> Look {
    Look::new().py_1p5().text_right().tabular()
}

fn empty_look() -> Look {
    Look::new()
        .text_color(theme().muted_foreground)
        .px_3()
        .pb_4()
        .text_xs()
        .line_height(rems(1.0))
}

struct LotLine {
    key: Key,
    row: LotRow,
    desk: Signal<Desk>,
}

component!(LotLine);

impl LotLine {
    #[track_caller]
    pub fn new(row: LotRow, desk: Signal<Desk>) -> Self {
        Self {
            key: Key::here(),
            row,
            desk,
        }
    }
}

impl RenderOnce for LotLine {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { row, desk, .. } = self;

        let desk = desk;
        let index = row.index;
        html::table_row()
            .look(Look::new().hairline_t().border_color(theme().border))
            .child(
                html::table_cell().look(Look::new().py_1p5().pl_3()).child(
                    html::button()
                        .look(
                            Look::new()
                                .cursor_pointer()
                                .rounded(theme().radius_sm)
                                .font_weight(FontWeight::MEDIUM)
                                .hover(|look| look.underline())
                                .focus_visible(|look| {
                                    look.ring(px(3.0), theme().ring.opacity(0.25))
                                }),
                        )
                        .on_click({
                            let desk = desk.clone();
                            let index = index.clone();
                            move |_| desk.write().open_listing(index)
                        })
                        .child(row.symbol),
                ),
            )
            .child(
                html::table_cell()
                    .look(cell_look())
                    .child(row.shares.clone()),
            )
            .child(
                html::table_cell()
                    .look(cn([
                        cell_look(),
                        Look::new()
                            .hidden()
                            .at_container(px(512.0), |look| look.block()),
                    ]))
                    .child(row.average.clone()),
            )
            .child(
                html::table_cell()
                    .look(cn([
                        cell_look(),
                        Look::new()
                            .hidden()
                            .at_container(px(512.0), |look| look.block()),
                    ]))
                    .child(row.value.clone()),
            )
            .child(
                html::table_cell()
                    .look(cn([cell_look(), move_look_of(row.is_gain)]))
                    .child(row.gain.clone()),
            )
            .child(
                html::table_cell()
                    .look(Look::new().py_1().pl_3().pr_2().text_right())
                    .child(
                        Button::new()
                            .variant(ButtonVariant::Ghost)
                            .size(ButtonSize::Sm)
                            .aria_label(format!("Sell all {}", row.symbol))
                            .on_click(move |_| desk.write().close_lot(index))
                            .child("Close"),
                    ),
            )
    }
}

pub struct Positions {
    key: Key,
    desk: Signal<Desk>,
}

roots!(Positions);

#[allow(dead_code)]
impl Positions {
    #[track_caller]
    pub fn new(desk: Signal<Desk>) -> Self {
        Self {
            key: Key::here(),
            desk,
        }
    }
}

impl RenderRoots for Positions {
    fn render_roots(self, _: &mut Window, _: &mut App) -> Roots {
        let Self { desk, .. } = self;

        let rows = desk.read().lot_rows();
        let is_empty = rows.is_empty();
        Roots::new()
            .child(div().look(panel_title_look()).child("Positions"))
            .map(|parent| {
                if is_empty {
                    return parent.child(
                        div()
                            .look(empty_look())
                            .child("Nothing held. A filled buy order shows up here."),
                    );
                }
                parent.child(
                    div().look(Look::new().overflow_x_scroll()).child(
                        html::table()
                            .look(Look::new().w_full().text_size(px(13.0)))
                            .child(
                                html::table_part()
                                    .look(
                                        Look::new()
                                            .text_color(theme().muted_foreground)
                                            .text_xs()
                                            .line_height(rems(1.0)),
                                    )
                                    .child(
                                        html::table_row()
                                            .child(
                                                html::table_cell()
                                                    .look(
                                                        Look::new()
                                                            .pl_3()
                                                            .pb_1p5()
                                                            .text_left()
                                                            .font_weight(FontWeight::NORMAL),
                                                    )
                                                    .child("Symbol"),
                                            )
                                            .child(
                                                html::table_cell()
                                                    .look(
                                                        Look::new()
                                                            .pb_1p5()
                                                            .text_right()
                                                            .font_weight(FontWeight::NORMAL),
                                                    )
                                                    .child("Shares"),
                                            )
                                            .child(
                                                html::table_cell()
                                                    .look(
                                                        Look::new()
                                                            .hidden()
                                                            .pb_1p5()
                                                            .text_right()
                                                            .font_weight(FontWeight::NORMAL)
                                                            .at_container(px(512.0), |look| {
                                                                look.block()
                                                            }),
                                                    )
                                                    .child("Average"),
                                            )
                                            .child(
                                                html::table_cell()
                                                    .look(
                                                        Look::new()
                                                            .hidden()
                                                            .pb_1p5()
                                                            .text_right()
                                                            .font_weight(FontWeight::NORMAL)
                                                            .at_container(px(512.0), |look| {
                                                                look.block()
                                                            }),
                                                    )
                                                    .child("Value"),
                                            )
                                            .child(
                                                html::table_cell()
                                                    .look(
                                                        Look::new()
                                                            .pb_1p5()
                                                            .text_right()
                                                            .font_weight(FontWeight::NORMAL),
                                                    )
                                                    .child("Gain"),
                                            )
                                            .child(
                                                html::table_cell().look(Look::new().pr_3()).child(
                                                    div()
                                                        .look(Look::new().sr_only())
                                                        .child("Action"),
                                                ),
                                            ),
                                    ),
                            )
                            .child(
                                html::table_part().children(
                                    rows.into_iter()
                                        .map(|row| LotLine::new(row.clone(), desk).key(row.index)),
                                ),
                            ),
                    ),
                )
            })
    }
}

pub struct Orders {
    key: Key,
    desk: Signal<Desk>,
}

roots!(Orders);

#[allow(dead_code)]
impl Orders {
    #[track_caller]
    pub fn new(desk: Signal<Desk>) -> Self {
        Self {
            key: Key::here(),
            desk,
        }
    }
}

impl RenderRoots for Orders {
    fn render_roots(self, _: &mut Window, _: &mut App) -> Roots {
        let Self { desk, .. } = self;

        let desk = desk;
        let orders = desk.read().order_rows();
        let fills = desk.read().fills.clone();
        let has_no_order = orders.is_empty();
        let has_no_fill = fills.is_empty();
        Roots::new()
            .child(div().look(panel_title_look()).child("Waiting orders"))
            .when(has_no_order, |parent| {
                parent.child(div().look(empty_look()).child("No limit order is waiting."))
            })
            .child(
                div()
                    .look(
                        Look::new()
                            .flex()
                            .flex_col()
                            .gap_px()
                            .px_3()
                            .text_size(px(13.0)),
                    )
                    .role(Role::List)
                    .children(orders.into_iter().map(|order| {
                        div()
                            .id(order.id.to_string())
                            .look(Look::new().flex().min_h_8().items_center().gap_2())
                            .child(
                                div()
                                    .look(side_look_of(order.side))
                                    .child(order.side.label()),
                            )
                            .child(
                                div()
                                    .look(Look::new().min_w_0().flex_1().truncate().tabular())
                                    .child(format!("{}, {}", order.symbol, order.text)),
                            )
                            .child(
                                Button::new()
                                    .variant(ButtonVariant::Ghost)
                                    .size(ButtonSize::IconSm)
                                    .aria_label(format!("Cancel the {} order", order.symbol))
                                    .on_click({
                                        let desk = desk.clone();
                                        move |_| desk.write().cancel(order.id)
                                    })
                                    .child(XIcon::new()),
                            )
                    })),
            )
            .child(div().look(panel_title_look()).child("Filled this session"))
            .when(has_no_fill, |parent| {
                parent.child(
                    div()
                        .look(empty_look())
                        .child("Your fills are listed here, newest first."),
                )
            })
            .child(
                div()
                    .look(
                        Look::new()
                            .flex()
                            .flex_col()
                            .gap_px()
                            .px_3()
                            .pb_3()
                            .text_size(px(13.0)),
                    )
                    .role(Role::List)
                    .children(fills.into_iter().map(|fill| {
                        div()
                            .id(fill.id.to_string())
                            .look(Look::new().flex().min_h_7().items_center().gap_2())
                            .child(div().look(side_look_of(fill.side)).child(fill.side.label()))
                            .child(
                                div()
                                    .look(Look::new().min_w_0().flex_1().truncate().tabular())
                                    .child(fill.text.clone()),
                            )
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .text_color(theme().muted_foreground)
                                            .text_xs()
                                            .line_height(rems(1.0))
                                            .tabular(),
                                    )
                                    .child(fill.time.clone()),
                            )
                    })),
            )
    }
}
