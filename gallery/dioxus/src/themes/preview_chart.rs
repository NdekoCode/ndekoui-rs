//! The preview's chart, as `PreviewChart` in `preview-parts.tsx` draws it
//! with the `AreaChart` of chart-03. The registry's chart-03 keeps its
//! `AreaChart` to itself, bound to its own figures, so this one is put
//! together from the same chart parts.

use dioxus::prelude::*;
use ndekoui_dioxus::cn;

use crate::components::chart::parts::axis::position_labels_of;
use crate::components::chart::parts::chart_card::ChartCard;
use crate::components::chart::parts::data_table::{DataRow, DataTable};
use crate::components::chart::parts::format::{format_compact, format_count};
use crate::components::chart::parts::morph_path::{LINE_STROKE, MorphPath};
use crate::components::chart::parts::path::{
    area_path_of, densify_of, line_path_of, plot_points_of, y_of,
};
use crate::components::chart::parts::plot::{PathLayer, PlotFrame};
use crate::components::chart::parts::readout::{Readout, ReadoutDot, ReadoutRow, ReadoutTitle};
use crate::components::chart::parts::scale::{
    column_center_of, extent_of, nice_scale_of, with_zero,
};
use crate::components::chart::parts::use_plot_width::use_plot_width;
use crate::components::chart::parts::use_reading::{reading_aloud, use_reading};
use crate::components::ui::live_region::LiveRegion;
use crate::components::ui::segments::{Segment, Segments};

const VALUE_NAME: &str = "Signups";

const PLOT_HEIGHT: f64 = 160.0;

const MAX_LINES: f64 = 4.0;

/// The curve is drawn through this many points, so two ranges of different
/// lengths glide into each other.
const MORPH_POINTS: usize = 60;

const FALLBACK_WIDTH: f64 = 360.0;

struct Range {
    id: &'static str,
    title: &'static str,
    labels: &'static [&'static str],
    values: &'static [f64],
    /// What one position is, for screen readers.
    noun: &'static str,
}

static DAY: Range = Range {
    id: "day",
    title: "Day",
    labels: &["6am", "9am", "12pm", "3pm", "6pm", "9pm"],
    values: &[4.0, 12.0, 22.0, 18.0, 26.0, 9.0],
    noun: "time",
};

static WEEK: Range = Range {
    id: "week",
    title: "Week",
    labels: &["Mon", "Tue", "Wed", "Thu", "Fri", "Sat", "Sun"],
    values: &[48.0, 52.0, 55.0, 49.0, 51.0, 38.0, 35.0],
    noun: "day",
};

static MONTH: Range = Range {
    id: "month",
    title: "Month",
    labels: &["Wk 1", "Wk 2", "Wk 3", "Wk 4", "Wk 5"],
    values: &[310.0, 342.0, 365.0, 331.0, 389.0],
    noun: "week",
};

static RANGES: [&Range; 3] = [&DAY, &WEEK, &MONTH];

impl Range {
    fn count(&self) -> usize {
        self.values.len()
    }

    fn label_at(&self, index: usize) -> &'static str {
        let label = self.labels.get(index);
        label.copied().unwrap_or_default()
    }

    fn value_at(&self, index: usize) -> f64 {
        let value = self.values.get(index);
        value.copied().unwrap_or(0.0)
    }

    fn summary(&self) -> String {
        let noun = self.noun;
        let last_index = self.count().saturating_sub(1);
        let first = self.label_at(0);
        let last = self.label_at(last_index);
        format!("{VALUE_NAME}: one value per {noun}, from {first} to {last}.")
    }

    fn rows(&self) -> Vec<DataRow> {
        let row_at = |index: usize| {
            let label = self.label_at(index);
            let value = self.value_at(index);
            DataRow {
                id: format!("{index}-{label}"),
                label: label.to_string(),
                cells: vec![format_count(value)],
            }
        };
        (0..self.count()).map(row_at).collect()
    }
}

fn range_segments() -> Vec<Segment> {
    let segment_of = |range: &Range| Segment::new(range.id, range.title);
    RANGES.into_iter().map(segment_of).collect()
}

fn range_of(id: &str) -> Option<&'static Range> {
    RANGES.into_iter().find(|range| range.id == id)
}

#[component]
pub fn PreviewChart() -> Element {
    let mut range = use_signal(|| &WEEK);
    let shown = range();
    let noun = shown.noun;
    let change_range = move |id: String| {
        let Some(next) = range_of(&id) else {
            return;
        };
        range.set(next);
    };
    let actions = rsx! {
        Segments {
            value: shown.id,
            segments: range_segments(),
            on_value_change: change_range,
            label: "Range",
        }
    };

    let plot_width = use_plot_width(FALLBACK_WIDTH);
    let count = shown.count();
    let last_index = count.saturating_sub(1);
    let extent = extent_of(shown.values);
    let domain = with_zero(extent);
    let scale = nice_scale_of(domain, MAX_LINES);
    let points = plot_points_of(shown.values, scale.domain(), PLOT_HEIGHT);
    let dense = densify_of(&points, MORPH_POINTS);
    let baseline = y_of(0.0, scale.domain(), PLOT_HEIGHT);
    let area_d = area_path_of(&dense, baseline);
    let line_d = line_path_of(&dense);
    let line_class = cn(&[LINE_STROKE, "stroke-primary"]);

    let reading = use_reading(count, last_index, None, None);
    let shown_index = reading.shown_index();
    let shown_label = shown.label_at(shown_index);
    let shown_number = shown.value_at(shown_index);
    let shown_value = format_count(shown_number);
    let shown_top = y_of(shown_number, scale.domain(), PLOT_HEIGHT);
    let spoken_reading = format!("{shown_label}: {shown_value}");
    let spoken = reading_aloud(reading.is_reading_by_keys(), spoken_reading);

    let labels: Vec<String> = shown.labels.iter().map(ToString::to_string).collect();
    let axis_labels = position_labels_of(&labels, plot_width.width(), None);
    let format_tick = use_callback(format_compact);
    let columns = vec![noun.to_string(), VALUE_NAME.to_string()];

    rsx! {
        ChartCard {
            title: VALUE_NAME,
            note: "Illustrative",
            summary: shown.summary(),
            actions,
            PlotFrame {
                label: "{VALUE_NAME}. Use the arrow keys to read each {noun}.",
                scale,
                height: PLOT_HEIGHT,
                format_tick,
                axis_labels,
                plot_width,
                reading,
                PathLayer { height: PLOT_HEIGHT,
                    MorphPath { d: area_d, class: "fill-primary/10" }
                    MorphPath { d: line_d, class: line_class }
                }
                Readout {
                    ratio: column_center_of(shown_index, count),
                    top: shown_top,
                    is_visible: reading.is_active(),
                    is_gliding: reading.is_gliding(),
                    marks: rsx! {
                        ReadoutDot { top: shown_top, color: "var(--primary)" }
                    },
                    ReadoutTitle { "{shown_label}" }
                    ReadoutRow {
                        value: shown_value,
                        name: VALUE_NAME,
                        color: "var(--primary)",
                    }
                }
            }
            LiveRegion { message: spoken }
            DataTable {
                caption: "{VALUE_NAME} per {noun}",
                columns,
                rows: shown.rows(),
            }
        }
    }
}
