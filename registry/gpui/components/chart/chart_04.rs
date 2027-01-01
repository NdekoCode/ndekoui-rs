use ndekoui_gpui::drawing::Roots;
use ndekoui_gpui::motion::{CubicBezier, Transition, use_moving_value};
use ndekoui_gpui::prelude::*;

use crate::components::core::word_roll::WordRoll;
use crate::components::hooks::use_autoplay::{AutoplayOptions, AutoplayStep};
use crate::components::lib::demonstration::hold;
use crate::components::ui::live_region::LiveRegion;

use super::parts::axis::position_labels_of;
use super::parts::chart_card::ChartCard;
use super::parts::data_table::{DataRow, DataTable};
use super::parts::demo::{WalkOptions, walk_steps, while_demonstrating};
use super::parts::format::{
    day_labels_of, format_compact, format_count, format_signed, js_number, noun_of,
    percent_change_of,
};
use super::parts::morph_path::{MorphPath, line_stroke_look};
use super::parts::path::{area_path_of, line_path_of, plot_points_of, y_of};
use super::parts::plot::{PathLayer, PlotFrame};
use super::parts::readout::{Readout, ReadoutDot, ReadoutRow, ReadoutTitle};
use super::parts::scale::{
    Scale, clamp_index, column_center_of, extent_of, nice_scale_of, positions_to,
};
use super::parts::use_chart_demo::use_chart_demo;
use super::parts::use_plot_width::use_plot_width;
use super::parts::use_reading::{reading_aloud, use_reading};

const PLOT_HEIGHT: f64 = 176.0;

const MAX_LINES: f64 = 4.0;

const FALLBACK_WIDTH: f64 = 360.0;

/// Room for the thickness of the line at the top and at the bottom of the plot.
const CLIP_MARGIN: f64 = 8.0;

const GLIDE: Transition = Transition::tween(0.3, CubicBezier::new(0.23, 1.0, 0.32, 1.0));

/// A number that glides with the level. Reduced motion puts it there at once.
#[track_caller]
fn use_glide(window: &mut Window, cx: &mut App, target: f64) -> f64 {
    let is_still = prefers_reduced_motion(cx);
    let motion = if is_still { Transition::Instant } else { GLIDE };
    use_moving_value(window, cx, target, &motion, 0.0)
}

/// Shows what is drawn between two heights of the plot.
fn band_between(top: f64, bottom: f64, drawing: Roots) -> impl IntoElement {
    let height = bottom - top;
    div()
        .absolute()
        .left_0()
        .right_0()
        .top(px(top as f32))
        .h(px(height as f32))
        .overflow_hidden()
        .child(
            div()
                .absolute()
                .left_0()
                .right_0()
                .top(px(-top as f32))
                .h(px(PLOT_HEIGHT as f32))
                .children(drawing),
        )
}

fn figure_look() -> Look {
    Look::new()
        .text_color(theme().foreground)
        .font_weight(FontWeight::MEDIUM)
}

fn sentence_look() -> Look {
    Look::new()
        .text_color(theme().muted_foreground)
        .text_sm()
        .line_height(rems(1.5))
}

const TITLE: &str = "Signups per day";

const VALUE_NOUN: &str = "signups";

const POSITION_NOUN: &str = "day";

const SIGNUPS: [f64; 30] = [
    92.0, 96.0, 101.0, 98.0, 104.0, 88.0, 84.0, 99.0, 105.0, 109.0, 112.0, 108.0, 86.0, 82.0, 97.0,
    94.0, 90.0, 93.0, 79.0, 76.0, 88.0, 95.0, 104.0, 110.0, 118.0, 121.0, 104.0, 99.0, 124.0,
    128.0,
];

const FIRST_LEVEL: usize = 11;

const DIP_LEVEL: usize = 19;

const PEAK_LEVEL: usize = 25;

const WALK_STEP_MS: u64 = 150;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Side {
    Above,
    Below,
    Level,
}

fn side_color_of(side: Side) -> Hsla {
    match side {
        Side::Above => theme().primary,
        Side::Below => theme().destructive,
        Side::Level => theme().foreground,
    }
}

fn side_name_of(side: Side) -> &'static str {
    match side {
        Side::Above => "above",
        Side::Below => "below",
        Side::Level => "level",
    }
}

fn side_of(difference: f64) -> Side {
    if difference > 0.0 {
        return Side::Above;
    }
    if difference < 0.0 {
        return Side::Below;
    }
    Side::Level
}

fn change_words_of(percent: f64) -> String {
    if percent == 0.0 {
        return String::from("level");
    }
    let size = js_number(percent.abs());
    if percent > 0.0 {
        return format!("up {size}%");
    }
    format!("down {size}%")
}

fn comparison_of(difference: f64, baseline_label: &str) -> String {
    let side = side_of(difference);
    if side == Side::Level {
        return format!("the level, {baseline_label}");
    }
    let name = side_name_of(side);
    format!("{name} {baseline_label}")
}

fn level_place_look(level_top: f64) -> Look {
    Look::new()
        .pointer_events_none()
        .absolute()
        .top(px(level_top as f32))
}

#[derive(Clone, Copy, Debug, PartialEq)]
struct Standing {
    percent: f64,
    since: usize,
    above: usize,
}

fn standing_of(values: &[f64], baseline_index: usize) -> Standing {
    let level = values.get(baseline_index).copied().unwrap_or(0.0);
    let later = values.get(baseline_index + 1..).unwrap_or_default();
    let latest = later.last().copied().unwrap_or(level);
    let above = later.iter().filter(|value| **value > level).count();
    Standing {
        percent: percent_change_of(latest, level),
        since: later.len(),
        above,
    }
}

fn positions_of(since: usize) -> &'static str {
    noun_of(since as f64, POSITION_NOUN, "days")
}

fn summary_of(standing: &Standing, level_label: &str) -> String {
    let change = change_words_of(standing.percent);
    let positions = positions_of(standing.since);
    let above = standing.above;
    let since = standing.since;
    format!(
        "{VALUE_NOUN} against {level_label}: {change} since, above it on {above} of {since} {positions}."
    )
}

struct Sentence {
    key: Key,
    standing: Standing,
    baseline_label: String,
}

component!(Sentence);

impl Sentence {
    #[track_caller]
    pub fn new(standing: Standing) -> Self {
        Self {
            key: Key::here(),
            standing,
            baseline_label: String::new(),
        }
    }

    pub fn baseline_label(mut self, baseline_label: impl Into<String>) -> Self {
        self.baseline_label = baseline_label.into();
        self
    }
}

impl RenderOnce for Sentence {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self {
            standing,
            baseline_label,
            ..
        } = self;

        if standing.since == 0 {
            return div()
                .look(sentence_look())
                .child(div().look(figure_look()).child(baseline_label))
                .child(format!(
                    " is the latest {POSITION_NOUN}. Pick an earlier one to compare from."
                ))
                .into_any_element();
        }
        let positions = positions_of(standing.since);
        let tally = format!("{} of {}", standing.above, standing.since);
        div()
            .look(sentence_look())
            .child("Since ")
            .child(WordRoll::new().look(figure_look()).text(baseline_label))
            .child(format!(", {VALUE_NOUN} are "))
            .child(
                WordRoll::new()
                    .look(figure_look())
                    .text(change_words_of(standing.percent))
                    .value(standing.percent),
            )
            .child(format!(" and stayed above that {POSITION_NOUN} on "))
            .child(
                WordRoll::new()
                    .look(figure_look())
                    .text(tally)
                    .value(standing.above as f64),
            )
            .child(format!(" {positions}"))
            .into_any_element()
    }
}

struct BaselineChart {
    key: Key,
    baseline_index: usize,
    on_baseline_change: Callback<usize>,
    guide_index: Option<usize>,
}

component!(BaselineChart);

impl BaselineChart {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            baseline_index: 0,
            on_baseline_change: Callback::new(|_| {}),
            guide_index: None,
        }
    }

    pub fn baseline_index(mut self, baseline_index: usize) -> Self {
        self.baseline_index = baseline_index;
        self
    }

    pub fn on_baseline_change(mut self, on_baseline_change: impl Fn(usize) + 'static) -> Self {
        self.on_baseline_change = Callback::new(on_baseline_change);
        self
    }

    pub fn guide_index(mut self, guide_index: usize) -> Self {
        self.guide_index = Some(guide_index);
        self
    }
}

impl RenderOnce for BaselineChart {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            baseline_index,
            on_baseline_change,
            guide_index,
            ..
        } = self;

        let labels = use_hook(window, cx, || day_labels_of("2026-03-01", 30, 1));
        let plot_width = use_plot_width(window, cx, FALLBACK_WIDTH);
        let values = SIGNUPS;
        let count = values.len();
        let last_index = count.saturating_sub(1);
        let level_index = clamp_index(baseline_index, 0, last_index);
        let level_value = values[level_index];
        let level_label = labels.get(level_index).cloned().unwrap_or_default();
        let extent = extent_of(&values);
        let scale: Scale = nice_scale_of(extent, MAX_LINES);
        let domain = scale.domain();
        let points = plot_points_of(&values, domain, PLOT_HEIGHT);
        let level_y = y_of(level_value, domain, PLOT_HEIGHT);
        let line = line_path_of(&points);
        let area = area_path_of(&points, level_y);
        let standing = standing_of(&values, level_index);
        let reading = use_reading(
            window,
            cx,
            count,
            last_index,
            guide_index,
            Some(on_baseline_change),
        );
        let shown_index = reading.shown_index();
        let shown_label = labels.get(shown_index).cloned().unwrap_or_default();
        let shown_number = values[shown_index];
        let shown_top = y_of(shown_number, domain, PLOT_HEIGHT);
        let shown_difference = shown_number - level_value;
        let shown_color = side_color_of(side_of(shown_difference));
        let shown_value = format_count(shown_number);
        let shown_comparison = comparison_of(shown_difference, &level_label);
        let level_ratio = column_center_of(level_index, count.max(1));
        let has_values = count > 0;
        let is_readout_shown = reading.is_active() && has_values;
        let shown_gap = format_signed(shown_difference);
        let summary = summary_of(&standing, &level_label);
        let spoken_reading =
            format!("{shown_label}: {shown_value} {VALUE_NOUN}, {shown_gap}, {shown_comparison}");
        let spoken = reading_aloud(reading.is_reading_by_keys(), spoken_reading);
        let rows: Vec<DataRow> = labels
            .iter()
            .enumerate()
            .map(|(index, label)| {
                let value = values.get(index).copied().unwrap_or(0.0);
                let difference = value - level_value;
                DataRow {
                    id: format!("{index}-{label}"),
                    label: label.clone(),
                    cells: vec![format_count(value), format_signed(difference)],
                }
            })
            .collect();
        let columns = vec![
            POSITION_NOUN.to_string(),
            VALUE_NOUN.to_string(),
            format!("Against {level_label}"),
        ];
        let axis_labels = position_labels_of(&labels, plot_width.width(), None);
        let level_top = use_glide(window, cx, level_y);
        let level_share = use_glide(window, cx, level_ratio);
        let primary_line = cn([line_stroke_look(), Look::new().stroke(theme().primary)]);
        let destructive_line = cn([line_stroke_look(), Look::new().stroke(theme().destructive)]);
        let ratio = column_center_of(shown_index, count.max(1));
        let readout_top = shown_top.min(level_y);
        let tick_format = use_callback(window, cx, format_compact);
        ChartCard::new()
            .look(Look::new().w_full())
            .title(TITLE)
            .note("Illustrative")
            .summary(summary)
            .child(Sentence::new(standing).baseline_label(level_label.clone()))
            .child(
                PlotFrame::new(
                        scale,
                        move |event| tick_format.call(event),
                        axis_labels,
                        plot_width,
                        reading.clone(),
                    )
                    .label(
                        format!(
                            "{TITLE}. Use the arrow keys to read each {POSITION_NOUN}, and Enter to compare from it."
                        ),
                    )
                    .height(PLOT_HEIGHT)
                    .plot_look(Look::new().cursor_pointer())
                    .child(
                        PathLayer::new()
                            .height(PLOT_HEIGHT)
                            .child(band_between(
                                -CLIP_MARGIN,
                                level_top,
                                Roots::new()
                                    .child(
                                        MorphPath::new()
                                            .look(Look::new().fill(theme().primary.opacity(0.12)))
                                            .d(area.clone()),
                                    )
                                    .child(MorphPath::new().look(primary_line).d(line.clone())),
                            ))
                            .child(band_between(
                                level_top,
                                PLOT_HEIGHT + CLIP_MARGIN,
                                Roots::new()
                                    .child(
                                        MorphPath::new()
                                            .look(
                                                Look::new().fill(theme().destructive.opacity(0.12)),
                                            )
                                            .d(area),
                                    )
                                    .child(MorphPath::new().look(destructive_line).d(line)),
                            )),
                    )
                    .child(
                        div()
                            .look(level_place_look(level_top).left_0().right_0())
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .hairline_t()
                                            .border_color(theme().foreground.opacity(0.4))
                                            .absolute()
                                            .left_0()
                                            .right_0()
                                            .top_0(),
                                    ),
                            ),
                    )
                    .child(
                        div()
                            .look(level_place_look(level_top).left(relative(level_share as f32)).size_0())
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .bg(theme().foreground)
                                            .ring(px(2.0), theme().card)
                                            .absolute()
                                            .size_2p5()
                                            .translate(relative(-0.5), relative(-0.5))
                                            .rounded_full(),
                                    ),
                            ),
                    )
                    .child(
                        Readout::new()
                            .ratio(ratio)
                            .top(readout_top)
                            .is_visible(is_readout_shown)
                            .is_gliding(reading.is_gliding())
                            .marks(
                                ReadoutDot::new()
                                    .top(shown_top)
                                    .color(shown_color)
                                    .into_any_element(),
                            )
                            .child(ReadoutTitle::new().child(shown_label))
                            .child(ReadoutRow::new().value(shown_value).name(VALUE_NOUN))
                            .child(
                                ReadoutRow::new()
                                    .value(shown_gap)
                                    .name(shown_comparison)
                                    .color(shown_color),
                            ),
                    ),
            )
            .child(
                div()
                    .look(
                        Look::new()
                            .text_color(theme().muted_foreground)
                            .text_xs()
                            .line_height(rems(1.0)),
                    )
                    .child(
                        format!(
                            "Click a {POSITION_NOUN}, or press Enter on it, to compare from there"
                        ),
                    ),
            )
            .child(LiveRegion::new().message(spoken))
            .child(
                DataTable::new(columns, rows)
                    .caption(format!("{TITLE}, compared with {level_label}")),
            )
    }
}

pub struct Chart04 {
    key: Key,
}

component!(Chart04);
ndekoui_gpui::default_new!(Chart04);

#[allow(dead_code)]
impl Chart04 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Chart04 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let baseline_index = use_signal(window, cx, || FIRST_LEVEL);
        let guide = use_signal(window, cx, || None::<usize>);
        let set_guide = {
            let guide = guide.clone();
            move |position: usize| guide.set(Some(position))
        };
        let walk = |start_after: u64| WalkOptions {
            start_after,
            step_ms: WALK_STEP_MS,
        };
        let to_dip = positions_to(FIRST_LEVEL, DIP_LEVEL);
        let to_peak = positions_to(DIP_LEVEL, PEAK_LEVEL);
        let back_to_first = positions_to(PEAK_LEVEL, FIRST_LEVEL);
        let mut steps = vec![AutoplayStep::new(1200.0, {
            let guide = guide.clone();
            move || guide.set(Some(FIRST_LEVEL))
        })];
        steps.extend(walk_steps(&to_dip, set_guide, walk(500)));
        steps.push(AutoplayStep::new(500.0, {
            let baseline_index = baseline_index.clone();
            move || baseline_index.set(DIP_LEVEL)
        }));
        steps.extend(walk_steps(&to_peak, set_guide, walk(1900)));
        steps.push(AutoplayStep::new(500.0, {
            let baseline_index = baseline_index.clone();
            move || baseline_index.set(PEAK_LEVEL)
        }));
        steps.extend(walk_steps(&back_to_first, set_guide, walk(1900)));
        steps.push(AutoplayStep::new(500.0, {
            let baseline_index = baseline_index.clone();
            move || baseline_index.set(FIRST_LEVEL)
        }));
        steps.push(AutoplayStep::new(1200.0, {
            let guide = guide.clone();
            move || guide.set(None)
        }));
        steps.push(AutoplayStep::new(800.0, hold));
        let options = AutoplayOptions::new().loop_after(1800.0).on_reset({
            let baseline_index = baseline_index.clone();
            let guide = guide.clone();
            move || {
                baseline_index.set(FIRST_LEVEL);
                guide.set(None);
            }
        });
        let (demo, kept) = use_chart_demo(window, cx, steps, options);
        let guide_index = while_demonstrating(demo.is_autoplaying(), guide());
        let change_baseline = use_callback(window, cx, {
            let baseline_index = baseline_index.clone();
            move |index: usize| baseline_index.set(index)
        });
        div()
            .look(cn([
                Look::new()
                    .flex()
                    .min_h(rems(23.5))
                    .w_full()
                    .max_w(rems(34.0)),
                Look::new().min_h(kept.min_height()),
            ]))
            .child(
                BaselineChart::new()
                    .baseline_index(baseline_index())
                    .on_baseline_change(move |event| change_baseline.call(event))
                    .when_some(guide_index, |parent, guide_index| {
                        parent.guide_index(guide_index)
                    }),
            )
            .child(demo.probe())
            .child(kept.probe())
    }
}
