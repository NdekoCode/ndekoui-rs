use gpui::Role;
use ndekoui_gpui::html;
use ndekoui_gpui::icons::{Icon, MinusIcon, TrendingDownIcon, TrendingUpIcon};
use ndekoui_gpui::prelude::*;

use crate::components::core::motion_number::MotionNumber;
use crate::components::hooks::use_autoplay::{AutoplayOptions, AutoplayStep};
use crate::components::lib::demonstration::{
    PRESS_LEAD_MS, hold, pressed_quiet_of, spoken_unless, use_press,
};
use crate::components::ui::button::{ButtonSize, ButtonVariant};
use crate::components::ui::live_region::LiveRegion;
use crate::components::ui::morph_button::{MorphButton, MorphLabels, MorphState};
use crate::components::ui::skeleton::Skeleton;

use super::parts::chart_card::ChartCard;
use super::parts::data_table::{DataRow, DataTable};
use super::parts::demo::{WalkOptions, walk_steps, while_demonstrating};
use super::parts::format::{
    COUNT_FORMAT, change_words_of, format_count, format_share, format_signed, percent_change_of,
};
use super::parts::scale::sum_of;
use super::parts::streamed_words::StreamedWords;
use super::parts::use_chart_demo::use_chart_demo;
use super::parts::use_word_stream::{
    StreamStatus, StreamTiming, WordStream, arrived_stream_of, spoken_stream_of, text_of,
    use_word_stream, words_of,
};

#[derive(Clone, Copy, Debug, PartialEq)]
struct MetricDriver {
    id: &'static str,
    name: &'static str,
    contribution: f64,
}

#[derive(Clone, Copy, Debug, PartialEq)]
struct Ranked {
    driver: MetricDriver,
    share: f64,
}

#[derive(Clone, Copy, Debug, PartialEq)]
struct Reach {
    gain: f64,
    loss: f64,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Trend {
    Up,
    Down,
    Level,
}

fn trend_icon_of(trend: Trend) -> Icon {
    match trend {
        Trend::Up => TrendingUpIcon,
        Trend::Down => TrendingDownIcon,
        Trend::Level => MinusIcon,
    }
}

fn trend_of(difference: f64) -> Trend {
    if difference > 0.0 {
        return Trend::Up;
    }
    if difference < 0.0 {
        return Trend::Down;
    }
    Trend::Level
}

fn size_of(driver: &MetricDriver) -> f64 {
    driver.contribution.abs()
}

fn ranked_of(drivers: &[MetricDriver]) -> Vec<Ranked> {
    let sizes: Vec<f64> = drivers.iter().map(size_of).collect();
    let total = sum_of(&sizes);
    let moved = total.max(1.0);
    let mut ranked: Vec<Ranked> = drivers
        .iter()
        .map(|driver| {
            let share = size_of(driver) / moved;
            Ranked {
                driver: *driver,
                share,
            }
        })
        .collect();
    ranked.sort_by(|first, second| second.share.total_cmp(&first.share));
    ranked
}

fn reach_of(drivers: &[MetricDriver]) -> Reach {
    let mut gain: f64 = 0.0;
    let mut loss: f64 = 0.0;
    for driver in drivers {
        gain = gain.max(driver.contribution);
        loss = loss.max(-driver.contribution);
    }
    Reach { gain, loss }
}

fn totals_of(drivers: &[MetricDriver]) -> (f64, f64) {
    let mut gains = 0.0;
    let mut losses = 0.0;
    for driver in drivers {
        gains += driver.contribution.max(0.0);
        losses += driver.contribution.min(0.0);
    }
    (gains, losses)
}

fn zero_share_of(reach: Reach) -> f64 {
    let span = reach.gain + reach.loss;
    if span == 0.0 {
        return 0.0;
    }
    reach.loss / span
}

fn is_gain(driver: &MetricDriver) -> bool {
    driver.contribution >= 0.0
}

fn tone_of(driver: &MetricDriver) -> Look {
    if is_gain(driver) {
        return Look::new().bg(theme().primary);
    }
    Look::new().bg(theme().destructive)
}

fn side_limit_of(driver: &MetricDriver, reach: Reach) -> f64 {
    if is_gain(driver) {
        return reach.gain;
    }
    reach.loss
}

fn hidden_percent_of(driver: &MetricDriver, reach: Reach) -> f64 {
    let limit = side_limit_of(driver, reach);
    if limit == 0.0 {
        return 100.0;
    }
    let filled = size_of(driver) / limit;
    let hidden = 1.0 - filled;
    hidden * 100.0
}

fn slide_look() -> Look {
    Look::new().transition(Moves::MOVE, 300, Curve::OutStrong)
}

fn fill_of(gains: bool, zero: f32, hidden: f64) -> AnyElement {
    let hidden_share = (hidden / 100.0) as f32;
    if gains {
        let fill_looks = cn([
            Look::new()
                .bg(theme().primary)
                .absolute()
                .inset_0()
                .rounded_r(px(4.0)),
            slide_look(),
        ]);
        return div()
            .look(cn([
                Look::new()
                    .absolute()
                    .top_0()
                    .bottom_0()
                    .right_0()
                    .overflow_hidden(),
                Look::new().left(relative(zero)),
            ]))
            .child(div().look(cn([
                fill_looks,
                Look::new().translate_x(relative(-hidden_share)),
            ])))
            .into_any_element();
    }
    let fill_looks = cn([
        Look::new()
            .bg(theme().destructive)
            .absolute()
            .inset_0()
            .rounded_l(px(4.0)),
        slide_look(),
    ]);
    div()
        .look(cn([
            Look::new()
                .absolute()
                .top_0()
                .bottom_0()
                .left_0()
                .overflow_hidden(),
            Look::new().w(relative(zero)),
        ]))
        .child(div().look(cn([
            fill_looks,
            Look::new().translate_x(relative(hidden_share)),
        ])))
        .into_any_element()
}

struct ContributionBar {
    key: Key,
    driver: MetricDriver,
    reach: Reach,
}

component!(ContributionBar);

impl ContributionBar {
    #[track_caller]
    pub fn new(driver: MetricDriver, reach: Reach) -> Self {
        Self {
            key: Key::here(),
            driver,
            reach,
        }
    }
}

impl RenderOnce for ContributionBar {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { driver, reach, .. } = self;

        let zero_share = zero_share_of(reach);
        let zero = zero_share as f32;
        let hidden = hidden_percent_of(&driver, reach);
        let gains = is_gain(&driver);
        let fill = fill_of(gains, zero, hidden);
        div()
            .look(Look::new().relative().block().h_3())
            .data("aria-hidden", true)
            .child(fill)
            .child(
                div().look(cn([
                    Look::new()
                        .hairline_l()
                        .border_color(theme().foreground.opacity(0.25))
                        .absolute()
                        .top_neg_1()
                        .bottom_neg_1(),
                    Look::new().left(relative(zero)),
                ])),
            )
    }
}

fn lit_row_of(is_lit: bool) -> Look {
    if is_lit {
        return Look::new().bg(theme().foreground.opacity(0.03));
    }
    Look::new()
}

fn driver_row_look() -> Look {
    Look::new()
        .grid()
        .w_full()
        .cursor_pointer()
        .grid_columns(&[Track::Fr(1.0), Track::Auto])
        .items_center()
        .gap_x_3()
        .gap_y_1()
        .rounded(theme().radius_md)
        .px_2()
        .py_1p5()
        .text_left()
        .text_size(px(13.0))
        .transition(Moves::COLORS, 150, Curve::Default)
        .hover(|look| look.bg(theme().foreground.opacity(0.03)))
        .focus_visible(|look| look.ring(px(3.0), theme().ring.opacity(0.25)))
        .when_data("aria-pressed", |look| {
            look.bg(theme().foreground.opacity(0.05))
        })
}

fn driver_row_wide_look() -> Look {
    Look::new().at_container(px(384.0), |look| {
        look.h_8()
            .grid_columns(&[Track::UpTo(6.5), Track::Fr(1.0), Track::Auto])
            .py_0()
    })
}

struct DriverRow {
    key: Key,
    ranked: Ranked,
    reach: Reach,
    is_pinned: bool,
    is_lit: bool,
    on_preview: EventHandler<Option<&'static str>>,
    on_toggle_pin: EventHandler<&'static str>,
}

component!(DriverRow);

impl DriverRow {
    #[track_caller]
    pub fn new(ranked: Ranked, reach: Reach) -> Self {
        Self {
            key: Key::here(),
            ranked,
            reach,
            is_pinned: false,
            is_lit: false,
            on_preview: Callback::new(|_| {}),
            on_toggle_pin: Callback::new(|_| {}),
        }
    }

    pub fn is_pinned(mut self, is_pinned: bool) -> Self {
        self.is_pinned = is_pinned;
        self
    }

    pub fn is_lit(mut self, is_lit: bool) -> Self {
        self.is_lit = is_lit;
        self
    }

    pub fn on_preview(mut self, on_preview: impl Fn(Option<&'static str>) + 'static) -> Self {
        self.on_preview = Callback::new(on_preview);
        self
    }

    pub fn on_toggle_pin(mut self, on_toggle_pin: impl Fn(&'static str) + 'static) -> Self {
        self.on_toggle_pin = Callback::new(on_toggle_pin);
        self
    }
}

impl RenderOnce for DriverRow {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self {
            ranked,
            reach,
            is_pinned,
            is_lit,
            on_preview,
            on_toggle_pin,
            ..
        } = self;

        let driver = ranked.driver;
        let id = driver.id;
        let looks = cn([
            driver_row_look(),
            driver_row_wide_look(),
            lit_row_of(is_lit),
        ]);
        let signed = format_signed(driver.contribution);
        let share = format_share(ranked.share);
        html::button()
            .look(looks)
            .aria_pressed(is_pinned)
            .on_pointer_enter({
                let id = id;
                let on_preview = on_preview.clone();
                move |_| on_preview.call(Some(id))
            })
            .on_pointer_leave({
                let on_preview = on_preview.clone();
                move |_| on_preview.call(None)
            })
            .on_focus({
                let id = id;
                let on_preview = on_preview.clone();
                move |_| on_preview.call(Some(id))
            })
            .on_blur(move |_| on_preview.call(None))
            .on_click(move |_| on_toggle_pin.call(id))
            .child(
                div()
                    .look(Look::new().col_start(1).row_start(1).truncate())
                    .child(driver.name),
            )
            .child(
                div()
                    .look(
                        Look::new()
                            .col_span(2)
                            .row_start(2)
                            .at_container(px(384.0), |look| {
                                look.col_span(1).col_start(2).row_start(1)
                            }),
                    )
                    .child(ContributionBar::new(driver, reach)),
            )
            .child(
                div()
                    .look(
                        Look::new()
                            .col_start(2)
                            .row_start(1)
                            .flex()
                            .items_baseline()
                            .gap_2()
                            .tabular()
                            .at_container(px(384.0), |look| look.col_start(3)),
                    )
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .w_9()
                                    .text_right()
                                    .font_weight(FontWeight::MEDIUM),
                            )
                            .child(signed),
                    )
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .text_color(theme().muted_foreground)
                                    .w_8()
                                    .text_right()
                                    .text_xs()
                                    .line_height(rems(1.0)),
                            )
                            .child(share),
                    ),
            )
    }
}

fn dimmed_of(is_dimmed: bool) -> Look {
    if is_dimmed {
        return Look::new().opacity(0.3);
    }
    Look::new()
}

fn is_dimmed_of(active_id: Option<&str>, id: &str) -> bool {
    let Some(active_id) = active_id else {
        return false;
    };
    active_id != id
}

fn gains_first(ranked: &[Ranked]) -> Vec<Ranked> {
    let gains = ranked.iter().filter(|entry| is_gain(&entry.driver));
    let losses = ranked.iter().filter(|entry| !is_gain(&entry.driver));
    gains.chain(losses).copied().collect()
}

#[derive(Clone)]
struct Segment {
    id: &'static str,
    looks: Look,
    grow: f32,
}

fn segment_of(entry: &Ranked, active_id: Option<&str>) -> Segment {
    let id = entry.driver.id;
    let is_dimmed = is_dimmed_of(active_id, id);
    let looks = cn([
        Look::new()
            .min_w_0p5()
            .flex_basis(px(0.0))
            .rounded(px(2.0))
            .transition(Moves::OPACITY, 150, Curve::Default),
        tone_of(&entry.driver),
        dimmed_of(is_dimmed),
    ]);
    let grow = entry.share as f32;
    Segment { id, looks, grow }
}

struct TotalBar {
    key: Key,
    ranked: Vec<Ranked>,
    active_id: Option<&'static str>,
}

component!(TotalBar);

impl TotalBar {
    #[track_caller]
    pub fn new(ranked: Vec<Ranked>) -> Self {
        Self {
            key: Key::here(),
            ranked,
            active_id: None,
        }
    }

    pub fn active_id(mut self, active_id: &'static str) -> Self {
        self.active_id = Some(active_id);
        self
    }
}

impl RenderOnce for TotalBar {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self {
            ranked, active_id, ..
        } = self;

        let ordered = gains_first(&ranked);
        let segments = ordered.iter().map(|entry| segment_of(entry, active_id));
        div()
            .look(Look::new().flex().h_2p5().gap_0p5())
            .data("aria-hidden", true)
            .children(segments.map(|segment| {
                div().id(segment.id).look(cn([
                    segment.looks.clone(),
                    Look::new().flex_grow(segment.grow),
                ]))
            }))
    }
}

fn labels_of(explanation: &WordStream) -> MorphLabels {
    if explanation.words.is_empty() {
        return MorphLabels::new("Explain", "Reading", "Read");
    }
    MorphLabels::new("Regenerate", "Reading", "Read")
}

fn button_state_of(explanation: &WordStream) -> MorphState {
    let is_thinking = explanation.status == StreamStatus::Thinking;
    let is_streaming = explanation.status == StreamStatus::Streaming;
    if is_thinking || is_streaming {
        return MorphState::Busy;
    }
    MorphState::Idle
}

struct WhyItMoved {
    key: Key,
    explanation: WordStream,
    on_explain: EventHandler<()>,
    is_explain_pressed: bool,
}

component!(WhyItMoved);

impl WhyItMoved {
    #[track_caller]
    pub fn new(explanation: WordStream) -> Self {
        Self {
            key: Key::here(),
            explanation,
            on_explain: Callback::new(|_| {}),
            is_explain_pressed: false,
        }
    }

    pub fn on_explain(mut self, on_explain: impl Fn(()) + 'static) -> Self {
        self.on_explain = Callback::new(on_explain);
        self
    }

    pub fn is_explain_pressed(mut self, is_explain_pressed: bool) -> Self {
        self.is_explain_pressed = is_explain_pressed;
        self
    }
}

impl RenderOnce for WhyItMoved {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self {
            explanation,
            on_explain,
            is_explain_pressed,
            ..
        } = self;

        let is_idle = explanation.status == StreamStatus::Idle;
        let is_thinking = explanation.status == StreamStatus::Thinking;
        let is_streaming = explanation.status == StreamStatus::Streaming;
        let has_words = !is_idle && !is_thinking;
        let has_text = !explanation.words.is_empty();
        let text = text_of(&explanation);
        let state = button_state_of(&explanation);
        let labels = labels_of(&explanation);
        let button_looks = pressed_quiet_of(is_explain_pressed);
        let shown = explanation.shown;
        let words = explanation.words;
        div()
            .look(
                Look::new()
                    .bg(theme().foreground.opacity(0.04))
                    .flex()
                    .flex_col()
                    .gap_2()
                    .rounded(theme().radius_lg)
                    .p_3(),
            )
            .child(
                div()
                    .look(Look::new().flex().items_center().justify_between().gap_2())
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .text_xs()
                                    .line_height(rems(1.0))
                                    .font_weight(FontWeight::MEDIUM),
                            )
                            .child("Why it moved"),
                    )
                    .child(
                        MorphButton::new()
                            .look(button_looks)
                            .r#type("button")
                            .size(ButtonSize::Sm)
                            .variant(ButtonVariant::Outline)
                            .state(state)
                            .labels(labels)
                            .on_click(move |_| on_explain.call(())),
                    ),
            )
            .child(
                div()
                    .look(
                        Look::new()
                            .grid()
                            .min_h(rems(3.75))
                            .text_size(px(13.0))
                            .line_height(rems(1.25)),
                    )
                    .when(is_idle, |parent| {
                        parent.child(
                            div()
                                .look(Look::new().text_color(theme().muted_foreground))
                                .child("Ask for a reading of what moved this figure"),
                        )
                    })
                    .when(has_text, |parent| {
                        parent.child(
                            div()
                                .look(Look::new().invisible().col_start(1).row_start(1))
                                .data("aria-hidden", true)
                                .child(text),
                        )
                    })
                    .when(is_thinking, |parent| {
                        parent.child(
                            div()
                                .look(
                                    Look::new()
                                        .col_start(1)
                                        .row_start(1)
                                        .flex()
                                        .flex_col()
                                        .gap_2()
                                        .pt_1(),
                                )
                                .child(Skeleton::new().look(Look::new().h_3().w_full()))
                                .child(Skeleton::new().look(Look::new().h_3().w_4_5())),
                        )
                    })
                    .when(has_words, |parent| {
                        parent.child(
                            div().look(Look::new().col_start(1).row_start(1)).child(
                                StreamedWords::new(words)
                                    .shown(shown)
                                    .is_streaming(is_streaming),
                            ),
                        )
                    }),
            )
    }
}

fn active_id_of(
    preview: Option<&'static str>,
    pinned: Option<&'static str>,
    spotlight: Option<&'static str>,
) -> Option<&'static str> {
    preview.or(pinned).or(spotlight)
}

fn active_of(ranked: &[Ranked], active_id: Option<&str>) -> Option<Ranked> {
    let found = ranked
        .iter()
        .find(|entry| Some(entry.driver.id) == active_id);
    found.copied()
}

fn caption_of(active: Option<&Ranked>, drivers: &[MetricDriver], unit: &str) -> String {
    if let Some(active) = active {
        let amount = format_signed(active.driver.contribution);
        let share = format_share(active.share);
        let name = active.driver.name;
        return format!("{name}: {amount} {unit}, {share} of what moved");
    }
    let (gains, losses) = totals_of(drivers);
    let gains = format_signed(gains);
    let losses = format_signed(losses);
    format!("Gains {gains} · Losses {losses}")
}

fn toggled_of(current: Option<&'static str>, id: &'static str) -> Option<&'static str> {
    if current == Some(id) {
        return None;
    }
    Some(id)
}

fn row_of(entry: &Ranked) -> DataRow {
    let contribution = format_signed(entry.driver.contribution);
    let share = format_share(entry.share);
    DataRow {
        id: entry.driver.id.to_string(),
        label: entry.driver.name.to_string(),
        cells: vec![contribution, share],
    }
}

struct MetricExplainer {
    key: Key,
    title: String,
    value: f64,
    previous: f64,
    unit: String,
    reference: String,
    drivers: Vec<MetricDriver>,
    explanation: WordStream,
    on_explain: EventHandler<()>,
    spotlight_id: Option<&'static str>,
    is_explain_pressed: bool,
}

component!(MetricExplainer);

impl MetricExplainer {
    #[track_caller]
    pub fn new(drivers: Vec<MetricDriver>, explanation: WordStream) -> Self {
        Self {
            key: Key::here(),
            title: String::new(),
            value: 0.0,
            previous: 0.0,
            unit: String::new(),
            reference: String::new(),
            drivers,
            explanation,
            on_explain: Callback::new(|_| {}),
            spotlight_id: None,
            is_explain_pressed: false,
        }
    }

    pub fn title(mut self, title: impl Into<String>) -> Self {
        self.title = title.into();
        self
    }

    pub fn value(mut self, value: f64) -> Self {
        self.value = value;
        self
    }

    pub fn previous(mut self, previous: f64) -> Self {
        self.previous = previous;
        self
    }

    pub fn unit(mut self, unit: impl Into<String>) -> Self {
        self.unit = unit.into();
        self
    }

    pub fn reference(mut self, reference: impl Into<String>) -> Self {
        self.reference = reference.into();
        self
    }

    pub fn on_explain(mut self, on_explain: impl Fn(()) + 'static) -> Self {
        self.on_explain = Callback::new(on_explain);
        self
    }

    pub fn spotlight_id(mut self, spotlight_id: &'static str) -> Self {
        self.spotlight_id = Some(spotlight_id);
        self
    }

    pub fn is_explain_pressed(mut self, is_explain_pressed: bool) -> Self {
        self.is_explain_pressed = is_explain_pressed;
        self
    }
}

impl RenderOnce for MetricExplainer {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            title,
            value,
            previous,
            unit,
            reference,
            drivers,
            explanation,
            on_explain,
            spotlight_id,
            is_explain_pressed,
            ..
        } = self;

        let preview_id = use_signal(window, cx, || None::<&'static str>);
        let pinned_id = use_signal(window, cx, || None::<&'static str>);
        let has_asked = use_signal(window, cx, || false);
        let difference = value - previous;
        let percent = percent_change_of(value, previous);
        let change = change_words_of(percent, &reference);
        let trend = trend_of(difference);
        let trend_icon = trend_icon_of(trend);
        let ranked = ranked_of(&drivers);
        let reach = reach_of(&drivers);
        let pinned = pinned_id();
        let active_id = active_id_of(preview_id(), pinned, spotlight_id);
        let active = active_of(&ranked, active_id);
        let figure = format_count(value);
        let driver_count = drivers.len();
        let summary = format!(
            "{figure} {unit}, {change}, with {driver_count} drivers ranked by how much each one counted."
        );
        let caption = caption_of(active.as_ref(), &drivers, &unit);
        let reading = spoken_stream_of(&explanation);
        let is_demonstrating = !has_asked();
        let spoken = spoken_unless(is_demonstrating, &reading).to_string();
        let rows: Vec<DataRow> = ranked.iter().map(row_of).collect();
        let table_caption = format!("What moved {title}");
        let columns = vec![
            String::from("Driver"),
            format!("Contribution in {unit}"),
            String::from("Share of what moved"),
        ];
        let signed_difference = format_signed(difference);
        let icon = trend_icon
            .draw()
            .look(Look::new().size_3p5().flex_shrink_0())
            .into_any_element();
        let explain_by_hand = move |()| {
            has_asked.set(true);
            on_explain.call(());
        };
        let toggle_pin = move |id: &'static str| {
            let current = *pinned_id.peek();
            pinned_id.set(toggled_of(current, id));
        };
        ChartCard::new()
            .look(Look::new().w_full())
            .title(title)
            .note("Illustrative")
            .summary(summary)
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
                                            .line_height(rems(2.25))
                                            .font_weight(FontWeight::SEMIBOLD),
                                    )
                                    .value(value)
                                    .format(COUNT_FORMAT),
                            )
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .text_color(theme().muted_foreground)
                                            .text_size(px(13.0)),
                                    )
                                    .child(unit),
                            ),
                    )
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
                            .child(icon)
                            .child(
                                html::inline().child(format!("{change} ")).child(
                                    div()
                                        .look(Look::new().tabular())
                                        .child(format!("({signed_difference})")),
                                ),
                            ),
                    ),
            )
            .child(
                WhyItMoved::new(explanation)
                    .on_explain(explain_by_hand)
                    .is_explain_pressed(is_explain_pressed),
            )
            .child(
                div()
                    .look(Look::new().flex().flex_col().gap_1p5())
                    .child(
                        TotalBar::new(ranked.clone())
                            .when_some(active_id, |parent, active_id| parent.active_id(active_id)),
                    )
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .text_color(theme().muted_foreground)
                                    .min_h_8()
                                    .text_xs()
                                    .line_height(rems(1.0))
                                    .tabular()
                                    .at_container(px(384.0), |look| look.min_h_0()),
                            )
                            .child(caption),
                    ),
            )
            .child(
                div()
                    .look(Look::new().flex().flex_col().gap_1())
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .text_xs()
                                    .line_height(rems(1.0))
                                    .font_weight(FontWeight::MEDIUM),
                            )
                            .child("What moved it"),
                    )
                    .child(
                        div()
                            .look(Look::new().mx_neg_2().flex().flex_col())
                            .role(Role::List)
                            .children(ranked.into_iter().map(|entry| {
                                div().id(entry.driver.id).child(
                                    DriverRow::new(entry, reach)
                                        .is_pinned(pinned == Some(entry.driver.id))
                                        .is_lit(active_id == Some(entry.driver.id))
                                        .on_preview({
                                            let preview_id = preview_id.clone();
                                            move |id| preview_id.set(id)
                                        })
                                        .on_toggle_pin(toggle_pin),
                                )
                            })),
                    ),
            )
            .child(LiveRegion::new().message(spoken))
            .child(DataTable::new(columns, rows).caption(table_caption))
    }
}

const DRIVERS: [MetricDriver; 5] = [
    MetricDriver {
        id: "signups",
        name: "New signups",
        contribution: 48.0,
    },
    MetricDriver {
        id: "returning",
        name: "Returning teams",
        contribution: 39.0,
    },
    MetricDriver {
        id: "mobile",
        name: "Mobile release",
        contribution: 21.0,
    },
    MetricDriver {
        id: "season",
        name: "Seasonal dip",
        contribution: -18.0,
    },
    MetricDriver {
        id: "trials",
        name: "Trials that ended",
        contribution: -15.0,
    },
];

const ACTIVE_TEAMS: f64 = 1284.0;

const READINGS: [&str; 2] = [
    "Most of the lift came from new signups after the launch on Tuesday, and from teams that came back once the mobile release fixed sign-in. A seasonal dip and a handful of trials that ended held the week back by 33 teams.",
    "New signups and returning teams added 87 active teams between them, and the mobile release brought 21 more. Without the seasonal dip and the trials that ended, the week would have closed 33 teams higher.",
];

const THINK_MS: u64 = 900;

const WORD_MS: u64 = 55;

const EXPLAIN: &str = "explain";

fn driver_id_of(driver: &MetricDriver) -> &'static str {
    driver.id
}

fn contribution_of(driver: &MetricDriver) -> f64 {
    driver.contribution
}

fn teams_last_week() -> f64 {
    let contributions: Vec<f64> = DRIVERS.iter().map(contribution_of).collect();
    let moved = sum_of(&contributions);
    ACTIVE_TEAMS - moved
}

fn read_after_ms() -> u64 {
    let second_reading_words = words_of(READINGS[1]);
    let writing_ms = second_reading_words.len() as u64 * WORD_MS;
    THINK_MS + writing_ms + 2000
}

pub struct Chart07 {
    key: Key,
}

component!(Chart07);
ndekoui_gpui::default_new!(Chart07);

#[allow(dead_code)]
impl Chart07 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Chart07 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let turn = use_signal(window, cx, || 0_usize);
        let spotlight = use_signal(window, cx, || None::<&'static str>);
        let streamer = use_word_stream(window, cx, arrived_stream_of(READINGS[0]));
        let (pressed, press) = use_press::<&'static str>(window, cx);
        let timing = StreamTiming {
            think_ms: THINK_MS,
            word_ms: WORD_MS,
        };
        let explain = {
            let streamer = streamer.clone();
            let turn = turn.clone();
            move || {
                let following = *turn.peek() + 1;
                let next = following % READINGS.len();
                turn.set(next);
                streamer.start(READINGS[next], timing);
            }
        };
        let reset_demo = {
            let spotlight = spotlight.clone();
            let streamer = streamer.clone();
            move || {
                turn.set(0);
                spotlight.set(None);
                let first_reading = arrived_stream_of(READINGS[0]);
                streamer.show(first_reading);
            }
        };
        let set_spotlight = {
            let spotlight = spotlight.clone();
            move |id: &'static str| spotlight.set(Some(id))
        };
        let driver_ids: Vec<&'static str> = DRIVERS.iter().map(driver_id_of).collect();
        let walk = WalkOptions {
            start_after: 1300,
            step_ms: 750,
        };
        let press_lead = PRESS_LEAD_MS as f64;
        let read_after = read_after_ms() as f64;
        let mut steps = walk_steps(&driver_ids, set_spotlight, walk);
        steps.push(AutoplayStep::new(900.0, {
            let spotlight = spotlight.clone();
            move || spotlight.set(None)
        }));
        steps.push(AutoplayStep::new(600.0, move || press.call(EXPLAIN)));
        steps.push(AutoplayStep::new(press_lead, explain.clone()));
        steps.push(AutoplayStep::new(read_after, hold));
        let options = AutoplayOptions::new()
            .loop_after(1600.0)
            .on_reset(reset_demo);
        let (demo, kept) = use_chart_demo(window, cx, steps, options);
        let spotlight_id = while_demonstrating(demo.is_autoplaying(), spotlight());
        let is_explain_pressed = pressed() == Some(EXPLAIN);
        div()
            .look(cn([
                Look::new()
                    .flex()
                    .min_h(rems(32.5))
                    .w_full()
                    .max_w(rems(30.0)),
                Look::new().min_h(kept.min_height()),
            ]))
            .child(
                MetricExplainer::new(DRIVERS.to_vec(), streamer.stream())
                    .title("Weekly active teams")
                    .value(ACTIVE_TEAMS)
                    .previous(teams_last_week())
                    .unit("teams")
                    .reference("last week")
                    .on_explain(move |()| explain())
                    .when_some(spotlight_id, |parent, spotlight_id| {
                        parent.spotlight_id(spotlight_id)
                    })
                    .is_explain_pressed(is_explain_pressed),
            )
            .child(demo.probe())
            .child(kept.probe())
    }
}
