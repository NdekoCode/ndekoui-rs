//! The preview's chart, as `PreviewChart` in `preview-parts.tsx` draws it
//! with the `AreaChart` of chart-03. The registry's chart-03 keeps its
//! `AreaChart` to itself, bound to its own figures, so this one is put
//! together from the same chart parts.

use leptos::prelude::*;
use ndekoui_leptos::cn;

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
pub fn PreviewChart() -> impl IntoView {
    let range = RwSignal::new(&WEEK);
    let range_id = Signal::derive(move || range.get().id.to_string());
    let change_range = move |id: String| {
        let Some(next) = range_of(&id) else {
            return;
        };
        range.set(next);
    };
    let actions = move || {
        view! {
            <Segments
                value=range_id
                segments=range_segments()
                on_value_change=change_range
                label="Range"
            />
        }
    };

    let plot_width = use_plot_width(FALLBACK_WIDTH);
    let count = Signal::derive(move || range.get().count());
    let last_index = count.get_untracked().saturating_sub(1);
    let scale = Memo::new(move |_| {
        let extent = extent_of(range.get().values);
        let domain = with_zero(extent);
        nice_scale_of(domain, MAX_LINES)
    });
    let dense = Memo::new(move |_| {
        let domain = scale.get().domain();
        let points = plot_points_of(range.get().values, domain, PLOT_HEIGHT);
        densify_of(&points, MORPH_POINTS)
    });
    let area_d = Signal::derive(move || {
        let domain = scale.get().domain();
        let baseline = y_of(0.0, domain, PLOT_HEIGHT);
        dense.with(|dense| area_path_of(dense, baseline))
    });
    let line_d = Signal::derive(move || dense.with(|dense| line_path_of(dense)));

    let no_guide = Signal::stored(None);
    let reading = use_reading(count, last_index, no_guide, None);
    let shown_label = Signal::derive(move || {
        let index = reading.shown_index();
        range.get().label_at(index)
    });
    let shown_number = move || {
        let index = reading.shown_index();
        range.get().value_at(index)
    };
    let shown_value = Signal::derive(move || format_count(shown_number()));
    let shown_top = Signal::derive(move || {
        let domain = scale.get().domain();
        y_of(shown_number(), domain, PLOT_HEIGHT)
    });
    let is_readout_shown = Signal::derive(move || reading.is_active());
    let is_gliding = Signal::derive(move || reading.is_gliding());
    let ratio = Signal::derive(move || column_center_of(reading.shown_index(), count.get()));

    let summary = Signal::derive(move || range.get().summary());
    let plot_label = Signal::derive(move || {
        let noun = range.get().noun;
        format!("{VALUE_NAME}. Use the arrow keys to read each {noun}.")
    });
    let axis_labels = Signal::derive(move || {
        let labels = range.get().labels.iter();
        let labels: Vec<String> = labels.map(ToString::to_string).collect();
        position_labels_of(&labels, plot_width.width(), None)
    });
    let format_tick = Signal::derive(move || format_compact as fn(f64) -> String);
    let spoken = Signal::derive(move || {
        let label = shown_label.get();
        let value = shown_value.get();
        let reading_text = format!("{label}: {value}");
        reading_aloud(reading.is_reading_by_keys(), reading_text)
    });
    let caption = Signal::derive(move || {
        let noun = range.get().noun;
        format!("{VALUE_NAME} per {noun}")
    });
    let columns = Signal::derive(move || {
        let noun = range.get().noun;
        vec![noun.to_string(), VALUE_NAME.to_string()]
    });
    let rows = Signal::derive(move || range.get().rows());
    let line_class = cn(&[LINE_STROKE, "stroke-primary"]);

    view! {
        <ChartCard title=VALUE_NAME note="Illustrative" summary actions>
            <PlotFrame
                label=plot_label
                scale
                height=PLOT_HEIGHT
                format_tick
                axis_labels
                plot_width
                reading
            >
                <PathLayer height=PLOT_HEIGHT>
                    <MorphPath d=area_d class="fill-primary/10" />
                    <MorphPath d=line_d class=line_class />
                </PathLayer>
                <Readout
                    ratio
                    top=shown_top
                    is_visible=is_readout_shown
                    is_gliding
                    marks=move || view! { <ReadoutDot top=shown_top color="var(--primary)" /> }
                >
                    <ReadoutTitle>{shown_label}</ReadoutTitle>
                    <ReadoutRow value=shown_value name=VALUE_NAME color="var(--primary)" />
                </Readout>
            </PlotFrame>
            <LiveRegion message=spoken />
            <DataTable caption columns rows />
        </ChartCard>
    }
}
