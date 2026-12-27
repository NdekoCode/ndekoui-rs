use dioxus::prelude::*;

use self::parts::market::{Noise, date_label_of};
use self::parts::panel::{ILLUSTRATIVE, Panel};
use self::parts::plot::{Bounds, PLOT_WIDTH, PlotDot, ReadPlot, left_share_of, line_of};
use crate::components::live_region::LiveRegion;
use crate::components::segments::{Segment, Segments};
use crate::components::sparkline::{TrendText, signed_percent_of};

const HEIGHT: f64 = 220.0;

const PORTFOLIO_COLOR: &str = "var(--series-1)";

const INDEX_COLOR: &str = "var(--series-2)";

const LINE: &str = "fill-none stroke-2 [stroke-linecap:round] [stroke-linejoin:round]";

const LEGEND: &str = "flex flex-col gap-0.5 tabular-nums";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Range {
    Month,
    Quarter,
    Year,
}

impl Range {
    fn id(self) -> &'static str {
        match self {
            Self::Month => "1M",
            Self::Quarter => "3M",
            Self::Year => "1Y",
        }
    }

    fn from_id(id: &str) -> Self {
        match id {
            "1M" => Self::Month,
            "1Y" => Self::Year,
            _ => Self::Quarter,
        }
    }

    fn points(self) -> usize {
        match self {
            Self::Month => 31,
            Self::Quarter => 46,
            Self::Year => 53,
        }
    }

    fn days_per_point(self) -> usize {
        match self {
            Self::Month => 1,
            Self::Quarter => 2,
            Self::Year => 7,
        }
    }

    fn date_at(self, index: usize) -> String {
        let steps_back = self.points().saturating_sub(index + 1);
        date_label_of(steps_back * self.days_per_point())
    }
}

fn range_segments() -> Vec<Segment> {
    vec![
        Segment::new("1M", "1M"),
        Segment::new("3M", "3M"),
        Segment::new("1Y", "1Y"),
    ]
}

#[derive(Clone, Debug, PartialEq)]
struct Returns {
    portfolio: Vec<f64>,
    index: Vec<f64>,
}

fn returns_of(range: Range) -> Returns {
    let count = range.points();
    let wildness = (range.days_per_point() as f64).sqrt();
    let mut noise = Noise::new(90 + count as u32);
    let mut portfolio = vec![0.0];
    let mut index = vec![0.0];
    let mut own = 0.0;
    let mut market = 0.0;
    for _ in 1..count {
        let shared = noise.swing() * 0.7 * wildness;
        let extra = noise.swing() * 0.5 * wildness;
        market += shared + 0.05 * wildness;
        own += shared * 1.1 + extra + 0.08 * wildness;
        portfolio.push(own);
        index.push(market);
    }
    Returns { portfolio, index }
}

fn bounds_of(returns: &Returns) -> Bounds {
    Bounds::of(&[&returns.portfolio, &returns.index])
}

fn value_at(values: &[f64], index: usize) -> f64 {
    values.get(index).copied().unwrap_or(0.0)
}

fn gap_words_of(gap: f64) -> String {
    let size = gap.abs();
    if gap >= 0.0 {
        return format!("{size:.2} points ahead of the index");
    }
    format!("{size:.2} points behind the index")
}

fn date_words_of(range: Range, active: Option<usize>) -> String {
    let Some(index) = active else {
        let start = range.date_at(0);
        return format!("Since {start}");
    };
    range.date_at(index)
}

fn spoken_of(range: Range, returns: &Returns, active: Option<usize>) -> String {
    let Some(index) = active else {
        return String::new();
    };
    let date = range.date_at(index);
    let own = signed_percent_of(value_at(&returns.portfolio, index));
    let market = signed_percent_of(value_at(&returns.index, index));
    format!("{date}: portfolio {own}, index {market}")
}

fn dot_style_of(color: &str) -> String {
    format!("background-color:{color}")
}

#[component]
fn LegendFigure(name: &'static str, color: &'static str, value: f64) -> Element {
    rsx! {
        div { class: LEGEND,
            span { class: "text-muted-foreground flex items-center gap-1.5 text-xs",
                span { "aria-hidden": "true", class: "size-2 rounded-full", style: dot_style_of(color) }
                "{name}"
            }
            TrendText { value, class: "text-base font-semibold" }
        }
    }
}

#[component]
pub fn Trading15() -> Element {
    let mut range = use_signal(|| Range::Quarter);
    let mut active = use_signal(|| None::<usize>);
    let returns = use_memo(move || returns_of(range()));
    let shown = returns();
    let count = shown.portfolio.len();
    let bounds = bounds_of(&shown);
    let read_index = active().unwrap_or(count.saturating_sub(1));
    let own = value_at(&shown.portfolio, read_index);
    let market = value_at(&shown.index, read_index);
    let zero_top = bounds.top_of(0.0, HEIGHT);
    let left_share = left_share_of(read_index, count);
    rsx! {
        Panel {
            title: "Performance",
            note: ILLUSTRATIVE,
            class: "max-w-2xl",
            actions: rsx! {
                Segments {
                    value: range().id(),
                    segments: range_segments(),
                    label: "Period",
                    on_value_change: move |id: String| {
                        active.set(None);
                        range.set(Range::from_id(&id));
                    },
                }
            },
            div { class: "flex flex-wrap items-end gap-x-6 gap-y-3 px-4 pb-3",
                LegendFigure { name: "Your portfolio", color: PORTFOLIO_COLOR, value: own }
                LegendFigure { name: "Halden 100 index", color: INDEX_COLOR, value: market }
                p { class: "text-muted-foreground ms-auto text-end text-xs tabular-nums",
                    span { class: "text-foreground block font-medium", {gap_words_of(own - market)} }
                    {date_words_of(range(), active())}
                }
            }
            div { class: "px-4",
                ReadPlot {
                    label: "Portfolio against the index. Use the arrow keys to read each date.",
                    count,
                    height: HEIGHT,
                    active: active(),
                    on_active: move |index: Option<usize>| active.set(index),
                    span {
                        "aria-hidden": "true",
                        class: "border-border absolute inset-x-0 border-t border-dashed",
                        style: "top:{zero_top:.1}px",
                    }
                    svg {
                        "aria-hidden": "true",
                        "viewBox": "0 0 {PLOT_WIDTH} {HEIGHT}",
                        "preserveAspectRatio": "none",
                        class: "absolute inset-0 size-full",
                        path {
                            "d": line_of(&shown.index, bounds, HEIGHT),
                            "vector-effect": "non-scaling-stroke",
                            class: LINE,
                            style: "stroke:{INDEX_COLOR}",
                        }
                        path {
                            "d": line_of(&shown.portfolio, bounds, HEIGHT),
                            "vector-effect": "non-scaling-stroke",
                            class: LINE,
                            style: "stroke:{PORTFOLIO_COLOR}",
                        }
                    }
                    if active().is_some() {
                        PlotDot { left_share, top: bounds.top_of(market, HEIGHT), color: INDEX_COLOR }
                        PlotDot { left_share, top: bounds.top_of(own, HEIGHT), color: PORTFOLIO_COLOR }
                    }
                }
            }
            div { class: "text-muted-foreground flex justify-between px-4 pt-2 pb-4 text-xs tabular-nums",
                span { {range().date_at(0)} }
                span { {range().date_at(count.saturating_sub(1))} }
            }
            LiveRegion { message: spoken_of(range(), &shown, active()) }
        }
    }
}

/// The parts this component shares with others of its category.
pub mod parts;
