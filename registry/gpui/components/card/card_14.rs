use gpui::{Empty, Role};
use ndekoui_gpui::prelude::*;

use crate::components::core::motion_number::MotionNumber;
use crate::components::core::word_roll::WordRoll;
use crate::components::hooks::use_autoplay::{AutoplayOptions, AutoplayStep};
use crate::components::lib::demonstration::spoken_unless;
use crate::components::ui::card::Card;
use crate::components::ui::live_region::LiveRegion;
use crate::components::ui::segments::{Segment, Segments};

use super::parts::sample_note::SampleNote;
use super::parts::use_card_demo::use_card_demo;

#[derive(Clone, Debug, Default, PartialEq)]
pub struct RangeBand {
    pub id: &'static str,
    pub label: &'static str,
    pub up_to: f64,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct RangePeriod {
    pub id: &'static str,
    pub label: &'static str,
    pub today: f64,
    pub weekly_average: f64,
    pub monthly_average: f64,
}

#[derive(Clone, Debug, Default, PartialEq)]
struct BandSpan {
    band: RangeBand,
    from: f64,
    width: f64,
}

fn band_glow_look() -> Look {
    Look::new()
        .bg(theme().primary.opacity(0.6))
        .absolute()
        .inset_0()
        .transition(Moves::OPACITY, 300, Curve::OutStrong)
}

fn average_tile_look() -> Look {
    Look::new()
        .bg(theme().foreground.opacity(0.04))
        .flex()
        .min_w_0()
        .items_baseline()
        .justify_between()
        .gap_3()
        .rounded(theme().radius_lg)
        .px_3()
        .py_2p5()
        .at_container(px(256.0), |look| {
            look.flex_col().items_stretch().justify_start().gap_0p5()
        })
}

fn spans_of(bands: &[RangeBand], scale_start: f64) -> Vec<BandSpan> {
    let mut spans = Vec::new();
    let mut from = scale_start;
    for band in bands {
        let reach = band.up_to - from;
        let width = reach.max(0.0);
        let span = BandSpan {
            band: band.clone(),
            from,
            width,
        };
        spans.push(span);
        from = band.up_to.max(from);
    }
    spans
}

fn scale_end_of(spans: &[BandSpan], scale_start: f64) -> f64 {
    let Some(last) = spans.last() else {
        return scale_start;
    };
    last.from + last.width
}

fn band_of(value: f64, spans: &[BandSpan]) -> Option<&BandSpan> {
    let reaching = spans.iter().find(|span| value <= span.band.up_to);
    reaching.or(spans.last())
}

fn share_of(value: f64, scale_start: f64, scale_end: f64) -> f64 {
    let length = scale_end - scale_start;
    if length <= 0.0 {
        return 0.0;
    }
    let along = value - scale_start;
    let part = along / length;
    let percent = part * 100.0;
    let at_least_zero = percent.max(0.0);
    at_least_zero.min(100.0)
}

fn comparison_of(today: f64, average: f64) -> String {
    let exact_difference = today - average;
    let difference = exact_difference.round();
    let gap = difference.abs();
    if difference == 0.0 {
        return "Level with the weekly average".to_string();
    }
    if difference < 0.0 {
        return format!("{gap} below the weekly average");
    }
    format!("{gap} above the weekly average")
}

fn band_label_of(value: f64, spans: &[BandSpan]) -> String {
    let active = band_of(value, spans);
    let label = active.map(|span| span.band.label);
    let label = label.unwrap_or_default();
    label.to_string()
}

fn opacity_of(is_shown: bool) -> Look {
    if is_shown {
        return Look::new().opacity(1.0);
    }
    Look::new().opacity(0.0)
}

fn label_tone_of(is_active: bool) -> Look {
    if is_active {
        return Look::new().font_weight(FontWeight::MEDIUM);
    }
    Look::new().text_color(theme().muted_foreground)
}

fn grow_style_of(span: &BandSpan) -> Look {
    Look::new().flex_grow(span.width as f32)
}

fn glow_look_of(span: &BandSpan, active_band_id: Option<&str>) -> Look {
    let is_active = active_band_id == Some(span.band.id);
    let opacity = opacity_of(is_active);
    cn([band_glow_look(), opacity])
}

fn label_look_of(span: &BandSpan, active_band_id: Option<&str>) -> Look {
    let is_active = active_band_id == Some(span.band.id);
    let tone = label_tone_of(is_active);
    cn([Look::new().truncate(), tone])
}

struct RangeTrack {
    key: Key,
    spans: Vec<BandSpan>,
    active_band_id: Option<&'static str>,
    share: f64,
}

component!(RangeTrack);

impl RangeTrack {
    #[track_caller]
    pub fn new(spans: Vec<BandSpan>) -> Self {
        Self {
            key: Key::here(),
            spans,
            active_band_id: None,
            share: 0.0,
        }
    }

    pub fn active_band_id(mut self, active_band_id: &'static str) -> Self {
        self.active_band_id = Some(active_band_id);
        self
    }

    pub fn share(mut self, share: f64) -> Self {
        self.share = share;
        self
    }
}

impl RenderOnce for RangeTrack {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self {
            spans,
            active_band_id,
            share,
            ..
        } = self;

        let marker_style =
            Look::new().using(move |look, vars| look.translate_x(vars.cqw(share as f32)));
        div()
            .look(Look::new().flex().flex_col().gap_2())
            .child(
                div()
                    .look(Look::new().container().relative().py_1())
                    .data("aria-hidden", true)
                    .child(div().look(Look::new().flex().h_2().gap_0p5()).children(
                        spans.iter().map(|band_span| {
                            div()
                                .id(band_span.band.id)
                                .look(cn([
                                    grow_style_of(band_span),
                                    Look::new()
                                        .bg(theme().foreground.opacity(0.1))
                                        .relative()
                                        .flex_basis(px(0.0))
                                        .overflow_hidden()
                                        .rounded_full(),
                                ]))
                                .child(div().look(glow_look_of(band_span, active_band_id)))
                        }),
                    ))
                    .child(
                        div()
                            .look(cn([
                                marker_style,
                                Look::new()
                                    .absolute()
                                    .top_0()
                                    .bottom_0()
                                    .left_0()
                                    .w_0()
                                    .transition(Moves::MOVE, 500, Curve::InOutStrong),
                            ]))
                            .child(
                                div().look(
                                    Look::new()
                                        .bg(theme().card)
                                        .ring(px(2.0), theme().primary)
                                        .absolute()
                                        .top_1_2()
                                        .size_4()
                                        .translate(relative(-0.5), relative(-0.5))
                                        .rounded_full()
                                        .shadow_css(&[BoxShadow::new(
                                            px(0.0),
                                            px(1.0),
                                            black().opacity(0.14),
                                        )
                                        .blur_radius(px(2.0))]),
                                ),
                            ),
                    ),
            )
            .child(
                div()
                    .look(
                        Look::new()
                            .flex()
                            .gap_0p5()
                            .text_xs()
                            .line_height(rems(1.0)),
                    )
                    .role(Role::List)
                    .children(spans.iter().map(|band_span| {
                        div()
                            .id(band_span.band.id)
                            .look(cn([
                                grow_style_of(band_span),
                                Look::new()
                                    .flex()
                                    .min_w_0()
                                    .flex_basis(px(0.0))
                                    .flex_col()
                                    .items_center(),
                            ]))
                            .child(
                                div()
                                    .look(label_look_of(band_span, active_band_id))
                                    .child(band_span.band.label),
                            )
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .text_color(theme().muted_foreground)
                                            .truncate()
                                            .tabular(),
                                    )
                                    .child(format!(
                                        "{} to {}",
                                        band_span.from, band_span.band.up_to
                                    )),
                            )
                    })),
            )
    }
}

struct AverageTile {
    key: Key,
    label: String,
    value: f64,
}

component!(AverageTile);

impl AverageTile {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            label: String::new(),
            value: 0.0,
        }
    }

    pub fn label(mut self, label: impl Into<String>) -> Self {
        self.label = label.into();
        self
    }

    pub fn value(mut self, value: f64) -> Self {
        self.value = value;
        self
    }
}

impl RenderOnce for AverageTile {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { label, value, .. } = self;

        div()
            .look(average_tile_look())
            .child(
                div()
                    .look(
                        Look::new()
                            .text_color(theme().muted_foreground)
                            .truncate()
                            .text_xs()
                            .line_height(rems(1.0)),
                    )
                    .child(label),
            )
            .child(
                div()
                    .look(
                        Look::new()
                            .text_lg()
                            .line_height(rems(1.5))
                            .font_weight(FontWeight::SEMIBOLD),
                    )
                    .child(MotionNumber::new().value(value)),
            )
    }
}

fn period_of(periods: &[RangePeriod], period_id: &str) -> Option<RangePeriod> {
    let found = periods.iter().find(|candidate| candidate.id == period_id);
    found.cloned()
}

struct RangeSummary {
    key: Key,
    title: String,
    scale_start: f64,
    bands: Vec<RangeBand>,
    periods: Vec<RangePeriod>,
    period_id: String,
    on_period_change: EventHandler<String>,
    note: Option<String>,
    look: Option<Look>,
}

component!(RangeSummary);

impl RangeSummary {
    #[track_caller]
    pub fn new(bands: Vec<RangeBand>, periods: Vec<RangePeriod>) -> Self {
        Self {
            key: Key::here(),
            title: String::new(),
            scale_start: 0.0,
            bands,
            periods,
            period_id: String::new(),
            on_period_change: Callback::new(|_| {}),
            note: None,
            look: None,
        }
    }

    pub fn title(mut self, title: impl Into<String>) -> Self {
        self.title = title.into();
        self
    }

    pub fn scale_start(mut self, scale_start: f64) -> Self {
        self.scale_start = scale_start;
        self
    }

    pub fn period_id(mut self, period_id: impl Into<String>) -> Self {
        self.period_id = period_id.into();
        self
    }

    pub fn on_period_change(mut self, on_period_change: impl Fn(String) + 'static) -> Self {
        self.on_period_change = Callback::new(on_period_change);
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

impl RenderOnce for RangeSummary {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self {
            title,
            scale_start,
            bands,
            periods,
            period_id,
            on_period_change,
            note,
            look,
            ..
        } = self;

        let Some(period) = period_of(&periods, &period_id) else {
            return Empty.into_any_element();
        };
        let spans = spans_of(&bands, scale_start);
        let scale_end = scale_end_of(&spans, scale_start);
        let active_span = band_of(period.today, &spans);
        let active_band_id = active_span.map(|span| span.band.id);
        let share = share_of(period.today, scale_start, scale_end);
        let band_label = band_label_of(period.today, &spans);
        let comparison = comparison_of(period.today, period.weekly_average);
        let segments: Vec<Segment> = periods
            .iter()
            .map(|candidate| Segment::new(candidate.id, candidate.label))
            .collect();
        let caller_looks = look.unwrap_or_default();
        let looks = cn([Look::new().container().w_full().gap_4().p_5(), caller_looks]);
        Card::new()
            .look(looks)
            .role(Role::Group)
            .child(
                div()
                    .look(
                        Look::new()
                            .flex()
                            .items_baseline()
                            .justify_between()
                            .gap_3(),
                    )
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .text_sm()
                                    .line_height(rems(1.25))
                                    .font_weight(FontWeight::MEDIUM),
                            )
                            .child(title),
                    )
                    .when_some(note, |parent, text| {
                        parent.child(SampleNote::new().text(text))
                    }),
            )
            .child(
                Segments::new()
                    .look(Look::new().w_full())
                    .value(period.id)
                    .segments(segments)
                    .on_value_change(move |event| on_period_change.call(event))
                    .label("Period")
                    .item_look(Look::new().below_container(px(256.0), |look| look.px_1p5())),
            )
            .child(
                div()
                    .look(Look::new().flex().flex_col().gap_1())
                    .child(
                        div()
                            .look(Look::new().flex().flex_wrap().items_baseline().gap_x_2())
                            .child(
                                MotionNumber::new()
                                    .look(
                                        Look::new()
                                            .text_size(px(28.0))
                                            .line_height(rems(2.0))
                                            .font_weight(FontWeight::SEMIBOLD),
                                    )
                                    .value(period.today),
                            )
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .text_color(theme().muted_foreground)
                                            .flex()
                                            .items_baseline()
                                            .gap_1()
                                            .text_size(px(13.0)),
                                    )
                                    .child("today, in the")
                                    .child(
                                        WordRoll::new()
                                            .look(
                                                Look::new()
                                                    .text_color(theme().foreground)
                                                    .font_weight(FontWeight::MEDIUM),
                                            )
                                            .text(band_label),
                                    )
                                    .child("band"),
                            ),
                    )
                    .child(
                        WordRoll::new()
                            .look(
                                Look::new()
                                    .text_color(theme().muted_foreground)
                                    .text_xs()
                                    .line_height(rems(1.0)),
                            )
                            .text(comparison),
                    ),
            )
            .child(
                RangeTrack::new(spans)
                    .when_some(active_band_id, |parent, active_band_id| {
                        parent.active_band_id(active_band_id)
                    })
                    .share(share),
            )
            .child(
                div()
                    .look(
                        Look::new()
                            .grid()
                            .grid_cols(1)
                            .gap_2()
                            .at_container(px(256.0), |look| look.grid_cols(2)),
                    )
                    .child(
                        AverageTile::new()
                            .label("Weekly average")
                            .value(period.weekly_average),
                    )
                    .child(
                        AverageTile::new()
                            .label("Monthly average")
                            .value(period.monthly_average),
                    ),
            )
            .into_any_element()
    }
}

fn bands() -> Vec<RangeBand> {
    vec![
        RangeBand {
            id: "low",
            label: "Low",
            up_to: 40.0,
        },
        RangeBand {
            id: "steady",
            label: "Steady",
            up_to: 70.0,
        },
        RangeBand {
            id: "high",
            label: "High",
            up_to: 100.0,
        },
    ]
}

fn periods() -> Vec<RangePeriod> {
    vec![
        RangePeriod {
            id: "morning",
            label: "Morning",
            today: 82.0,
            weekly_average: 74.0,
            monthly_average: 71.0,
        },
        RangePeriod {
            id: "afternoon",
            label: "Afternoon",
            today: 54.0,
            weekly_average: 61.0,
            monthly_average: 63.0,
        },
        RangePeriod {
            id: "evening",
            label: "Evening",
            today: 67.0,
            weekly_average: 58.0,
            monthly_average: 60.0,
        },
    ]
}

const FIRST_PERIOD_ID: &str = "morning";

fn announcement_of(period_id: &str) -> String {
    let all = periods();
    let Some(period) = period_of(&all, period_id) else {
        return String::new();
    };
    let comparison = comparison_of(period.today, period.weekly_average);
    format!(
        "{}: energy {} today, {comparison}, monthly average {}",
        period.label, period.today, period.monthly_average
    )
}

pub struct Card14 {
    key: Key,
}

component!(Card14);
ndekoui_gpui::default_new!(Card14);

#[allow(dead_code)]
impl Card14 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Card14 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let period_id = use_signal(window, cx, || FIRST_PERIOD_ID.to_string());
        let demo = use_card_demo(
            window,
            cx,
            vec![
                AutoplayStep::new(2400.0, {
                    let period_id = period_id.clone();
                    move || period_id.set("afternoon".to_string())
                }),
                AutoplayStep::new(2600.0, {
                    let period_id = period_id.clone();
                    move || period_id.set("evening".to_string())
                }),
                AutoplayStep::new(2600.0, {
                    let period_id = period_id.clone();
                    move || period_id.set(FIRST_PERIOD_ID.to_string())
                }),
            ],
            AutoplayOptions::new().loop_after(400.0),
        );
        let current = period_id();
        let announcement = announcement_of(&current);
        let is_autoplaying = demo.is_autoplaying();
        let message = spoken_unless(is_autoplaying, &announcement).to_string();
        div()
            .look(cn([
                Look::new().min_h_80().w_full().max_w(rems(22.0)),
                Look::new().min_h(demo.kept.min_height()),
            ]))
            .child(
                RangeSummary::new(bands(), periods())
                    .title("Energy")
                    .period_id(current)
                    .on_period_change(move |next: String| period_id.set(next))
                    .note("Illustrative"),
            )
            .child(LiveRegion::new().message(message))
            .child(demo.autoplay.probe())
            .child(demo.kept.probe())
    }
}
