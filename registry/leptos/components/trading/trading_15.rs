use leptos::prelude::*;

use super::parts::market::{Noise, date_label_of};
use super::parts::panel::{ILLUSTRATIVE, Panel};
use super::parts::plot::{Bounds, PLOT_WIDTH, PlotDot, ReadPlot, left_share_of, line_of};
use crate::components::ui::live_region::LiveRegion;
use crate::components::ui::segments::{Segment, Segments};
use crate::components::ui::sparkline::{TrendText, signed_percent_of};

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
fn LegendFigure(
    name: &'static str,
    color: &'static str,
    #[prop(into)] value: Signal<f64>,
) -> impl IntoView {
    view! {
        <div class=LEGEND>
            <span class="text-muted-foreground flex items-center gap-1.5 text-xs">
                <span
                    aria-hidden="true"
                    class="size-2 rounded-full"
                    style=dot_style_of(color)
                ></span>
                {name}
            </span>
            <TrendText value=value class="text-base font-semibold" />
        </div>
    }
}

#[component]
pub fn Trading15() -> impl IntoView {
    let range = RwSignal::new(Range::Quarter);
    let active = RwSignal::new(None::<usize>);
    let returns = Memo::new(move |_| returns_of(range.get()));
    let bounds = Memo::new(move |_| returns.with(bounds_of));
    let count = Signal::derive(move || returns.with(|returns| returns.portfolio.len()));
    let read_index = move || {
        let last_index = count.get().saturating_sub(1);
        active.get().unwrap_or(last_index)
    };
    let own = Signal::derive(move || {
        let index = read_index();
        returns.with(|returns| value_at(&returns.portfolio, index))
    });
    let market = Signal::derive(move || {
        let index = read_index();
        returns.with(|returns| value_at(&returns.index, index))
    });
    let gap = move || gap_words_of(own.get() - market.get());
    let date = move || date_words_of(range.get(), active.get());
    let first_date = move || range.get().date_at(0);
    let last_date = move || range.get().date_at(count.get().saturating_sub(1));
    let left_share = Signal::derive(move || left_share_of(read_index(), count.get()));
    let own_top = Signal::derive(move || bounds.get().top_of(own.get(), HEIGHT));
    let market_top = Signal::derive(move || bounds.get().top_of(market.get(), HEIGHT));
    let zero_style = move || {
        let top = bounds.get().top_of(0.0, HEIGHT);
        format!("top:{top:.1}px")
    };
    let own_line =
        move || returns.with(|returns| line_of(&returns.portfolio, bounds.get(), HEIGHT));
    let market_line = move || returns.with(|returns| line_of(&returns.index, bounds.get(), HEIGHT));
    let spoken = Signal::derive(move || {
        let range = range.get();
        let active = active.get();
        returns.with(|returns| spoken_of(range, returns, active))
    });
    let range_id = Signal::derive(move || range.get().id().to_string());
    let change_range = move |id: String| {
        active.set(None);
        range.set(Range::from_id(&id));
    };
    view! {
        <Panel
            title="Performance"
            note=ILLUSTRATIVE
            class="max-w-2xl"
            actions=move || {
                view! {
                    <Segments
                        value=range_id
                        segments=range_segments()
                        label="Period"
                        on_value_change=change_range
                    />
                }
            }
        >
            <div class="flex flex-wrap items-end gap-x-6 gap-y-3 px-4 pb-3">
                <LegendFigure name="Your portfolio" color=PORTFOLIO_COLOR value=own />
                <LegendFigure name="Halden 100 index" color=INDEX_COLOR value=market />
                <p class="text-muted-foreground ms-auto text-end text-xs tabular-nums">
                    <span class="text-foreground block font-medium">{gap}</span>
                    {date}
                </p>
            </div>
            <div class="px-4">
                <ReadPlot
                    label="Portfolio against the index. Use the arrow keys to read each date."
                    count=count
                    height=HEIGHT
                    active=active
                    on_active={move |index: Option<usize>| active.set(index)}
                >
                    <span
                        aria-hidden="true"
                        class="border-border absolute inset-x-0 border-t border-dashed"
                        style=zero_style
                    ></span>
                    <svg
                        aria-hidden="true"
                        viewBox=format!("0 0 {PLOT_WIDTH} {HEIGHT}")
                        preserveAspectRatio="none"
                        class="absolute inset-0 size-full"
                    >
                        <path
                            d=market_line
                            vector-effect="non-scaling-stroke"
                            class=LINE
                            style=format!("stroke:{INDEX_COLOR}")
                        />
                        <path
                            d=own_line
                            vector-effect="non-scaling-stroke"
                            class=LINE
                            style=format!("stroke:{PORTFOLIO_COLOR}")
                        />
                    </svg>
                    <Show when=move || active.get().is_some()>
                        <PlotDot left_share=left_share top=market_top color=INDEX_COLOR />
                        <PlotDot left_share=left_share top=own_top color=PORTFOLIO_COLOR />
                    </Show>
                </ReadPlot>
            </div>
            <div class="text-muted-foreground flex justify-between px-4 pt-2 pb-4 text-xs tabular-nums">
                <span>{first_date}</span>
                <span>{last_date}</span>
            </div>
            <LiveRegion message=spoken />
        </Panel>
    }
}
