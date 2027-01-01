use gpui::{Empty, Role};
use ndekoui_gpui::icons::{TrendingDownIcon, TrendingUpIcon};
use ndekoui_gpui::number_format::{
    Currency, NumberFormat, NumberFormatOptions, NumberLocale, NumberStyle,
};
use ndekoui_gpui::prelude::*;
use ndekoui_gpui::{html, paint};

use crate::components::core::motion_number::MotionNumber;
use crate::components::core::word_roll::WordRoll;
use crate::components::hooks::use_autoplay::{AutoplayOptions, AutoplayStep};
use crate::components::lib::agent_run::{SeriesSlot, series_color_of};
use crate::components::lib::demonstration::spoken_unless;
use crate::components::lib::hatch::hatch_of;
use crate::components::ui::card::Card;
use crate::components::ui::live_region::LiveRegion;
use crate::components::ui::segments::{Segment, Segments};

use super::parts::sample_note::SampleNote;
use super::parts::use_card_demo::use_card_demo;

#[derive(Clone, Debug, Default, PartialEq)]
pub struct RevenueChannel {
    pub id: &'static str,
    pub name: &'static str,
    pub amount: f64,
    pub series: SeriesSlot,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct RevenueMonth {
    pub id: &'static str,
    pub name: &'static str,
    pub short_name: &'static str,
    pub days_in_month: usize,
    pub to_date: Vec<f64>,
    pub goal: f64,
    pub previous_to_date: f64,
    pub previous_name: &'static str,
    pub channels: Vec<RevenueChannel>,
}

const LOCALE: NumberLocale = NumberLocale::EnUs;

const CHART_WIDTH: f64 = 100.0;

const CHART_HEIGHT: f64 = 40.0;

const HEADROOM: f64 = 1.14;

fn drawn_look() -> Look {
    Look::new()
        .transition(Moves::MOVE, 1000, Curve::OutStrong)
        .starting(|look| look.translate_x(relative(-1.0)))
}

fn drawn_content_look() -> Look {
    Look::new()
        .transition(Moves::MOVE, 1000, Curve::OutStrong)
        .starting(|look| look.translate_x(relative(1.0)))
}

fn faded_in_look() -> Look {
    Look::new()
        .transition(Moves::OPACITY, 300, Curve::Default)
        .starting(|look| look.opacity(0.0))
}

fn plot_look() -> Look {
    Look::new()
        .absolute()
        .top_0()
        .bottom_0()
        .left_0()
        .right_1p5()
}

const HATCH_STRENGTH: f64 = 70.0;

fn money_format_of(currency: Currency) -> NumberFormatOptions {
    NumberFormatOptions {
        style: NumberStyle::Currency(currency),
        maximum_fraction_digits: Some(0),
        ..NumberFormatOptions::new()
    }
}

fn money_of(value: f64, currency: Currency) -> String {
    let options = money_format_of(currency);
    let format = NumberFormat::new(LOCALE, &options);
    let Ok(format) = format else {
        return value.to_string();
    };
    format.format(value)
}

fn revenue_of(month: &RevenueMonth) -> f64 {
    let last = month.to_date.last();
    last.copied().unwrap_or(0.0)
}

fn top_of(month: &RevenueMonth) -> f64 {
    let revenue = revenue_of(month);
    let highest = month.goal.max(revenue).max(1.0);
    highest * HEADROOM
}

fn x_of(day: f64, days_in_month: usize) -> f64 {
    let at_least_one = days_in_month.max(1);
    let days = at_least_one as f64;
    let share = day / days;
    share * CHART_WIDTH
}

fn y_of(value: f64, top: f64) -> f64 {
    let share = value / top;
    let rise = share * CHART_HEIGHT;
    CHART_HEIGHT - rise
}

fn points_of(month: &RevenueMonth) -> Vec<String> {
    let top = top_of(month);
    let mut points = Vec::new();
    for (index, value) in month.to_date.iter().enumerate() {
        let day_number = index + 1;
        let day = day_number as f64;
        let x = x_of(day, month.days_in_month);
        let y = y_of(*value, top);
        let point = format!("{x:.2} {y:.2}");
        points.push(point);
    }
    points
}

fn line_path_of(points: &[String]) -> String {
    let start = format!("M0 {CHART_HEIGHT}");
    if points.is_empty() {
        return start;
    }
    let segments = points.join(" L");
    format!("{start} L{segments}")
}

fn area_path_of(month: &RevenueMonth, line_path: &str) -> String {
    let days_so_far = month.to_date.len() as f64;
    let last_x = x_of(days_so_far, month.days_in_month);
    format!("{line_path} L{last_x:.2} {CHART_HEIGHT} Z")
}

fn percent_of(value: f64, whole: f64) -> f64 {
    if whole <= 0.0 {
        return 0.0;
    }
    let share = value / whole;
    let percent = share * 100.0;
    percent.round()
}

fn is_closed(month: &RevenueMonth) -> bool {
    month.to_date.len() >= month.days_in_month
}

fn caption_of(month: &RevenueMonth) -> String {
    if is_closed(month) {
        return format!("{}, closed", month.name);
    }
    let days_so_far = month.to_date.len();
    format!(
        "{} to date, day {days_so_far} of {}",
        month.name, month.days_in_month
    )
}

fn moment_of(month: &RevenueMonth) -> String {
    if is_closed(month) {
        return "at the close".to_string();
    }
    let days_so_far = month.to_date.len();
    format!("after {days_so_far} days")
}

#[derive(Clone, Debug, Default, PartialEq)]
struct Trend {
    is_behind: bool,
    comparison: String,
    moment: String,
}

fn trend_of(month: &RevenueMonth) -> Trend {
    let revenue = revenue_of(month);
    let previous = month.previous_to_date;
    if previous <= 0.0 {
        let comparison = format!("Nothing to compare in {}", month.previous_name);
        return Trend {
            is_behind: false,
            comparison,
            moment: String::new(),
        };
    }
    let difference = revenue - previous;
    let gap = difference.abs();
    let percent = percent_of(gap, previous);
    let moment = moment_of(month);
    if difference < 0.0 {
        let comparison = format!("{percent}% behind {}", month.previous_name);
        return Trend {
            is_behind: true,
            comparison,
            moment,
        };
    }
    let comparison = format!("{percent}% ahead of {}", month.previous_name);
    Trend {
        is_behind: false,
        comparison,
        moment,
    }
}

fn sentence_of(trend: &Trend) -> String {
    if trend.moment.is_empty() {
        return trend.comparison.clone();
    }
    format!("{} {}", trend.comparison, trend.moment)
}

fn fill_shift_of(percent: f64) -> Look {
    let filled = percent.min(100.0);
    let hidden = 100.0 - filled;
    Look::new().translate_x(relative(-(hidden as f32 / 100.0)))
}

fn drawn_if(is_redrawn: bool, looks: Look) -> Option<Look> {
    if is_redrawn {
        return Some(looks);
    }
    None
}

fn drawn_look_of(is_redrawn: bool, base: Look, looks: Look) -> Look {
    let drawn = drawn_if(is_redrawn, looks);
    let drawn = drawn.unwrap_or_default();
    cn([base, drawn])
}

struct MonthLine {
    key: Key,
    month: RevenueMonth,
    label: String,
    is_redrawn: bool,
}

component!(MonthLine);

impl MonthLine {
    #[track_caller]
    pub fn new(month: RevenueMonth) -> Self {
        Self {
            key: Key::here(),
            month,
            label: String::new(),
            is_redrawn: false,
        }
    }

    pub fn label(mut self, label: impl Into<String>) -> Self {
        self.label = label.into();
        self
    }

    pub fn is_redrawn(mut self, is_redrawn: bool) -> Self {
        self.is_redrawn = is_redrawn;
        self
    }
}

impl RenderOnce for MonthLine {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self {
            month,
            label,
            is_redrawn,
            ..
        } = self;

        let top = top_of(&month);
        let revenue = revenue_of(&month);
        let points = points_of(&month);
        let line_path = line_path_of(&points);
        let area_path = area_path_of(&month, &line_path);
        let days_so_far = month.to_date.len() as f64;
        let end_x = x_of(days_so_far, month.days_in_month);
        let end_y = y_of(revenue, top);
        let goal_y = y_of(month.goal, top);
        let end_left = percent_of(end_x, CHART_WIDTH);
        let end_top = percent_of(end_y, CHART_HEIGHT);
        let goal_top = percent_of(goal_y, CHART_HEIGHT);
        let end_style = Look::new()
            .left(relative(end_left as f32 / 100.0))
            .top(relative(end_top as f32 / 100.0));
        let goal_style = Look::new().top(relative(goal_top as f32 / 100.0));
        let days_in_month = month.days_in_month as f64;
        let half_month = days_in_month / 2.0;
        let middle_day = half_month.round();
        let view_box = format!("0 0 {CHART_WIDTH} {CHART_HEIGHT}");
        let own_drawn_look = drawn_look_of(
            is_redrawn,
            Look::new().absolute().inset_0().overflow_hidden(),
            drawn_look(),
        );
        let own_drawn_content_look = drawn_look_of(
            is_redrawn,
            Look::new().absolute().inset_0(),
            drawn_content_look(),
        );
        let goal_label_style = goal_style.clone();
        div()
            .child(
                div()
                    .look(
                        // Cut on the sides only: the label of the goal stands over the top.
                        Look::new().relative().h_24().overflow_x_clip(),
                    )
                    .child(
                        div()
                            .look(cn([
                                goal_style,
                                Look::new()
                                    .bg(theme().foreground.opacity(0.15))
                                    .absolute()
                                    .left_0()
                                    .right_0()
                                    .h_px(),
                            ]))
                            .data("aria-hidden", true),
                    )
                    .child(
                        div()
                            .look(cn([
                                goal_label_style,
                                Look::new()
                                    .text_color(theme().muted_foreground)
                                    .absolute()
                                    .left_0()
                                    .translate_y(relative(-1.0))
                                    .pb_0p5()
                                    .text_xs()
                                    .line_height(rems(1.0)),
                            ]))
                            .data("aria-hidden", true)
                            .child("Goal"),
                    )
                    .children([month.id].into_iter().map(|shown_id| {
                        div().id(shown_id).look(own_drawn_look.clone()).child(
                            div().look(own_drawn_content_look.clone()).child(
                                div()
                                    .look(plot_look())
                                    .child(
                                        paint::vector_in(&view_box.clone())
                                            .look(Look::new().size_full())
                                            .aria_label(label.clone())
                                            .stretched()
                                            .shape(paint::path(&area_path.clone()).look(
                                                Look::new().fill(theme().primary.opacity(0.1)),
                                            ))
                                            .shape(
                                                paint::path(&line_path.clone())
                                                    .look(cn([
                                                        Look::new().stroke_width(px(1.75)),
                                                        Look::new().stroke(theme().primary),
                                                    ]))
                                                    .attribute("fill", "none")
                                                    .attribute("stroke-linejoin", "round")
                                                    .attribute("stroke-linecap", "round")
                                                    .attribute(
                                                        "vector-effect",
                                                        "non-scaling-stroke",
                                                    ),
                                            ),
                                    )
                                    .child(
                                        div()
                                            .look(cn([
                                                end_style.clone(),
                                                Look::new()
                                                    .bg(theme().primary)
                                                    .ring(px(2.0), theme().card)
                                                    .absolute()
                                                    .size_2()
                                                    .translate(relative(-0.5), relative(-0.5))
                                                    .rounded_full(),
                                            ]))
                                            .data("aria-hidden", true),
                                    ),
                            ),
                        )
                    })),
            )
            .child(
                div()
                    .look(
                        Look::new()
                            .text_color(theme().muted_foreground)
                            .mt_1p5()
                            .flex()
                            .justify_between()
                            .text_xs()
                            .line_height(rems(1.0))
                            .tabular(),
                    )
                    .data("aria-hidden", true)
                    .child(div().child("1"))
                    .child(div().child(middle_day.to_string()))
                    .child(div().child(month.days_in_month.to_string())),
            )
    }
}

fn channel_total_of(channels: &[RevenueChannel]) -> f64 {
    let mut total = 0.0;
    for channel in channels {
        total += channel.amount;
    }
    total
}

fn segment_style_of(channel: &RevenueChannel) -> Look {
    let color = series_color_of(channel.series);
    Look::new()
        .flex_grow(channel.amount as f32)
        .bg(color.opacity(0.16))
        .hatch(hatch_of(color, HATCH_STRENGTH))
}

struct ChannelBar {
    key: Key,
    channels: Vec<RevenueChannel>,
}

component!(ChannelBar);

impl ChannelBar {
    #[track_caller]
    pub fn new(channels: Vec<RevenueChannel>) -> Self {
        Self {
            key: Key::here(),
            channels,
        }
    }
}

impl RenderOnce for ChannelBar {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { channels, .. } = self;

        let total = channel_total_of(&channels);
        div()
            .look(Look::new().flex().flex_col().gap_2())
            .child(
                div()
                    .look(
                        Look::new()
                            .flex()
                            .h_2p5()
                            .gap_0p5()
                            .overflow_hidden()
                            .rounded_full(),
                    )
                    .data("aria-hidden", true)
                    .children(channels.iter().map(|channel| {
                        div().id(channel.id).look(cn([
                            segment_style_of(channel),
                            Look::new().flex_basis(px(0.0)),
                        ]))
                    })),
            )
            .child(
                div()
                    .look(Look::new().flex().flex_wrap().gap_x_4().gap_y_1())
                    .role(Role::List)
                    .children(channels.iter().map(|channel| {
                        LegendRow::new(channel.clone()).key(channel.id).total(total)
                    })),
            )
    }
}

struct LegendRow {
    key: Key,
    channel: RevenueChannel,
    total: f64,
}

component!(LegendRow);

impl LegendRow {
    #[track_caller]
    pub fn new(channel: RevenueChannel) -> Self {
        Self {
            key: Key::here(),
            channel,
            total: 0.0,
        }
    }

    pub fn total(mut self, total: f64) -> Self {
        self.total = total;
        self
    }
}

impl RenderOnce for LegendRow {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { channel, total, .. } = self;

        let color = series_color_of(channel.series);
        let dot_style = Look::new().bg(color);
        let percent = percent_of(channel.amount, total);
        div()
            .look(
                Look::new()
                    .flex()
                    .items_center()
                    .gap_1p5()
                    .text_xs()
                    .line_height(rems(1.0)),
            )
            .child(
                div()
                    .look(cn([dot_style, Look::new().size_2().rounded_full()]))
                    .data("aria-hidden", true),
            )
            .child(channel.name)
            .child(
                div()
                    .look(Look::new().text_color(theme().muted_foreground).tabular())
                    .child(format!("{percent}%")),
            )
    }
}

struct TrendMark {
    key: Key,
    is_behind: bool,
}

component!(TrendMark);

impl TrendMark {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            is_behind: false,
        }
    }

    pub fn is_behind(mut self, is_behind: bool) -> Self {
        self.is_behind = is_behind;
        self
    }
}

impl RenderOnce for TrendMark {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { is_behind, .. } = self;

        if is_behind {
            return TrendingDownIcon::new()
                .look(
                    Look::new()
                        .text_color(theme().warning_foreground)
                        .size_4()
                        .flex_shrink_0(),
                )
                .into_any_element();
        }
        TrendingUpIcon::new()
            .look(
                Look::new()
                    .text_color(theme().success_foreground)
                    .size_4()
                    .flex_shrink_0(),
            )
            .into_any_element()
    }
}

fn month_of(months: &[RevenueMonth], month_id: &str) -> Option<RevenueMonth> {
    let found = months.iter().find(|candidate| candidate.id == month_id);
    found.cloned()
}

struct RevenueCard {
    key: Key,
    months: Vec<RevenueMonth>,
    month_id: String,
    on_month_change: EventHandler<String>,
    currency: Option<Currency>,
    note: Option<String>,
    look: Option<Look>,
}

component!(RevenueCard);

impl RevenueCard {
    #[track_caller]
    pub fn new(months: Vec<RevenueMonth>) -> Self {
        Self {
            key: Key::here(),
            months,
            month_id: String::new(),
            on_month_change: Callback::new(|_| {}),
            currency: None,
            note: None,
            look: None,
        }
    }

    pub fn month_id(mut self, month_id: impl Into<String>) -> Self {
        self.month_id = month_id.into();
        self
    }

    pub fn on_month_change(mut self, on_month_change: impl Fn(String) + 'static) -> Self {
        self.on_month_change = Callback::new(on_month_change);
        self
    }

    pub fn currency(mut self, currency: Currency) -> Self {
        self.currency = Some(currency);
        self
    }

    pub fn note(mut self, note: impl Into<String>) -> Self {
        self.note = Some(note.into());
        self
    }

    pub fn look(mut self, look: Look) -> Self {
        self.look = Some(look);
        self
    }
}

impl RenderOnce for RevenueCard {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            months,
            month_id,
            on_month_change,
            currency,
            note,
            look,
            ..
        } = self;

        let first_month_id = use_hook(window, cx, || month_id.clone());
        let has_switched = use_hook(window, cx, || CopyValue::new(false));
        let has_other_month = month_id != first_month_id;
        let was_switched = *has_switched.peek();
        let is_redrawn = was_switched || has_other_month;
        if is_redrawn {
            has_switched.set(true);
        }
        let Some(month) = month_of(&months, &month_id) else {
            return Empty.into_any_element();
        };
        let currency = currency.unwrap_or(Currency::Usd);
        let money_format = money_format_of(currency);
        let revenue = revenue_of(&month);
        let goal_percent = percent_of(revenue, month.goal);
        let goal_style = fill_shift_of(goal_percent);
        let trend = trend_of(&month);
        let has_moment = !trend.moment.is_empty();
        let caption = caption_of(&month);
        let revenue_text = money_of(revenue, currency);
        let goal_text = money_of(month.goal, currency);
        let chart_label = format!("{caption}: {revenue_text}");
        let segments: Vec<Segment> = months
            .iter()
            .map(|candidate| Segment::new(candidate.id, candidate.short_name))
            .collect();
        let caller_looks = look.unwrap_or_default();
        let looks = cn([Look::new().container().w_full().gap_4().p_5(), caller_looks]);
        let faded = drawn_if(is_redrawn, faded_in_look());
        let line_month = month.clone();
        Card::new()
            .look(looks)
            .role(Role::Group)
            .child(
                div()
                    .look(
                        Look::new()
                            .flex()
                            .flex_wrap()
                            .items_center()
                            .justify_between()
                            .gap_x_3()
                            .gap_y_2(),
                    )
                    .child(
                        div()
                            .look(Look::new().flex().min_w_0().items_baseline().gap_2())
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .text_sm()
                                            .line_height(rems(1.25))
                                            .font_weight(FontWeight::MEDIUM),
                                    )
                                    .child("Revenue"),
                            )
                            .when_some(note, |parent, text| {
                                parent.child(
                                    SampleNote::new().look(Look::new().truncate()).text(text),
                                )
                            }),
                    )
                    .child(
                        Segments::new()
                            .look(Look::new().below_container(px(288.0), |look| look.w_full()))
                            .value(month.id)
                            .segments(segments)
                            .on_value_change(move |event| on_month_change.call(event))
                            .label("Month"),
                    ),
            )
            .child(
                div()
                    .look(Look::new().flex().flex_col().gap_1())
                    .child(
                        MotionNumber::new()
                            .look(
                                Look::new()
                                    .text_size(px(28.0))
                                    .line_height(rems(2.0))
                                    .font_weight(FontWeight::SEMIBOLD),
                            )
                            .value(revenue)
                            .locale(LOCALE)
                            .format(money_format),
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
                            .child(caption),
                    )
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .flex()
                                    .min_w_0()
                                    .items_center()
                                    .gap_1p5()
                                    .text_size(px(13.0)),
                            )
                            .child(TrendMark::new().is_behind(trend.is_behind))
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .flex()
                                            .min_w_0()
                                            .flex_wrap()
                                            .items_baseline()
                                            .gap_x_1(),
                                    )
                                    .child(WordRoll::new().text(trend.comparison.clone()))
                                    .when(has_moment, |parent| {
                                        parent.child(
                                            WordRoll::new()
                                                .look(
                                                    Look::new()
                                                        .below_container(px(256.0), |look| {
                                                            look.flex_basis(relative(1.0))
                                                        }),
                                                )
                                                .text(trend.moment.clone()),
                                        )
                                    }),
                            ),
                    ),
            )
            .child(
                MonthLine::new(line_month)
                    .label(chart_label)
                    .is_redrawn(is_redrawn),
            )
            .child(
                div()
                    .look(Look::new().flex().flex_col().gap_1p5())
                    .child(
                        html::inline()
                            .look(Look::new().text_xs().line_height(rems(1.0)).tabular())
                            .child(
                                MotionNumber::new()
                                    .value(goal_percent)
                                    .locale(LOCALE)
                                    .suffix("%"),
                            )
                            .child(
                                div()
                                    .look(Look::new().text_color(theme().muted_foreground))
                                    .child(format!(" of the {goal_text} goal")),
                            ),
                    )
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .bg(theme().foreground.opacity(0.06))
                                    .h_1p5()
                                    .overflow_hidden()
                                    .rounded_full(),
                            )
                            .data("aria-hidden", true)
                            .child(
                                div().look(cn([
                                    goal_style,
                                    Look::new()
                                        .bg(theme().primary)
                                        .h_full()
                                        .rounded_full()
                                        .transition(Moves::MOVE, 500, Curve::OutStrong),
                                ])),
                            ),
                    ),
            )
            .children([month.id].into_iter().map(|shown_id| {
                div()
                    .id(shown_id)
                    .look(faded.clone().unwrap_or_default())
                    .child(ChannelBar::new(month.channels.clone()))
            }))
            .into_any_element()
    }
}

fn running_total_of(amounts: &[f64]) -> Vec<f64> {
    let mut totals = Vec::new();
    let mut total = 0.0;
    for amount in amounts {
        total += amount;
        totals.push(total);
    }
    totals
}

const SEPTEMBER_DAYS: [f64; 30] = [
    4200.0, 4600.0, 4400.0, 3500.0, 1000.0, 600.0, 3900.0, 4800.0, 4500.0, 4700.0, 3600.0, 1100.0,
    700.0, 4400.0, 5000.0, 4600.0, 4800.0, 3700.0, 900.0, 800.0, 4500.0, 5100.0, 4700.0, 4900.0,
    3900.0, 1200.0, 700.0, 4600.0, 5200.0, 4800.0,
];

const OCTOBER_DAYS: [f64; 31] = [
    4400.0, 3900.0, 1100.0, 700.0, 4800.0, 5300.0, 4500.0, 5000.0, 3700.0, 1300.0, 900.0, 4600.0,
    5400.0, 4900.0, 5200.0, 4100.0, 1000.0, 800.0, 5100.0, 5600.0, 4700.0, 5300.0, 3800.0, 1200.0,
    900.0, 4900.0, 5500.0, 5000.0, 5400.0, 4200.0, 1400.0,
];

const NOVEMBER_DAYS: [f64; 12] = [
    900.0, 4600.0, 5200.0, 4800.0, 5600.0, 4300.0, 1200.0, 800.0, 5100.0, 5900.0, 4700.0, 5150.0,
];

fn channels_of(direct: f64, partners: f64, marketplace: f64) -> Vec<RevenueChannel> {
    vec![
        RevenueChannel {
            id: "direct",
            name: "Direct",
            amount: direct,
            series: SeriesSlot::One,
        },
        RevenueChannel {
            id: "partners",
            name: "Partners",
            amount: partners,
            series: SeriesSlot::Two,
        },
        RevenueChannel {
            id: "marketplace",
            name: "Marketplace",
            amount: marketplace,
            series: SeriesSlot::Three,
        },
    ]
}

fn months() -> Vec<RevenueMonth> {
    vec![
        RevenueMonth {
            id: "september",
            name: "September",
            short_name: "Sep",
            days_in_month: 30,
            to_date: running_total_of(&SEPTEMBER_DAYS),
            goal: 100000.0,
            previous_to_date: 108900.0,
            previous_name: "August",
            channels: channels_of(47400.0, 33700.0, 24300.0),
        },
        RevenueMonth {
            id: "october",
            name: "October",
            short_name: "Oct",
            days_in_month: 31,
            to_date: running_total_of(&OCTOBER_DAYS),
            goal: 120000.0,
            previous_to_date: 105400.0,
            previous_name: "September",
            channels: channels_of(49300.0, 37800.0, 27500.0),
        },
        RevenueMonth {
            id: "november",
            name: "November",
            short_name: "Nov",
            days_in_month: 30,
            to_date: running_total_of(&NOVEMBER_DAYS),
            goal: 125000.0,
            previous_to_date: 40200.0,
            previous_name: "October",
            channels: channels_of(21700.0, 14450.0, 12100.0),
        },
    ]
}

const CURRENT_MONTH_ID: &str = "november";

fn announcement_of(month_id: &str) -> String {
    let all = months();
    let Some(month) = month_of(&all, month_id) else {
        return String::new();
    };
    let revenue = revenue_of(&month);
    let revenue_text = money_of(revenue, Currency::Usd);
    let caption = caption_of(&month);
    let trend = trend_of(&month);
    let sentence = sentence_of(&trend);
    format!("{caption}: {revenue_text}, {sentence}")
}

pub struct Card03 {
    key: Key,
}

component!(Card03);
ndekoui_gpui::default_new!(Card03);

#[allow(dead_code)]
impl Card03 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Card03 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let month_id = use_signal(window, cx, || CURRENT_MONTH_ID.to_string());
        let demo = use_card_demo(
            window,
            cx,
            vec![
                AutoplayStep::new(2400.0, {
                    let month_id = month_id.clone();
                    move || month_id.set("october".to_string())
                }),
                AutoplayStep::new(2800.0, {
                    let month_id = month_id.clone();
                    move || month_id.set("september".to_string())
                }),
                AutoplayStep::new(2800.0, {
                    let month_id = month_id.clone();
                    move || month_id.set(CURRENT_MONTH_ID.to_string())
                }),
            ],
            AutoplayOptions::new().loop_after(600.0),
        );
        let current = month_id();
        let announcement = announcement_of(&current);
        let is_autoplaying = demo.is_autoplaying();
        let message = spoken_unless(is_autoplaying, &announcement).to_string();
        div()
            .look(cn([
                Look::new().min_h_96().w_full().max_w_96(),
                Look::new().min_h(demo.kept.min_height()),
            ]))
            .child(
                RevenueCard::new(months())
                    .month_id(current)
                    .on_month_change(move |next: String| month_id.set(next))
                    .note("Illustrative"),
            )
            .child(LiveRegion::new().message(message))
            .child(demo.autoplay.probe())
            .child(demo.kept.probe())
    }
}
