use gpui::{KeyDownEvent, Role};
use ndekoui_gpui::control::prevent_default;
use ndekoui_gpui::html;
use ndekoui_gpui::prelude::*;

use crate::components::ui::segments::{Segment, Segments};

use super::dom::focus_later;
use super::model::{OrderRow, Shop};
use super::order_detail::OrderDetail;
use super::parts::{EmptyList, SearchField, StageBadge};

pub const OPEN_ROW: &str =
    "[aria-label='Order list, arrow keys move between orders'] [aria-pressed='true']";

fn list_side_look() -> Look {
    Look::new()
        .min_h_0()
        .min_w_0()
        .flex_1()
        .flex_col()
        .gap_4()
        .overflow_y_scroll()
        .p_4()
        .at_container(px(672.0), |look| look.p_5())
}

fn detail_side_look() -> Look {
    Look::new()
        .bg(theme().background)
        .min_h_0()
        .min_w_0()
        .flex_1()
        .flex_col()
        .at_container(px(1024.0), |look| {
            look.w(rems(25.0))
                .flex_none()
                .border_l_1()
                .border_color(theme().border)
        })
}

fn row_look() -> Look {
    Look::new()
        .grid()
        .w_full()
        .cursor_pointer()
        .grid_columns(&[Track::Fr(1.0), Track::Auto])
        .items_center()
        .gap_x_3()
        .gap_y_0p5()
        .rounded(theme().radius_lg)
        .px_3()
        .py_2p5()
        .text_left()
        .text_size(px(13.0))
        .transition(Moves::COLORS, 150, Curve::Default)
        .focus_visible(|look| look.ring(px(3.0), theme().ring.opacity(0.25)))
        .at_container(px(672.0), |look| {
            look.grid_columns(&[
                Track::Rem(4.0),
                Track::Fr(1.0),
                Track::Rem(5.0),
                Track::Rem(6.0),
                Track::Rem(6.0),
            ])
        })
}

fn list_side_of(is_detail_shown: bool) -> Look {
    if is_detail_shown {
        return Look::new()
            .hidden()
            .at_container(px(1024.0), |look| look.flex());
    }
    Look::new().flex()
}

fn detail_side_of(is_detail_shown: bool) -> Look {
    if is_detail_shown {
        return Look::new().flex();
    }
    Look::new()
        .hidden()
        .at_container(px(1024.0), |look| look.flex())
}

fn row_look_of(is_open: bool) -> Look {
    if is_open {
        return Look::new().bg(theme().primary.opacity(0.08));
    }
    Look::new().hover(|look| look.bg(theme().foreground.opacity(0.03)))
}

fn step_of(key: &str) -> i64 {
    match key {
        "ArrowDown" => 1,
        "ArrowUp" => -1,
        _ => 0,
    }
}

struct Figures {
    key: Key,
    shop: Signal<Shop>,
}

component!(Figures);

impl Figures {
    #[track_caller]
    pub fn new(shop: Signal<Shop>) -> Self {
        Self {
            key: Key::here(),
            shop,
        }
    }
}

impl RenderOnce for Figures {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { shop, .. } = self;

        let figures = shop.read().figures();
        div()
            .look(
                Look::new()
                    .bg(theme().card)
                    .ring(theme().hairline, theme().border)
                    .grid()
                    .grid_cols(2)
                    .gap_x_4()
                    .gap_y_4()
                    .rounded(theme().radius_xl)
                    .px_4()
                    .py_3p5()
                    .shadow_css(&[BoxShadow::new(px(0.0), px(1.0), black().opacity(0.04))
                        .blur_radius(px(2.0))])
                    .at_container(px(672.0), |look| look.grid_cols(4)),
            )
            .children(figures.into_iter().map(|figure| {
                div()
                    .id(figure.label)
                    .look(Look::new().flex().min_w_0().flex_col().gap_0p5())
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .text_color(theme().muted_foreground)
                                    .text_xs()
                                    .line_height(rems(1.0)),
                            )
                            .child(figure.label),
                    )
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .text_lg()
                                    .line_height(rems(1.75))
                                    .font_weight(FontWeight::SEMIBOLD)
                                    .tabular(),
                            )
                            .child(figure.value.clone()),
                    )
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .text_color(theme().muted_foreground)
                                    .truncate()
                                    .text_xs()
                                    .line_height(rems(1.0))
                                    .tabular(),
                            )
                            .child(figure.hint.clone()),
                    )
            }))
    }
}

struct OrderButton {
    key: Key,
    row: OrderRow,
    on_open: EventHandler<u32>,
}

component!(OrderButton);

impl OrderButton {
    #[track_caller]
    pub fn new(row: OrderRow) -> Self {
        Self {
            key: Key::here(),
            row,
            on_open: Callback::new(|_| {}),
        }
    }

    pub fn on_open(mut self, on_open: impl Fn(u32) + 'static) -> Self {
        self.on_open = Callback::new(on_open);
        self
    }
}

impl RenderOnce for OrderButton {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { row, on_open, .. } = self;

        let number = row.number;
        html::button()
            .look(cn([row_look(), row_look_of(row.is_open)]))
            .aria_pressed(row.is_open)
            .on_click(move |_| on_open.call(number))
            .child(
                div()
                    .look(
                        Look::new()
                            .text_color(theme().muted_foreground)
                            .order(3)
                            .text_xs()
                            .line_height(rems(1.0))
                            .tabular()
                            .at_container(px(672.0), |look| look.order(0).text_size(px(13.0))),
                    )
                    .child(format!("#{}", row.number)),
            )
            .child(
                div()
                    .look(
                        Look::new()
                            .order(1)
                            .flex()
                            .min_w_0()
                            .flex_col()
                            .at_container(px(672.0), |look| look.order(0)),
                    )
                    .child(
                        div()
                            .look(Look::new().truncate().font_weight(FontWeight::MEDIUM))
                            .child(row.customer),
                    )
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .text_color(theme().muted_foreground)
                                    .hidden()
                                    .truncate()
                                    .text_xs()
                                    .line_height(rems(1.0))
                                    .tabular()
                                    .at_container(px(672.0), |look| look.block()),
                            )
                            .child(row.placed),
                    ),
            )
            .child(
                div()
                    .look(
                        Look::new()
                            .text_color(theme().muted_foreground)
                            .hidden()
                            .text_xs()
                            .line_height(rems(1.0))
                            .at_container(px(672.0), |look| look.block()),
                    )
                    .child(row.items.clone()),
            )
            .child(
                div()
                    .look(
                        Look::new()
                            .order(4)
                            .ml_auto()
                            .at_container(px(672.0), |look| look.order(0).mr_auto()),
                    )
                    .child(StageBadge::new(row.stage)),
            )
            .child(
                div()
                    .look(
                        Look::new()
                            .order(2)
                            .text_right()
                            .font_weight(FontWeight::MEDIUM)
                            .tabular()
                            .at_container(px(672.0), |look| look.order(0)),
                    )
                    .child(row.total.clone()),
            )
    }
}

pub struct OrdersPage {
    key: Key,
    shop: Signal<Shop>,
}

component!(OrdersPage);

#[allow(dead_code)]
impl OrdersPage {
    #[track_caller]
    pub fn new(shop: Signal<Shop>) -> Self {
        Self {
            key: Key::here(),
            shop,
        }
    }
}

impl RenderOnce for OrdersPage {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self { shop, .. } = self;

        let shop = shop;
        let is_detail_shown = shop.read().is_detail_shown;
        let rows = shop.read().order_rows();
        let is_empty = rows.is_empty();
        let counts = shop.read().stage_counts();
        let segments: Vec<Segment> = counts
            .into_iter()
            .map(|count| Segment::new(count.id, count.label))
            .collect();
        let filter_id = shop.read().stage_filter_id();
        let query = shop.read().order_query.clone();
        let shown_total = shop.read().shown_total();
        let walk = {
            let shop = shop.clone();
            move |event: KeyDownEvent| {
                let step = step_of(&html::key_of(&event).to_string());
                if step == 0 {
                    return;
                }
                prevent_default();
                shop.write().step_open(step);
                focus_later(OPEN_ROW);
            }
        };
        div()
            .look(Look::new().flex().min_h_0().flex_1())
            .child(
                div()
                    .look(cn([list_side_look(), list_side_of(is_detail_shown)]))
                    .role(Role::Region)
                    .aria_label("Orders")
                    .child(Figures::new(shop))
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .flex()
                                    .flex_col()
                                    .gap_3()
                                    .at_container(px(672.0), |look| {
                                        look.flex_row().items_center().justify_between()
                                    }),
                            )
                            .child(
                                div()
                                    .look(
                                        Look::new().mx_neg_1().overflow_x_scroll().px_1().py_0p5(),
                                    )
                                    .child(
                                        Segments::new()
                                            .look(Look::new().w_fit())
                                            .label("Stage")
                                            .value(filter_id)
                                            .segments(segments)
                                            .on_value_change({
                                                let shop = shop.clone();
                                                move |id: String| shop.write().filter_stage(&id)
                                            }),
                                    ),
                            )
                            .child(
                                SearchField::new()
                                    .label("Search name or number")
                                    .value(query)
                                    .on_change({
                                        let shop = shop.clone();
                                        move |text: String| shop.write().order_query = text
                                    }),
                            ),
                    )
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .bg(theme().card)
                                    .ring(theme().hairline, theme().border)
                                    .rounded(theme().radius_xl)
                                    .p_1()
                                    .shadow_css(&[BoxShadow::new(
                                        px(0.0),
                                        px(1.0),
                                        black().opacity(0.04),
                                    )
                                    .blur_radius(px(2.0))]),
                            )
                            .map(|parent| {
                                if is_empty {
                                    return parent.child(
                                        EmptyList::new()
                                            .title("No order matches")
                                            .line("Try another name, or look at every stage again.")
                                            .action("Show all orders")
                                            .on_action(move |()| {
                                                shop.write().clear_order_filters()
                                            }),
                                    );
                                }
                                parent
                                    .child(
                                        html::tag()
                                            .look(Look::new().flex().flex_col().gap_px())
                                            .role(Role::Group)
                                            .aria_label(
                                                "Order list, arrow keys move between orders",
                                            )
                                            .on_key_down(walk)
                                            .children(rows.into_iter().map(|row| {
                                                OrderButton::new(row.clone())
                                                    .key(row.number.to_string())
                                                    .on_open({
                                                        let shop = shop.clone();
                                                        move |number: u32| shop.write().open(number)
                                                    })
                                            })),
                                    )
                                    .child(
                                        div()
                                            .look(
                                                Look::new()
                                                    .text_color(theme().muted_foreground)
                                                    .flex()
                                                    .justify_between()
                                                    .px_3()
                                                    .py_2()
                                                    .text_xs()
                                                    .line_height(rems(1.0)),
                                            )
                                            .child("Total shown, without cancelled orders")
                                            .child(
                                                div()
                                                    .look(
                                                        Look::new()
                                                            .text_color(theme().foreground)
                                                            .font_weight(FontWeight::MEDIUM)
                                                            .tabular(),
                                                    )
                                                    .child(shown_total),
                                            ),
                                    )
                            }),
                    ),
            )
            .child(
                div()
                    .look(cn([detail_side_look(), detail_side_of(is_detail_shown)]))
                    .role(Role::Region)
                    .aria_label("Order detail")
                    .children(OrderDetail::new(shop).roots(window, cx)),
            )
    }
}
