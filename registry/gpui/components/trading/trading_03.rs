use ndekoui_gpui::icons::{PauseIcon, PlayIcon, XIcon};
use ndekoui_gpui::prelude::*;

use crate::components::ui::animated_size::AnimatedSize;
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::order_book::{BookLevel, OrderBook};
use crate::components::ui::segments::{Segment, Segments};
use crate::components::ui::sparkline::figure_of;

use super::parts::live::use_live_board;
use super::parts::market::{Book, book_of, cents_of};
use super::parts::panel::{Panel, SIMULATED};

const SYMBOL: &str = "HLDN";

const DEPTH: usize = 40;

const ROWS: usize = 8;

fn pressure_fill_look() -> Look {
    Look::new()
        .bg(theme().success)
        .absolute()
        .inset_0()
        .origin(0.0, 0.5)
        .rounded_full()
        .transition(Moves::MOVE, 300, Curve::OutStrong)
        .motion_reduce(|look| look.no_transition())
}

fn group_segments() -> Vec<Segment> {
    vec![
        Segment::new("0.02", "0.02"),
        Segment::new("0.10", "0.10"),
        Segment::new("0.25", "0.25"),
    ]
}

fn bucket_of(price: f64, group: f64, is_bid: bool) -> f64 {
    let place = price / group;
    let mut whole = (place - 0.000_1).ceil();
    if is_bid {
        whole = (place + 0.000_1).floor();
    }
    cents_of(whole * group)
}

fn grouped_levels_of(levels: &[BookLevel], group: f64, is_bid: bool) -> Vec<BookLevel> {
    let mut grouped: Vec<BookLevel> = Vec::new();
    for level in levels {
        let price = bucket_of(level.price, group, is_bid);
        let last = grouped.last_mut().filter(|last| last.price == price);
        if let Some(last) = last {
            last.size += level.size;
            continue;
        }
        grouped.push(BookLevel {
            price,
            size: level.size,
        });
    }
    grouped
}

fn grouped_book_of(price: f64, beat: u32, group: f64) -> Book {
    let book = book_of(price, beat / 2 + 9, DEPTH);
    Book {
        bids: grouped_levels_of(&book.bids, group, true),
        asks: grouped_levels_of(&book.asks, group, false),
    }
}

fn size_of(levels: &[BookLevel]) -> f64 {
    let mut size = 0.0;
    for level in levels.iter().take(ROWS) {
        size += level.size;
    }
    size
}

fn bid_share_of(book: &Book) -> f64 {
    let bids = size_of(&book.bids);
    let asks = size_of(&book.asks);
    let both = bids + asks;
    if both == 0.0 {
        return 0.5;
    }
    bids / both
}

fn group_from(id: &str) -> f64 {
    id.parse::<f64>().unwrap_or(0.02)
}

fn pause_label_of(is_running: bool) -> &'static str {
    if is_running {
        return "Hold the book still";
    }
    "Follow the book again"
}

pub struct Trading03 {
    key: Key,
}

component!(Trading03);
ndekoui_gpui::default_new!(Trading03);

#[allow(dead_code)]
impl Trading03 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Trading03 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let is_running = use_signal(window, cx, || true);
        let board = use_live_board(window, cx, is_running);
        let group_id = use_signal(window, cx, || "0.02".to_string());
        let own_prices = use_signal(window, cx, Vec::<f64>::new);
        let live = board();
        let group = group_from(&group_id.read());
        let book = grouped_book_of(live.price(SYMBOL), live.beat, group);
        let share = bid_share_of(&book);
        let bid_percent = figure_of(share * 100.0, 0);
        let ask_percent = figure_of(100.0 - (share * 100.0).round(), 0);
        let toggle_price = {
            let own_prices = own_prices.clone();
            move |price: f64| {
                let mut prices = own_prices.write();
                let place = prices.iter().position(|kept| *kept == price);
                match place {
                    Some(place) => {
                        prices.remove(place);
                    }
                    None => prices.push(price),
                }
            }
        };

        Panel::new()
            .look(Look::new().max_w_96())
            .title(format!("{SYMBOL} order book"))
            .note(SIMULATED)
            .actions(
                Button::new()
                    .variant(ButtonVariant::Ghost)
                    .size(ButtonSize::IconSm)
                    .aria_label(pause_label_of(is_running()))
                    .on_click({
                        let is_running = is_running.clone();
                        move |_| is_running.toggle()
                    })
                    .map(|parent| {
                        if is_running() {
                            return parent.child(PauseIcon::new());
                        }
                        parent.child(PlayIcon::new())
                    })
                    .into_any_element(),
            )
            .child(
                div()
                    .look(
                        Look::new()
                            .flex()
                            .items_center()
                            .justify_between()
                            .gap_3()
                            .px_4()
                            .pb_3(),
                    )
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .text_color(theme().muted_foreground)
                                    .text_xs()
                                    .line_height(rems(1.0)),
                            )
                            .child("Group prices by"),
                    )
                    .child(
                        Segments::new()
                            .value(group_id())
                            .segments(group_segments())
                            .label("Group prices by")
                            .on_value_change(move |id: String| group_id.set(id)),
                    ),
            )
            .child(
                OrderBook::new()
                    .look(Look::new().px_1())
                    .bids(book.bids)
                    .asks(book.asks)
                    .rows(ROWS)
                    .own_prices(own_prices())
                    .label(format!("Order book of {SYMBOL}"))
                    .on_pick(toggle_price),
            )
            .child(
                div()
                    .look(
                        Look::new()
                            .flex()
                            .flex_col()
                            .gap_1p5()
                            .px_4()
                            .pt_3()
                            .pb_3()
                            .text_xs()
                            .line_height(rems(1.0))
                            .tabular(),
                    )
                    .child(
                        div()
                            .look(Look::new().flex().justify_between())
                            .child(
                                div()
                                    .look(Look::new().text_color(theme().success_foreground))
                                    .child(format!("{bid_percent}% bids")),
                            )
                            .child(
                                div()
                                    .look(Look::new().text_color(theme().destructive_ink))
                                    .child(format!("{ask_percent}% asks")),
                            ),
                    )
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .bg(theme().destructive)
                                    .relative()
                                    .h_1()
                                    .w_full()
                                    .overflow_hidden()
                                    .rounded_full(),
                            )
                            .data("aria-hidden", true)
                            .child(div().look(cn([
                                pressure_fill_look(),
                                Look::new().scale_x(share as f32),
                            ]))),
                    ),
            )
            .child(AnimatedSize::new().map(|parent| {
                if own_prices.read().is_empty() {
                    return parent.child(
                        div()
                            .look(
                                Look::new()
                                    .text_color(theme().muted_foreground)
                                    .px_4()
                                    .pb_4()
                                    .text_xs()
                                    .line_height(rems(1.0)),
                            )
                            .child("Press a price to mark a resting order there."),
                    );
                }
                parent.child(
                    div()
                        .look(
                            Look::new()
                                .flex()
                                .flex_wrap()
                                .items_center()
                                .gap_1p5()
                                .px_4()
                                .pb_4(),
                        )
                        .children(own_prices().into_iter().map(|price| {
                            Button::new()
                                .key(price.to_string())
                                .look(Look::new().tabular())
                                .variant(ButtonVariant::Secondary)
                                .size(ButtonSize::Sm)
                                .aria_label(format!("Remove the mark at {}", figure_of(price, 2)))
                                .on_click({
                                    let own_prices = own_prices.clone();
                                    let price = price.clone();
                                    move |_| own_prices.write().retain(|kept| *kept != price)
                                })
                                .child(figure_of(price, 2))
                                .child(XIcon::new().look(Look::new().size_3()))
                        })),
                )
            }))
    }
}
