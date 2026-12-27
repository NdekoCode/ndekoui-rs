use dioxus::prelude::*;
use ndekoui_dioxus::cn;

use self::parts::market::{Book, book_of, listing_of};
use self::parts::panel::{Panel, SIMULATED};
use self::parts::plot::{PLOT_WIDTH, PlotDot, ReadPlot, left_share_of};
use crate::components::live_region::LiveRegion;
use crate::components::order_book::BookLevel;
use crate::components::segments::{Segment, Segments};
use crate::components::sparkline::{compact_of, figure_of, percent_change_of};

const SYMBOL: &str = "NVRA";

const DEPTH: usize = 40;

const HEIGHT: f64 = 220.0;

const HEADROOM: f64 = 1.12;

const SIDE_LINE: &str = "fill-none stroke-[1.5] [stroke-linejoin:round]";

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

#[component]
pub fn Trading09() -> Element {
    let listing = listing_of(SYMBOL);
    let book = use_hook(|| book_of(listing.price, listing.seed, DEPTH));
    let mut reach_id = use_signal(|| "20".to_string());
    let mut active = use_signal(|| None::<usize>);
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
    rsx! {
        Panel {
            title: "{SYMBOL} market depth",
            note: SIMULATED,
            class: "max-w-xl",
            actions: rsx! {
                Segments {
                    value: reach_id(),
                    segments: reach_segments(),
                    label: "Part of the book shown",
                    on_value_change: move |id: String| {
                        active.set(None);
                        reach_id.set(id);
                    },
                }
            },
            div { class: "flex min-h-14 flex-col gap-0.5 px-4 pb-2",
                p { class: "text-[13px] font-medium tabular-nums",
                    {reading.clone().unwrap_or(RESTING_READING.to_string())}
                }
                p { class: "text-muted-foreground text-xs text-pretty tabular-nums",
                    {slippage.unwrap_or(RESTING_SLIPPAGE.to_string())}
                }
            }
            div { class: "px-4",
                ReadPlot {
                    label: "Market depth of {SYMBOL}. Use the arrow keys to read each price.",
                    count,
                    height: HEIGHT,
                    active: active(),
                    on_active: move |index: Option<usize>| active.set(index),
                    svg {
                        "aria-hidden": "true",
                        "viewBox": "0 0 {PLOT_WIDTH} {HEIGHT}",
                        "preserveAspectRatio": "none",
                        class: "absolute inset-0 size-full",
                        path { "d": area_path_of(&points, true), class: "fill-success/12" }
                        path { "d": area_path_of(&points, false), class: "fill-destructive/10" }
                        path {
                            "d": side_path_of(&points, true),
                            "vector-effect": "non-scaling-stroke",
                            class: cn(&[SIDE_LINE, "stroke-success"]),
                        }
                        path {
                            "d": side_path_of(&points, false),
                            "vector-effect": "non-scaling-stroke",
                            class: cn(&[SIDE_LINE, "stroke-destructive"]),
                        }
                    }
                    if let Some(point) = read {
                        PlotDot {
                            left_share: left_share_of(active().unwrap_or(0), count),
                            top: top_of(&point, highest),
                            color: color_of(&point),
                        }
                    }
                }
            }
            div { class: "text-muted-foreground flex justify-between px-4 pt-2 pb-4 text-xs tabular-nums",
                span { {figure_of(first_price, 2)} }
                span { class: "text-foreground font-medium", {figure_of(listing.price, 2)} }
                span { {figure_of(last_price, 2)} }
            }
            div { class: "text-muted-foreground flex justify-between px-4 pb-4 text-xs tabular-nums",
                span { "Bids {bid_total}" }
                span { "Asks {ask_total}" }
            }
            LiveRegion { message: reading.unwrap_or_default() }
        }
    }
}

/// The parts this component shares with others of its category.
pub mod parts;
