use gpui::Role;
use ndekoui_gpui::prelude::*;

use crate::components::ui::sparkline::{compact_of, figure_of, money_of};

use super::live::Quote;
use super::market::{Interval, Listing, candles_of};
use super::panel::{FigureRow, ILLUSTRATIVE, Panel, SIMULATED};

fn rail_look() -> Look {
    Look::new()
        .bg(theme().foreground.opacity(0.08))
        .relative()
        .h_1p5()
        .w_full()
        .rounded_full()
}

fn mark_look() -> Look {
    Look::new()
        .bg(theme().foreground)
        .ring(px(2.0), theme().card)
        .absolute()
        .top_1_2()
        .left_0()
        .size_3()
        .translate(relative(-0.5), relative(-0.5))
        .rounded_full()
        .transition(Moves::SIZE, 300, Curve::OutStrong)
        .motion_reduce(|look| look.no_transition())
}

#[derive(Clone, Copy, Debug, PartialEq)]
struct Extent {
    low: f64,
    high: f64,
}

impl Extent {
    fn holding(self, price: f64) -> Self {
        Self {
            low: self.low.min(price),
            high: self.high.max(price),
        }
    }
}

fn extent_of(listing: &Listing, interval: Interval, count: usize) -> Extent {
    let candles = candles_of(listing, interval, count);
    let start = Extent {
        low: listing.price,
        high: listing.price,
    };
    let mut extent = start;
    for candle in candles {
        extent = extent.holding(candle.low);
        extent = extent.holding(candle.high);
    }
    extent
}

fn mark_style_of(extent: Extent, price: f64) -> Look {
    let span = (extent.high - extent.low).max(0.01);
    let left = (price - extent.low) / span * 100.0;
    Look::new().left(relative(left as f32 / 100.0))
}

fn range_words_of(extent: Extent, price: f64) -> String {
    let low = figure_of(extent.low, 2);
    let high = figure_of(extent.high, 2);
    let price = figure_of(price, 2);
    format!("From {low} to {high}, now {price}")
}

fn worth_of(listing: &Listing, price: f64) -> String {
    let shares = listing.volume * 42.0;
    let worth = compact_of(shares * price);
    format!("${worth}")
}

fn earnings_of(listing: &Listing) -> f64 {
    let ratio = 14.0 + f64::from(listing.seed % 17);
    listing.previous / ratio
}

pub fn about_of(symbol: &str) -> &'static str {
    match symbol {
        "KAIO" => "Builds cranes and carts that work a port without a driver.",
        "LMRA" => "Grinds lenses for hospital scanners and film cameras.",
        "ORTL" => "Runs small satellites that carry calls for ships and farms.",
        "NVRA" => "Owns wind farms and the lines that bring their power to town.",
        "FRNW" => "Makes bread, soup and ready meals for grocers.",
        "SLTA" => "Sells home tests and the service that reads them.",
        "QLLN" => "Turns old boxes into new paper at four mills.",
        "TDWL" => "Moves containers along the coast on short routes.",
        "BRKN" => "Builds and repairs small wooden houses.",
        _ => "Makes rail wagons and the brakes that stop them.",
    }
}

struct RangeBar {
    key: Key,
    label: &'static str,
    extent: Extent,
    price: f64,
}

component!(RangeBar);

impl RangeBar {
    #[track_caller]
    pub fn new(extent: Extent) -> Self {
        Self {
            key: Key::here(),
            label: "",
            extent,
            price: 0.0,
        }
    }

    pub fn label(mut self, label: &'static str) -> Self {
        self.label = label;
        self
    }

    pub fn price(mut self, price: f64) -> Self {
        self.price = price;
        self
    }
}

impl RenderOnce for RangeBar {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self {
            label,
            extent,
            price,
            ..
        } = self;

        let extent = extent.holding(price);
        div()
            .look(Look::new().flex().flex_col().gap_2())
            .child(
                div()
                    .look(
                        Look::new()
                            .flex()
                            .justify_between()
                            .text_xs()
                            .line_height(rems(1.0))
                            .tabular(),
                    )
                    .child(
                        div()
                            .look(Look::new().text_color(theme().muted_foreground))
                            .child(figure_of(extent.low, 2)),
                    )
                    .child(
                        div()
                            .look(Look::new().font_weight(FontWeight::MEDIUM))
                            .child(label),
                    )
                    .child(
                        div()
                            .look(Look::new().text_color(theme().muted_foreground))
                            .child(figure_of(extent.high, 2)),
                    ),
            )
            .child(
                div()
                    .look(rail_look())
                    .role(Role::Image)
                    .aria_label(range_words_of(extent, price))
                    .child(div().look(cn([mark_look(), mark_style_of(extent, price)]))),
            )
    }
}

pub struct Facts {
    key: Key,
    quote: Quote,
}

component!(Facts);

#[allow(dead_code)]
impl Facts {
    #[track_caller]
    pub fn new(quote: Quote) -> Self {
        Self {
            key: Key::here(),
            quote,
        }
    }
}

impl RenderOnce for Facts {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { quote, .. } = self;

        let listing = quote.listing;
        let day = extent_of(listing, Interval::FiveMinutes, 78);
        let year = extent_of(listing, Interval::Week, 52);
        let earnings = earnings_of(listing);
        Panel::new().title("Key figures").note(SIMULATED).child(
            div()
                .look(
                    Look::new()
                        .grid()
                        .gap_x_8()
                        .gap_y_4()
                        .px_4()
                        .pb_4()
                        .at_container(px(576.0), |look| look.grid_cols(2)),
                )
                .child(RangeBar::new(day).label("Today").price(quote.price))
                .child(RangeBar::new(year).label("52 weeks").price(quote.price))
                .child(
                    div()
                        .look(Look::new().flex().flex_col())
                        .child(
                            FigureRow::new()
                                .label("Previous close")
                                .child(figure_of(listing.previous, 2)),
                        )
                        .child(
                            FigureRow::new()
                                .label("Volume")
                                .child(compact_of(listing.volume)),
                        ),
                )
                .child(
                    div()
                        .look(Look::new().flex().flex_col())
                        .child(
                            FigureRow::new()
                                .label("Company worth")
                                .child(worth_of(listing, quote.price)),
                        )
                        .child(
                            FigureRow::new()
                                .label("Earned per share")
                                .child(money_of(earnings)),
                        ),
                ),
        )
    }
}

pub struct About {
    key: Key,
    listing: &'static Listing,
}

component!(About);

#[allow(dead_code)]
impl About {
    #[track_caller]
    pub fn new(listing: &'static Listing) -> Self {
        Self {
            key: Key::here(),
            listing,
        }
    }
}

impl RenderOnce for About {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { listing, .. } = self;

        Panel::new()
            .title(format!("About {}", listing.name))
            .note(ILLUSTRATIVE)
            .child(
                div()
                    .look(
                        Look::new()
                            .text_color(theme().muted_foreground)
                            .px_4()
                            .pb_4()
                            .text_size(px(13.0))
                            .line_height(rems(1.25)),
                    )
                    .child(about_of(listing.symbol)),
            )
    }
}
