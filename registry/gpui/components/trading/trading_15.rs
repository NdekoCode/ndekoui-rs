use ndekoui_gpui::css::css_color;
use ndekoui_gpui::paint;
use ndekoui_gpui::prelude::*;

use crate::components::ui::live_region::LiveRegion;
use crate::components::ui::segments::{Segment, Segments};
use crate::components::ui::sparkline::{TrendText, signed_percent_of};

use super::parts::market::{Noise, date_label_of};
use super::parts::panel::{ILLUSTRATIVE, Panel};
use super::parts::plot::{Bounds, PLOT_WIDTH, PlotDot, ReadPlot, left_share_of, line_of};

const HEIGHT: f64 = 220.0;

const PORTFOLIO_COLOR: &str = "var(--series-1)";

const INDEX_COLOR: &str = "var(--series-2)";

fn line_look() -> Look {
    Look::new().fill_none().stroke_width(px(2.0))
}

fn legend_look() -> Look {
    Look::new().flex().flex_col().gap_0p5().tabular()
}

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

fn dot_style_of(color: &str) -> Look {
    Look::new().bg(css_color(color))
}

struct LegendFigure {
    key: Key,
    name: &'static str,
    color: &'static str,
    value: f64,
}

component!(LegendFigure);

impl LegendFigure {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            name: "",
            color: "",
            value: 0.0,
        }
    }

    pub fn name(mut self, name: &'static str) -> Self {
        self.name = name;
        self
    }

    pub fn color(mut self, color: &'static str) -> Self {
        self.color = color;
        self
    }

    pub fn value(mut self, value: f64) -> Self {
        self.value = value;
        self
    }
}

impl RenderOnce for LegendFigure {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self {
            name, color, value, ..
        } = self;

        div()
            .look(legend_look())
            .child(
                div()
                    .look(
                        Look::new()
                            .text_color(theme().muted_foreground)
                            .flex()
                            .items_center()
                            .gap_1p5()
                            .text_xs()
                            .line_height(rems(1.0)),
                    )
                    .child(
                        div()
                            .look(cn([
                                Look::new().size_2().rounded_full(),
                                dot_style_of(color),
                            ]))
                            .data("aria-hidden", true),
                    )
                    .child(name),
            )
            .child(
                TrendText::new()
                    .look(
                        Look::new()
                            .text_base()
                            .line_height(rems(1.5))
                            .font_weight(FontWeight::SEMIBOLD),
                    )
                    .value(value),
            )
    }
}

pub struct Trading15 {
    key: Key,
}

component!(Trading15);
ndekoui_gpui::default_new!(Trading15);

#[allow(dead_code)]
impl Trading15 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Trading15 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let range = use_signal(window, cx, || Range::Quarter);
        let active = use_signal(window, cx, || None::<usize>);
        let returns = use_memo(window, cx, {
            let range = range.clone();
            move || returns_of(range())
        });
        let shown = returns();
        let count = shown.portfolio.len();
        let bounds = bounds_of(&shown);
        let read_index = active().unwrap_or(count.saturating_sub(1));
        let own = value_at(&shown.portfolio, read_index);
        let market = value_at(&shown.index, read_index);
        let zero_top = bounds.top_of(0.0, HEIGHT);
        let left_share = left_share_of(read_index, count);
        Panel::new()
            .look(Look::new().max_w(rems(42.0)))
            .title("Performance")
            .note(ILLUSTRATIVE)
            .actions(
                Segments::new()
                    .value(range().id())
                    .segments(range_segments())
                    .label("Period")
                    .on_value_change({
                        let active = active.clone();
                        let range = range.clone();
                        move |id: String| {
                            active.set(None);
                            range.set(Range::from_id(&id));
                        }
                    })
                    .into_any_element(),
            )
            .child(
                div()
                    .look(
                        Look::new()
                            .flex()
                            .flex_wrap()
                            .items_end()
                            .gap_x_6()
                            .gap_y_3()
                            .px_4()
                            .pb_3(),
                    )
                    .child(
                        LegendFigure::new()
                            .name("Your portfolio")
                            .color(PORTFOLIO_COLOR)
                            .value(own),
                    )
                    .child(
                        LegendFigure::new()
                            .name("Halden 100 index")
                            .color(INDEX_COLOR)
                            .value(market),
                    )
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .text_color(theme().muted_foreground)
                                    .ml_auto()
                                    .text_right()
                                    .text_xs()
                                    .line_height(rems(1.0))
                                    .tabular(),
                            )
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .text_color(theme().foreground)
                                            .block()
                                            .w_full()
                                            .font_weight(FontWeight::MEDIUM),
                                    )
                                    .child(gap_words_of(own - market)),
                            )
                            .child(date_words_of(range(), active())),
                    ),
            )
            .child(
                div().look(Look::new().px_4()).child(
                    ReadPlot::new()
                        .label("Portfolio against the index. Use the arrow keys to read each date.")
                        .count(count)
                        .height(HEIGHT)
                        .when_some(active(), |parent, active| parent.active(active))
                        .on_active({
                            let active = active.clone();
                            move |index: Option<usize>| active.set(index)
                        })
                        .child(
                            div()
                                .look(cn([
                                    Look::new()
                                        .border_color(theme().border)
                                        .absolute()
                                        .left_0()
                                        .right_0()
                                        .border_t_1()
                                        .border_dashed(),
                                    Look::new().top(px(zero_top as f32)),
                                ]))
                                .data("aria-hidden", true),
                        )
                        .child(
                            paint::vector(PLOT_WIDTH as f32, HEIGHT as f32)
                                .look(Look::new().absolute().inset_0().size_full())
                                .data("aria-hidden", true)
                                .stretched()
                                .shape(
                                    paint::path(&line_of(&shown.index, bounds, HEIGHT))
                                        .look(cn([
                                            line_look(),
                                            Look::new().stroke(css_color(INDEX_COLOR)),
                                        ]))
                                        .attribute("vector-effect", "non-scaling-stroke"),
                                )
                                .shape(
                                    paint::path(&line_of(&shown.portfolio, bounds, HEIGHT))
                                        .look(cn([
                                            line_look(),
                                            Look::new().stroke(css_color(PORTFOLIO_COLOR)),
                                        ]))
                                        .attribute("vector-effect", "non-scaling-stroke"),
                                ),
                        )
                        .when(active().is_some(), |parent| {
                            parent
                                .child(
                                    PlotDot::new()
                                        .left_share(left_share)
                                        .top(bounds.top_of(market, HEIGHT))
                                        .color(INDEX_COLOR),
                                )
                                .child(
                                    PlotDot::new()
                                        .left_share(left_share)
                                        .top(bounds.top_of(own, HEIGHT))
                                        .color(PORTFOLIO_COLOR),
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
                    .child(div().child(range().date_at(0)))
                    .child(div().child(range().date_at(count.saturating_sub(1)))),
            )
            .child(LiveRegion::new().message(spoken_of(range(), &shown, active())))
    }
}
