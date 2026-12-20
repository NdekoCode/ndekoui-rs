use dioxus::prelude::*;
use ndekoui_dioxus::cn;

use self::parts::axis::position_labels_of;
use self::parts::chart_card::ChartCard;
use self::parts::data_table::{DataRow, DataTable};
use self::parts::demo::{WalkOptions, walk_steps, while_demonstrating};
use self::parts::format::{
    day_labels_of, format_compact, format_count, format_signed, js_number, noun_of,
    percent_change_of, to_fixed,
};
use self::parts::morph_path::{LINE_STROKE, MorphPath};
use self::parts::path::{VIEW_WIDTH, area_path_of, line_path_of, plot_points_of, y_of};
use self::parts::plot::{PathLayer, PlotFrame};
use self::parts::readout::{Readout, ReadoutDot, ReadoutRow, ReadoutTitle};
use self::parts::scale::{
    Scale, clamp_index, column_center_of, extent_of, nice_scale_of, positions_to,
};
use self::parts::use_chart_demo::use_chart_demo;
use self::parts::use_plot_width::use_plot_width;
use self::parts::use_reading::{reading_aloud, use_reading};
use self::parts::use_svg_id::use_svg_id;
use crate::components::motion_word_roll::WordRoll;
use crate::components::use_autoplay::{AutoplayOptions, AutoplayStep};
use crate::components::demonstration::hold;
use crate::components::live_region::LiveRegion;

const PLOT_HEIGHT: f64 = 176.0;

const MAX_LINES: f64 = 4.0;

const FALLBACK_WIDTH: f64 = 360.0;

/// The clips reach past the plot, so the stroke of a line that touches an edge is not cut in half.
const CLIP_MARGIN: f64 = 8.0;

const CLIP_TOP: f64 = -CLIP_MARGIN;

const CLIP_BOTTOM: f64 = PLOT_HEIGHT + CLIP_MARGIN;

const GLIDE: &str = "transition-transform duration-300 ease-(--ease-out-strong)";

const FIGURE: &str = "text-foreground font-medium";

const SENTENCE: &str = "text-muted-foreground text-sm leading-6 text-pretty";

const TITLE: &str = "Signups per day";

const VALUE_NOUN: &str = "signups";

const POSITION_NOUN: &str = "day";

const SIGNUPS: [f64; 30] = [
    92.0, 96.0, 101.0, 98.0, 104.0, 88.0, 84.0, 99.0, 105.0, 109.0, 112.0, 108.0, 86.0, 82.0, 97.0,
    94.0, 90.0, 93.0, 79.0, 76.0, 88.0, 95.0, 104.0, 110.0, 118.0, 121.0, 104.0, 99.0, 124.0,
    128.0,
];

/// The day the demonstration starts from, and the two it compares from in turn.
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

fn side_color_of(side: Side) -> &'static str {
    match side {
        Side::Above => "var(--primary)",
        Side::Below => "var(--destructive)",
        Side::Level => "var(--foreground)",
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

/// A band across the whole plot from one height to another, as the outline of a clip.
fn band_clip_of(top: f64, bottom: f64) -> String {
    let high = to_fixed(top, 1);
    let low = to_fixed(bottom, 1);
    let width = js_number(VIEW_WIDTH);
    format!("M0 {high} L{width} {high} L{width} {low} L0 {low} Z")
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

/// How a position compares with the level, in words: a colour alone would not say it.
fn comparison_of(difference: f64, baseline_label: &str) -> String {
    let side = side_of(difference);
    if side == Side::Level {
        return format!("the level, {baseline_label}");
    }
    let name = side_name_of(side);
    format!("{name} {baseline_label}")
}

#[derive(Clone, Copy, Debug, PartialEq)]
struct Standing {
    /// The latest value against the level, as a whole percentage.
    percent: f64,
    /// The positions after the level, and how many of them sit above it.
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

/// The chart in words. Only what changed rolls when the level moves.
#[component]
fn Sentence(standing: Standing, baseline_label: String) -> Element {
    if standing.since == 0 {
        return rsx! {
            p { class: SENTENCE,
                span { class: FIGURE, "{baseline_label}" }
                " is the latest {POSITION_NOUN}. Pick an earlier one to compare from."
            }
        };
    }
    let positions = positions_of(standing.since);
    let tally = format!("{} of {}", standing.above, standing.since);
    rsx! {
        p { class: SENTENCE,
            "Since "
            WordRoll { text: baseline_label, class: FIGURE }
            ", {VALUE_NOUN} are "
            WordRoll {
                text: change_words_of(standing.percent),
                value: standing.percent,
                class: FIGURE,
            }
            " and stayed above that {POSITION_NOUN} on "
            WordRoll { text: tally, value: standing.above as f64, class: FIGURE }
            " {positions}"
        }
    }
}

/// Signups per day against one day picked as the level: what sits above it is drawn in the primary
/// colour, what falls below in red. A click or Enter on a day makes it the level.
#[component]
fn BaselineChart(
    baseline_index: usize,
    on_baseline_change: Callback<usize>,
    guide_index: Option<usize>,
) -> Element {
    let labels = use_hook(|| day_labels_of("2026-03-01", 30, 1));
    let plot_width = use_plot_width(FALLBACK_WIDTH);
    let above_clip_id = use_svg_id("above-level");
    let below_clip_id = use_svg_id("below-level");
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
    let reading = use_reading(count, last_index, guide_index, Some(on_baseline_change));
    let shown_index = reading.shown_index();
    let shown_label = labels.get(shown_index).cloned().unwrap_or_default();
    let shown_number = values[shown_index];
    let shown_top = y_of(shown_number, domain, PLOT_HEIGHT);
    let shown_difference = shown_number - level_value;
    let shown_color = side_color_of(side_of(shown_difference));
    let shown_value = format_count(shown_number);
    let shown_comparison = comparison_of(shown_difference, &level_label);
    let level_ratio = column_center_of(level_index, count.max(1));
    let level_share = js_number(level_ratio * 100.0);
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
    let above_clip = band_clip_of(CLIP_TOP, level_y);
    let below_clip = band_clip_of(level_y, CLIP_BOTTOM);
    let level_top = js_number(level_y);
    let level_line_classes = cn(&["pointer-events-none absolute inset-x-0 top-0", GLIDE]);
    let level_dot_classes = cn(&["pointer-events-none absolute top-0 left-0 size-0", GLIDE]);
    let primary_line = cn(&[LINE_STROKE, "stroke-primary"]);
    let destructive_line = cn(&[LINE_STROKE, "stroke-destructive"]);
    let ratio = column_center_of(shown_index, count.max(1));
    let readout_top = shown_top.min(level_y);
    let tick_format = use_callback(format_compact);
    rsx! {
        ChartCard {
            title: TITLE,
            note: "Illustrative",
            summary,
            class: "w-full",
            Sentence { standing, baseline_label: level_label.clone() }
            PlotFrame {
                label: "{TITLE}. Use the arrow keys to read each {POSITION_NOUN}, and Enter to compare from it.",
                scale,
                height: PLOT_HEIGHT,
                format_tick: tick_format,
                axis_labels,
                plot_width,
                reading,
                plot_class: "cursor-pointer",
                PathLayer { height: PLOT_HEIGHT,
                    defs {
                        clipPath { id: "{above_clip_id}",
                            MorphPath { d: above_clip }
                        }
                        clipPath { id: "{below_clip_id}",
                            MorphPath { d: below_clip }
                        }
                    }
                    g { "clip-path": "url(#{above_clip_id})",
                        MorphPath { d: area.clone(), class: "fill-primary/12" }
                        MorphPath { d: line.clone(), class: primary_line }
                    }
                    g { "clip-path": "url(#{below_clip_id})",
                        MorphPath { d: area, class: "fill-destructive/12" }
                        MorphPath { d: line, class: destructive_line }
                    }
                }
                div {
                    "aria-hidden": "true",
                    class: "{level_line_classes}",
                    style: "transform:translateY({level_top}px)",
                    span { class: "hairline-t border-foreground/40 absolute inset-x-0 top-0" }
                }
                div {
                    "aria-hidden": "true",
                    class: "{level_dot_classes}",
                    style: "transform:translate({level_share}cqw, {level_top}px)",
                    span { class: "bg-foreground ring-card absolute size-2.5 -translate-1/2 rounded-full ring-2" }
                }
                Readout {
                    ratio,
                    top: readout_top,
                    is_visible: is_readout_shown,
                    is_gliding: reading.is_gliding(),
                    marks: rsx! {
                        ReadoutDot { top: shown_top, color: shown_color }
                    },
                    ReadoutTitle { "{shown_label}" }
                    ReadoutRow { value: shown_value, name: VALUE_NOUN }
                    ReadoutRow {
                        value: shown_gap,
                        name: shown_comparison,
                        color: shown_color,
                    }
                }
            }
            p { class: "text-muted-foreground text-xs",
                "Click a {POSITION_NOUN}, or press Enter on it, to compare from there"
            }
            LiveRegion { message: spoken }
            DataTable {
                caption: format!("{TITLE}, compared with {level_label}"),
                columns,
                rows,
            }
        }
    }
}

/// Signups per day compared with one day: the demonstration walks to a dip and makes it the level,
/// then to a peak, then back, and the sentence above rolls only the words that change.
#[component]
pub fn Chart04() -> Element {
    let mut baseline_index = use_signal(|| FIRST_LEVEL);
    let mut guide = use_signal(|| None::<usize>);
    let set_guide = move |position: usize| guide.set(Some(position));
    let walk = |start_after: u64| WalkOptions {
        start_after,
        step_ms: WALK_STEP_MS,
    };
    let to_dip = positions_to(FIRST_LEVEL, DIP_LEVEL);
    let to_peak = positions_to(DIP_LEVEL, PEAK_LEVEL);
    let back_to_first = positions_to(PEAK_LEVEL, FIRST_LEVEL);
    let mut steps = vec![AutoplayStep::new(1200.0, move || {
        guide.set(Some(FIRST_LEVEL))
    })];
    steps.extend(walk_steps(&to_dip, set_guide, walk(500)));
    steps.push(AutoplayStep::new(500.0, move || {
        baseline_index.set(DIP_LEVEL)
    }));
    steps.extend(walk_steps(&to_peak, set_guide, walk(1900)));
    steps.push(AutoplayStep::new(500.0, move || {
        baseline_index.set(PEAK_LEVEL)
    }));
    steps.extend(walk_steps(&back_to_first, set_guide, walk(1900)));
    steps.push(AutoplayStep::new(500.0, move || {
        baseline_index.set(FIRST_LEVEL)
    }));
    steps.push(AutoplayStep::new(1200.0, move || guide.set(None)));
    steps.push(AutoplayStep::new(800.0, hold));
    let options = AutoplayOptions::new().loop_after(1800.0).on_reset(move || {
        baseline_index.set(FIRST_LEVEL);
        guide.set(None);
    });
    let (demo, kept) = use_chart_demo(steps, options);
    let guide_index = while_demonstrating(demo.is_autoplaying(), guide());
    let change_baseline = use_callback(move |index: usize| baseline_index.set(index));
    rsx! {
        div {
            class: "flex min-h-[23.5rem] w-full max-w-[34rem]",
            "data-ndekoui-autoplay": demo.mark(),
            "data-ndekoui-kept-height": kept.mark(),
            onmounted: move |event| {
                demo.on_mounted(event.clone());
                kept.on_mounted(event);
            },
            BaselineChart {
                baseline_index: baseline_index(),
                on_baseline_change: change_baseline,
                guide_index,
            }
        }
    }
}

/// The parts this component shares with others of its category.
pub mod parts;
