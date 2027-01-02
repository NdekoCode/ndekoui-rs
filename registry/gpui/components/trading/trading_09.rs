use ndekoui_gpui::paint;
use ndekoui_gpui::prelude::*;

use crate::components::ui::live_region::LiveRegion;
use crate::components::ui::order_book::BookLevel;
use crate::components::ui::segments::{Segment, Segments};
use crate::components::ui::sparkline::{compact_of, figure_of, percent_change_of};

use super::parts::market::{Book, book_of, listing_of};
use super::parts::panel::{Panel, SIMULATED};
use super::parts::plot::{PLOT_WIDTH, PlotDot, ReadPlot, left_share_of};

const SYMBOL: &str = "NVRA";

const DEPTH: usize = 40;

const HEIGHT: f64 = 220.0;

const HEADROOM: f64 = 1.12;

fn side_line_look() -> Look {
    Look::new().fill_none().stroke_width(px(1.5))
}

#[derive(Clone, Copy, Debug, PartialEq)]
struct DepthPoint {
    price: f64,
    total: f64,
    paid: f64,
    is_bid: bool,
}

fn summed_points_of(levels: &[BookLevel], is_bid: bool) -> Vec<DepthPoint> {
    let mut total = 0.0;
    let mut paid = 0.0;
    let mut points = Vec::with_capacity(levels.len());
    for level in levels {
        total += level.size;
        paid += level.size * level.price;
        points.push(DepthPoint {
            price: level.price,
            total,
            paid,
            is_bid,
        });
    }
    points
}

fn points_of(book: &Book, reach: usize) -> Vec<DepthPoint> {
    let bids = book.bids.get(..reach).unwrap_or(&book.bids);
    let asks = book.asks.get(..reach).unwrap_or(&book.asks);
    let mut points = summed_points_of(bids, true);
    points.reverse();
    points.extend(summed_points_of(asks, false));
    points
}

fn highest_of(points: &[DepthPoint]) -> f64 {
    let mut highest = 1.0_f64;
    for point in points {
        highest = highest.max(point.total);
    }
    highest * HEADROOM
}

fn top_of(point: &DepthPoint, highest: f64) -> f64 {
    let share = point.total / highest;
    HEIGHT - share * HEIGHT
}

fn side_path_of(points: &[DepthPoint], is_bid: bool) -> String {
    let highest = highest_of(points);
    let count = points.len();
    let mut path = String::new();
    for (index, point) in points.iter().enumerate() {
        if point.is_bid != is_bid {
            continue;
        }
        let x = left_share_of(index, count) * PLOT_WIDTH;
        let y = top_of(point, highest);
        if path.is_empty() {
            let start = format!("M{x:.1} {y:.1}");
            path.push_str(&start);
            continue;
        }
        let step = format!("H{x:.1}V{y:.1}");
        path.push_str(&step);
    }
    path
}

fn area_path_of(points: &[DepthPoint], is_bid: bool) -> String {
    let line = side_path_of(points, is_bid);
    let count = points.len();
    let first = points.iter().position(|point| point.is_bid == is_bid);
    let start = first.unwrap_or(0);
    let start_x = left_share_of(start, count) * PLOT_WIDTH;
    format!("{line}V{HEIGHT}H{start_x:.1}Z")
}

fn reach_segments() -> Vec<Segment> {
    vec![
        Segment::new("10", "Near"),
        Segment::new("20", "Wider"),
        Segment::new("40", "Whole book"),
    ]
}

fn reach_from(id: &str) -> usize {
    id.parse::<usize>().unwrap_or(20)
}

fn color_of(point: &DepthPoint) -> &'static str {
    if point.is_bid {
        return "var(--success)";
    }
    "var(--destructive)"
}

fn reading_of(point: &DepthPoint) -> String {
    let shares = figure_of(point.total, 0);
    let price = figure_of(point.price, 2);
    if point.is_bid {
        return format!("{shares} shares wanted at {price} or higher");
    }
    format!("{shares} shares offered at {price} or lower")
}

fn slippage_of(point: &DepthPoint) -> String {
    let middle = listing_of(SYMBOL).price;
    let average = point.paid / point.total.max(1.0);
    let slip = percent_change_of(middle, average).abs();
    let average_text = figure_of(average, 2);
    format!("Taking them all fills near {average_text}, {slip:.2}% from the middle")
}

const RESTING_READING: &str = "Point at the curve, or use the arrow keys";

const RESTING_SLIPPAGE: &str = "It adds up the shares waiting between the middle and that price.";

pub struct Trading09 {
    key: Key,
}

component!(Trading09);
ndekoui_gpui::default_new!(Trading09);

#[allow(dead_code)]
impl Trading09 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Trading09 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let listing = listing_of(SYMBOL);
        let book = use_hook(window, cx, || book_of(listing.price, listing.seed, DEPTH));
        let reach_id = use_signal(window, cx, || "20".to_string());
        let active = use_signal(window, cx, || None::<usize>);
        let points = points_of(&book, reach_from(&reach_id.read()));
        let count = points.len();
        let highest = highest_of(&points);
        let read = active().and_then(|index| points.get(index).copied());
        let reading = read.as_ref().map(reading_of);
        let slippage = read.as_ref().map(slippage_of);
        let first_price = points.first().map_or(0.0, |point| point.price);
        let last_price = points.last().map_or(0.0, |point| point.price);
        let bid_total = compact_of(points.first().map_or(0.0, |point| point.total));
        let ask_total = compact_of(points.last().map_or(0.0, |point| point.total));
        Panel::new()
            .look(Look::new().max_w(rems(36.0)))
            .title(format!("{SYMBOL} market depth"))
            .note(SIMULATED)
            .actions(
                Segments::new()
                    .value(reach_id())
                    .segments(reach_segments())
                    .label("Part of the book shown")
                    .on_value_change({
                        let active = active.clone();
                        move |id: String| {
                            active.set(None);
                            reach_id.set(id);
                        }
                    })
                    .into_any_element(),
            )
            .child(
                div()
                    .look(
                        Look::new()
                            .flex()
                            .min_h(rems(3.5))
                            .flex_col()
                            .gap_0p5()
                            .px_4()
                            .pb_2(),
                    )
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .text_size(px(13.0))
                                    .font_weight(FontWeight::MEDIUM)
                                    .tabular(),
                            )
                            .child(reading.clone().unwrap_or(RESTING_READING.to_string())),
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
                            .child(slippage.unwrap_or(RESTING_SLIPPAGE.to_string())),
                    ),
            )
            .child(
                div().look(Look::new().px_4()).child(
                    ReadPlot::new()
                        .label(format!(
                            "Market depth of {SYMBOL}. Use the arrow keys to read each price."
                        ))
                        .count(count)
                        .height(HEIGHT)
                        .when_some(active(), |parent, active| parent.active(active))
                        .on_active({
                            let active = active.clone();
                            move |index: Option<usize>| active.set(index)
                        })
                        .child(
                            paint::vector(PLOT_WIDTH as f32, HEIGHT as f32)
                                .look(Look::new().absolute().inset_0().size_full())
                                .data("aria-hidden", true)
                                .stretched()
                                .shape(
                                    paint::path(&area_path_of(&points, true))
                                        .look(Look::new().fill(theme().success.opacity(0.12))),
                                )
                                .shape(
                                    paint::path(&area_path_of(&points, false))
                                        .look(Look::new().fill(theme().destructive.opacity(0.1))),
                                )
                                .shape(
                                    paint::path(&side_path_of(&points, true))
                                        .look(cn([
                                            side_line_look(),
                                            Look::new().stroke(theme().success),
                                        ]))
                                        .attribute("vector-effect", "non-scaling-stroke"),
                                )
                                .shape(
                                    paint::path(&side_path_of(&points, false))
                                        .look(cn([
                                            side_line_look(),
                                            Look::new().stroke(theme().destructive),
                                        ]))
                                        .attribute("vector-effect", "non-scaling-stroke"),
                                ),
                        )
                        .when_some(read, |parent, point| {
                            parent.child(
                                PlotDot::new()
                                    .left_share(left_share_of(active().unwrap_or(0), count))
                                    .top(top_of(&point, highest))
                                    .color(color_of(&point)),
                            )
                        }),
                ),
            )
            .child(
                div()
                    .look(
                        Look::new()
                            .text_color(theme().muted_foreground)
                            .flex()
                            .justify_between()
                            .px_4()
                            .pt_2()
                            .pb_4()
                            .text_xs()
                            .line_height(rems(1.0))
                            .tabular(),
                    )
                    .child(div().child(figure_of(first_price, 2)))
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .text_color(theme().foreground)
                                    .font_weight(FontWeight::MEDIUM),
                            )
                            .child(figure_of(listing.price, 2)),
                    )
                    .child(div().child(figure_of(last_price, 2))),
            )
            .child(
                div()
                    .look(
                        Look::new()
                            .text_color(theme().muted_foreground)
                            .flex()
                            .justify_between()
                            .px_4()
                            .pb_4()
                            .text_xs()
                            .line_height(rems(1.0))
                            .tabular(),
                    )
                    .child(div().child(format!("Bids {bid_total}")))
                    .child(div().child(format!("Asks {ask_total}"))),
            )
            .child(LiveRegion::new().message(reading.unwrap_or_default()))
    }
}
