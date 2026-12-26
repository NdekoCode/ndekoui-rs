use leptos::prelude::*;
use ndekoui_leptos::cn;

use super::parts::market::{Book, book_of, listing_of};
use super::parts::panel::{Panel, SIMULATED};
use super::parts::plot::{PLOT_WIDTH, PlotDot, ReadPlot, left_share_of};
use crate::components::ui::live_region::LiveRegion;
use crate::components::ui::order_book::BookLevel;
use crate::components::ui::segments::{Segment, Segments};
use crate::components::ui::sparkline::{compact_of, figure_of, percent_change_of};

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
pub fn Trading09() -> impl IntoView {
    let listing = listing_of(SYMBOL);
    let book = StoredValue::new(book_of(listing.price, listing.seed, DEPTH));
    let reach_id = RwSignal::new("20".to_string());
    let active = RwSignal::new(None::<usize>);
    let points = Memo::new(move |_| {
        let reach = reach_id.with(|id| reach_from(id));
        book.with_value(|book| points_of(book, reach))
    });
    let count = Signal::derive(move || points.with(Vec::len));
    let read = Memo::new(move |_| {
        let index = active.get()?;
        points.with(|points| points.get(index).copied())
    });
    let reading = Memo::new(move |_| read.with(|point| point.as_ref().map(reading_of)));
    let shown_reading = move || reading.get().unwrap_or(RESTING_READING.to_string());
    let shown_slippage = move || {
        let slippage = read.with(|point| point.as_ref().map(slippage_of));
        slippage.unwrap_or(RESTING_SLIPPAGE.to_string())
    };
    let spoken = Signal::derive(move || reading.get().unwrap_or_default());
    let first_price = move || {
        let price = points.with(|points| points.first().map_or(0.0, |point| point.price));
        figure_of(price, 2)
    };
    let last_price = move || {
        let price = points.with(|points| points.last().map_or(0.0, |point| point.price));
        figure_of(price, 2)
    };
    let bid_total = move || {
        let total = points.with(|points| points.first().map_or(0.0, |point| point.total));
        compact_of(total)
    };
    let ask_total = move || {
        let total = points.with(|points| points.last().map_or(0.0, |point| point.total));
        compact_of(total)
    };
    let dot = move || {
        let point = read.get()?;
        let index = active.get().unwrap_or(0);
        let left_share = left_share_of(index, count.get());
        let top = points.with(|points| top_of(&point, highest_of(points)));
        Some(view! { <PlotDot left_share=left_share top=top color=color_of(&point) /> })
    };
    let change_reach = move |id: String| {
        active.set(None);
        reach_id.set(id);
    };
    view! {
        <Panel
            title=format!("{SYMBOL} market depth")
            note=SIMULATED
            class="max-w-xl"
            actions=move || {
                view! {
                    <Segments
                        value=reach_id
                        segments=reach_segments()
                        label="Part of the book shown"
                        on_value_change=change_reach
                    />
                }
            }
        >
            <div class="flex min-h-14 flex-col gap-0.5 px-4 pb-2">
                <p class="text-[13px] font-medium tabular-nums">{shown_reading}</p>
                <p class="text-muted-foreground text-xs text-pretty tabular-nums">
                    {shown_slippage}
                </p>
            </div>
            <div class="px-4">
                <ReadPlot
                    label=format!(
                        "Market depth of {SYMBOL}. Use the arrow keys to read each price.",
                    )
                    count=count
                    height=HEIGHT
                    active=active
                    on_active={move |index: Option<usize>| active.set(index)}
                >
                    <svg
                        aria-hidden="true"
                        viewBox=format!("0 0 {PLOT_WIDTH} {HEIGHT}")
                        preserveAspectRatio="none"
                        class="absolute inset-0 size-full"
                    >
                        <path
                            d=move || points.with(|points| area_path_of(points, true))
                            class="fill-success/12"
                        />
                        <path
                            d=move || points.with(|points| area_path_of(points, false))
                            class="fill-destructive/10"
                        />
                        <path
                            d=move || points.with(|points| side_path_of(points, true))
                            vector-effect="non-scaling-stroke"
                            class=cn(&[SIDE_LINE, "stroke-success"])
                        />
                        <path
                            d=move || points.with(|points| side_path_of(points, false))
                            vector-effect="non-scaling-stroke"
                            class=cn(&[SIDE_LINE, "stroke-destructive"])
                        />
                    </svg>
                    {dot}
                </ReadPlot>
            </div>
            <div class="text-muted-foreground flex justify-between px-4 pt-2 pb-4 text-xs tabular-nums">
                <span>{first_price}</span>
                <span class="text-foreground font-medium">{figure_of(listing.price, 2)}</span>
                <span>{last_price}</span>
            </div>
            <div class="text-muted-foreground flex justify-between px-4 pb-4 text-xs tabular-nums">
                <span>"Bids " {bid_total}</span>
                <span>"Asks " {ask_total}</span>
            </div>
            <LiveRegion message=spoken />
        </Panel>
    }
}
