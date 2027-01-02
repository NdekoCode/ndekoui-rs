use ndekoui_gpui::drawing::{RenderRoots, Roots, roots};
use ndekoui_gpui::html;
use ndekoui_gpui::prelude::*;

use super::looks::panel_title_look;
use super::model::{BookRow, Desk};

fn depth_look() -> Look {
    Look::new()
        .pointer_events_none()
        .absolute()
        .inset_0()
        .origin(1.0, 0.5)
        .transition(Moves::MOVE, 200, Curve::OutStrong)
        .motion_reduce(|look| look.no_transition())
}

fn depth_look_of(is_ask: bool) -> Look {
    if is_ask {
        return Look::new().bg(theme().destructive.opacity(0.1));
    }
    Look::new().bg(theme().success.opacity(0.1))
}

fn price_look_of(is_ask: bool) -> Look {
    if is_ask {
        return Look::new().text_color(theme().destructive_ink).text_left();
    }
    Look::new()
        .text_color(theme().success_foreground)
        .text_left()
}

fn action_of(is_ask: bool, price: &str) -> String {
    if is_ask {
        return format!("Buy at {price}");
    }
    format!("Sell at {price}")
}

struct BookLevel {
    key: Key,
    row: BookRow,
    is_ask: bool,
    on_take: EventHandler<(i64, bool)>,
}

component!(BookLevel);

impl BookLevel {
    #[track_caller]
    pub fn new(row: BookRow) -> Self {
        Self {
            key: Key::here(),
            row,
            is_ask: false,
            on_take: Callback::new(|_| {}),
        }
    }

    pub fn is_ask(mut self, is_ask: bool) -> Self {
        self.is_ask = is_ask;
        self
    }

    pub fn on_take(mut self, on_take: impl Fn((i64, bool)) + 'static) -> Self {
        self.on_take = Callback::new(on_take);
        self
    }
}

impl RenderOnce for BookLevel {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self {
            row,
            is_ask,
            on_take,
            ..
        } = self;

        let cents = row.cents;
        let action = action_of(is_ask, &row.price);
        html::button()
            .look(
                Look::new()
                    .relative()
                    .grid()
                    .min_h_6()
                    .w_full()
                    .flex_1()
                    .cursor_pointer()
                    .grid_cols(3)
                    .items_center()
                    .gap_2()
                    .px_3()
                    .text_xs()
                    .line_height(rems(1.0))
                    .tabular()
                    .hover(|look| look.bg(theme().foreground.opacity(0.05)))
                    .focus_visible(|look| look.ring(px(3.0), theme().ring.opacity(0.25))),
            )
            .aria_label(format!("{action}, {} shares", row.size))
            .on_click({
                let is_ask = is_ask.clone();
                move |_| on_take.call((cents, is_ask))
            })
            .child(
                div()
                    .look(cn([
                        cn([depth_look(), depth_look_of(is_ask)]),
                        row.depth.clone(),
                    ]))
                    .data("aria-hidden", true),
            )
            .child(div().look(price_look_of(is_ask)).child(row.price.clone()))
            .child(div().look(Look::new().text_right()).child(row.size.clone()))
            .child(
                div()
                    .look(
                        Look::new()
                            .text_color(theme().muted_foreground)
                            .text_right(),
                    )
                    .child(row.total.clone()),
            )
    }
}

pub struct DepthBook {
    key: Key,
    desk: Signal<Desk>,
}

roots!(DepthBook);

#[allow(dead_code)]
impl DepthBook {
    #[track_caller]
    pub fn new(desk: Signal<Desk>) -> Self {
        Self {
            key: Key::here(),
            desk,
        }
    }
}

impl RenderRoots for DepthBook {
    fn render_roots(self, _: &mut Window, _: &mut App) -> Roots {
        let Self { desk, .. } = self;

        let desk = desk;
        let asks = desk.read().book(true);
        let bids = desk.read().book(false);
        let spread = desk.read().spread_label();
        let price = desk.read().quote().price;
        let take = move |(cents, is_ask): (i64, bool)| desk.write().take_level(cents, is_ask);
        Roots::new()
            .child(div().look(panel_title_look()).child("Order book"))
            .child(
                div()
                    .look(
                        Look::new()
                            .text_color(theme().muted_foreground)
                            .grid()
                            .flex_shrink_0()
                            .grid_cols(3)
                            .gap_2()
                            .px_3()
                            .pb_1()
                            .text_xs()
                            .line_height(rems(1.0)),
                    )
                    .data("aria-hidden", true)
                    .child(div().child("Price"))
                    .child(div().look(Look::new().text_right()).child("Shares"))
                    .child(div().look(Look::new().text_right()).child("Total")),
            )
            .child(
                div()
                    .look(
                        Look::new()
                            .flex()
                            .min_h_0()
                            .flex_1()
                            .flex_col()
                            .overflow_y_scroll()
                            .pb_2(),
                    )
                    .children(asks.into_iter().enumerate().map(|(place, row)| {
                        BookLevel::new(row).key(place).is_ask(true).on_take(take)
                    }))
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .flex()
                                    .flex_shrink_0()
                                    .items_baseline()
                                    .justify_between()
                                    .px_3()
                                    .py_2(),
                            )
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .text_sm()
                                            .line_height(rems(1.25))
                                            .font_weight(FontWeight::SEMIBOLD)
                                            .tabular(),
                                    )
                                    .child(price),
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
                                    .child(spread),
                            ),
                    )
                    .children(bids.into_iter().enumerate().map(|(place, row)| {
                        BookLevel::new(row).key(place).is_ask(false).on_take(take)
                    })),
            )
    }
}
