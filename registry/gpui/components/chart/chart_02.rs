use gpui::{Empty, Role};
use ndekoui_gpui::drawing::Roots;
use ndekoui_gpui::html;
use ndekoui_gpui::prelude::*;

use crate::components::hooks::use_autoplay::{AutoplayOptions, AutoplayStep};
use crate::components::lib::agent_run::SeriesSlot;
use crate::components::lib::demonstration::hold;
use crate::components::ui::live_region::LiveRegion;
use crate::components::ui::segments::{Segment, Segments};

use super::parts::axis::{AxisLabel, CategoryAxis, LabelAlign, grid_tone_of};
use super::parts::chart_card::ChartCard;
use super::parts::corners::{
    Corners, ROUNDED_BOTTOM, ROUNDED_LEFT, ROUNDED_RIGHT, ROUNDED_TOP, SQUARE, corners_style_of,
};
use super::parts::data_table::{DataRow, DataTable};
use super::parts::demo::{WalkOptions, walk_steps, while_demonstrating};
use super::parts::format::{format_compact, format_count, format_signed, js_number};
use super::parts::legend::{Legend, LegendEntry};
use super::parts::plot::{PlotFrame, plot_surface_look};
use super::parts::readout::{Readout, ReadoutRow, ReadoutTitle};
use super::parts::scale::{
    Domain, Scale, clamp, column_center_of, extent_of, nice_scale_of, ratio_of, sum_of, with_zero,
};
use super::parts::series_color::mark_color_of;
use super::parts::use_chart_demo::use_chart_demo;
use super::parts::use_plot_width::use_plot_width;
use super::parts::use_reading::{Reading, active_index_of, reading_aloud, use_reading};

#[derive(Clone, Copy, Debug, PartialEq)]
struct BarSeries {
    id: &'static str,
    name: &'static str,
    series: SeriesSlot,
    values: &'static [f64],
}

#[derive(Clone, Copy, Debug, PartialEq)]
enum BarMode {
    Grouped,
    Stacked,
}

#[derive(Clone, Copy, Debug, PartialEq)]
enum Orientation {
    Vertical,
    Horizontal,
}

#[derive(Clone, Copy, Debug, PartialEq)]
struct Bar {
    category_index: usize,
    series_index: usize,
    value: f64,
    band_start: f64,
    band_size: f64,
    value_start: f64,
    value_size: f64,
    has_rounded_end: bool,
}

#[derive(Clone, Copy, Debug, PartialEq)]
struct Layout {
    band_length: f64,
    value_length: f64,
}

#[derive(Clone)]
struct StackSegment {
    low: f64,
    high: f64,
    touches_baseline: bool,
}

#[derive(Clone, Copy, Debug, PartialEq)]
struct Anchor {
    ratio: f64,
    top: f64,
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
struct PlanTotal {
    name: &'static str,
    total: f64,
}

#[derive(Clone)]
struct Loss {
    name: &'static str,
    quarter: &'static str,
    seats: f64,
}

const PLOT_HEIGHT: f64 = 176.0;

const ROW_HEIGHT: f64 = 48.0;

const MAX_THICKNESS: f64 = 24.0;

const MIN_THICKNESS: f64 = 3.0;

const GAP_PX: f64 = 2.0;

const GROUP_SHARE: f64 = 0.72;

const STACK_SHARE: f64 = 0.5;

const MAX_LINES: f64 = 4.0;

const AXIS_ROOM_PX: f64 = 44.0;

const HORIZONTAL_BELOW_PX: f64 = 352.0;

const FALLBACK_WIDTH: f64 = 480.0;

const NO_ANCHOR: Anchor = Anchor {
    ratio: 0.0,
    top: 0.0,
};

const TITLE: &str = "Net new seats by plan";

const NOTE: &str = "Illustrative";

const CATEGORY_NOUN: &str = "quarter";

const QUARTERS: [&str; 4] = ["Q1", "Q2", "Q3", "Q4"];

const CATEGORY_COUNT: usize = QUARTERS.len();

const PLANS: [BarSeries; 3] = [
    BarSeries {
        id: "starter",
        name: "Starter",
        series: SeriesSlot::One,
        values: &[34.0, 12.0, -9.0, 16.0],
    },
    BarSeries {
        id: "team",
        name: "Team",
        series: SeriesSlot::Two,
        values: &[22.0, 31.0, 27.0, 38.0],
    },
    BarSeries {
        id: "business",
        name: "Business",
        series: SeriesSlot::Three,
        values: &[9.0, 18.0, 26.0, 41.0],
    },
];

const WALK_GROUPED: [usize; 6] = [0, 1, 2, 6, 7, 8];

const WALK_STACKED: [usize; 6] = [6, 7, 8, 9, 10, 11];

fn bar_look() -> Look {
    Look::new()
        .absolute()
        .transition(Moves::OPACITY, 150, Curve::Default)
}

fn bar_target_look() -> Look {
    Look::new()
        .absolute()
        .top_1_2()
        .left_1_2()
        .size_full()
        .min_h_6()
        .min_w_6()
        .translate(relative(-0.5), relative(-0.5))
}

fn category_row_look() -> Look {
    Look::new()
        .text_color(theme().muted_foreground)
        .flex()
        .min_h_0()
        .flex_1()
        .items_center()
        .justify_end()
        .text_size(px(11.0))
}

fn orientation_of(width: f64) -> Orientation {
    if width < HORIZONTAL_BELOW_PX {
        return Orientation::Horizontal;
    }
    Orientation::Vertical
}

fn value_at(entry: &BarSeries, category_index: usize) -> f64 {
    let value = entry.values.get(category_index);
    value.copied().unwrap_or(0.0)
}

fn stacked_extent_of(category_count: usize, series: &[BarSeries]) -> Domain {
    let mut min: f64 = 0.0;
    let mut max: f64 = 0.0;
    for category in 0..category_count {
        let mut rise = 0.0;
        let mut fall = 0.0;
        for entry in series {
            let value = value_at(entry, category);
            rise += value.max(0.0);
            fall += value.min(0.0);
        }
        max = max.max(rise);
        min = min.min(fall);
    }
    Domain { min, max }
}

fn extent_for(mode: BarMode, category_count: usize, series: &[BarSeries]) -> Domain {
    if mode == BarMode::Stacked {
        return stacked_extent_of(category_count, series);
    }
    let values: Vec<f64> = series
        .iter()
        .flat_map(|entry| entry.values.iter().copied())
        .collect();
    extent_of(&values)
}

fn scale_of(mode: BarMode, category_count: usize, series: &[BarSeries]) -> Scale {
    let extent = extent_for(mode, category_count, series);
    let domain = with_zero(extent);
    nice_scale_of(domain, MAX_LINES)
}

fn layout_of(orientation: Orientation, category_count: usize, plot_width: f64) -> Layout {
    if orientation == Orientation::Horizontal {
        let row_count = category_count.max(1);
        let band_length = row_count as f64 * ROW_HEIGHT;
        return Layout {
            band_length,
            value_length: plot_width,
        };
    }
    Layout {
        band_length: plot_width,
        value_length: PLOT_HEIGHT,
    }
}

fn group_thickness_of(band_px: f64, series_count: usize) -> f64 {
    let room = band_px * GROUP_SHARE;
    let gap_count = series_count as f64 - 1.0;
    let gaps = gap_count * GAP_PX;
    let bars_room = room - gaps;
    let each = bars_room / series_count as f64;
    clamp(each, MIN_THICKNESS, MAX_THICKNESS)
}

fn stack_thickness_of(band_px: f64) -> f64 {
    let room = band_px * STACK_SHARE;
    clamp(room, MIN_THICKNESS, MAX_THICKNESS)
}

fn grouped_bars_of(
    category_count: usize,
    series: &[BarSeries],
    layout: Layout,
    scale: &Scale,
) -> Vec<Bar> {
    let band_px = layout.band_length / category_count as f64;
    let thickness = group_thickness_of(band_px, series.len());
    let pitch = thickness + GAP_PX;
    let pitches = series.len() as f64 * pitch;
    let group_px = pitches - GAP_PX;
    let half_group_px = group_px / 2.0;
    let band_size = thickness / layout.band_length;
    let domain = scale.domain();
    let mut bars = Vec::new();
    for category in 0..category_count {
        let center_share = column_center_of(category, category_count);
        let center_px = center_share * layout.band_length;
        let group_start_px = center_px - half_group_px;
        for (series_index, entry) in series.iter().enumerate() {
            let value = value_at(entry, category);
            let offset_px = series_index as f64 * pitch;
            let start_px = group_start_px + offset_px;
            let band_start = start_px / layout.band_length;
            let low = value.min(0.0);
            let high = value.max(0.0);
            let value_start = ratio_of(low, domain);
            let value_end = ratio_of(high, domain);
            let value_size = value_end - value_start;
            bars.push(Bar {
                category_index: category,
                series_index,
                value,
                band_start,
                band_size,
                value_start,
                value_size,
                has_rounded_end: true,
            });
        }
    }
    bars
}

fn segment_of(value: f64, rise: f64, fall: f64) -> StackSegment {
    if value >= 0.0 {
        let high = rise + value;
        let touches_baseline = rise == 0.0;
        return StackSegment {
            low: rise,
            high,
            touches_baseline,
        };
    }
    let low = fall + value;
    let touches_baseline = fall == 0.0;
    StackSegment {
        low,
        high: fall,
        touches_baseline,
    }
}

fn round_end_at(bars: &mut [Bar], index: Option<usize>) {
    let Some(index) = index else {
        return;
    };
    let Some(bar) = bars.get_mut(index) else {
        return;
    };
    bar.has_rounded_end = true;
}

fn stacked_bars_of(
    category_count: usize,
    series: &[BarSeries],
    layout: Layout,
    scale: &Scale,
) -> Vec<Bar> {
    let band_px = layout.band_length / category_count as f64;
    let thickness = stack_thickness_of(band_px);
    let half_thickness = thickness / 2.0;
    let band_size = thickness / layout.band_length;
    let gap_share = GAP_PX / layout.value_length;
    let domain = scale.domain();
    let mut bars: Vec<Bar> = Vec::new();
    for category in 0..category_count {
        let center_share = column_center_of(category, category_count);
        let center_px = center_share * layout.band_length;
        let start_px = center_px - half_thickness;
        let band_start = start_px / layout.band_length;
        let mut rise = 0.0;
        let mut fall = 0.0;
        let mut highest: Option<usize> = None;
        let mut lowest: Option<usize> = None;
        for (series_index, entry) in series.iter().enumerate() {
            let value = value_at(entry, category);
            let segment = segment_of(value, rise, fall);
            let mut value_start = ratio_of(segment.low, domain);
            let mut value_end = ratio_of(segment.high, domain);
            let is_rise = value >= 0.0;
            let leaves_gap = !segment.touches_baseline;
            let lifts_start = leaves_gap && is_rise;
            let lowers_end = leaves_gap && !is_rise;
            if lifts_start {
                value_start += gap_share;
            }
            if lowers_end {
                value_end -= gap_share;
            }
            let size = value_end - value_start;
            let value_size = size.max(0.0);
            let index = bars.len();
            bars.push(Bar {
                category_index: category,
                series_index,
                value,
                band_start,
                band_size,
                value_start,
                value_size,
                has_rounded_end: false,
            });
            if value > 0.0 {
                rise = segment.high;
                highest = Some(index);
            }
            if value < 0.0 {
                fall = segment.low;
                lowest = Some(index);
            }
        }
        round_end_at(&mut bars, highest);
        round_end_at(&mut bars, lowest);
    }
    bars
}

fn bars_of(
    mode: BarMode,
    category_count: usize,
    series: &[BarSeries],
    layout: Layout,
    scale: &Scale,
) -> Vec<Bar> {
    let has_no_category = category_count == 0;
    let has_no_series = series.is_empty();
    let is_empty = has_no_category || has_no_series;
    if is_empty {
        return Vec::new();
    }
    if mode == BarMode::Stacked {
        return stacked_bars_of(category_count, series, layout, scale);
    }
    grouped_bars_of(category_count, series, layout, scale)
}

fn from_top_of(bar: &Bar) -> f64 {
    let value_end = bar.value_start + bar.value_size;
    1.0 - value_end
}

fn box_style_of(bar: &Bar, orientation: Orientation) -> Look {
    let band_start = relative(bar.band_start as f32);
    let band_size = relative(bar.band_size as f32);
    let value_start = relative(bar.value_start as f32);
    let value_size = relative(bar.value_size as f32);
    if orientation == Orientation::Horizontal {
        return Look::new()
            .top(band_start)
            .h(band_size)
            .left(value_start)
            .w(value_size);
    }
    let from_top = from_top_of(bar);
    let top = relative(from_top as f32);
    Look::new()
        .left(band_start)
        .w(band_size)
        .top(top)
        .h(value_size)
}

fn rounded_end_of(bar: &Bar, orientation: Orientation) -> Corners {
    if !bar.has_rounded_end {
        return SQUARE;
    }
    let is_rise = bar.value >= 0.0;
    let is_horizontal = orientation == Orientation::Horizontal;
    let is_rise_lying_down = is_horizontal && is_rise;
    if is_rise_lying_down {
        return ROUNDED_RIGHT;
    }
    if is_horizontal {
        return ROUNDED_LEFT;
    }
    if is_rise {
        return ROUNDED_TOP;
    }
    ROUNDED_BOTTOM
}

fn anchor_of(bar: &Bar, orientation: Orientation, layout: Layout) -> Anchor {
    if orientation == Orientation::Horizontal {
        let ratio = bar.value_start + bar.value_size;
        let top = bar.band_start * layout.band_length;
        return Anchor { ratio, top };
    }
    let half_band = bar.band_size / 2.0;
    let ratio = bar.band_start + half_band;
    let from_top = from_top_of(bar);
    let top = from_top * layout.value_length;
    Anchor { ratio, top }
}

fn anchor_for(bar: Option<&Bar>, orientation: Orientation, layout: Layout) -> Anchor {
    let Some(bar) = bar else {
        return NO_ANCHOR;
    };
    anchor_of(bar, orientation, layout)
}

fn dimmed_of(is_dimmed: bool) -> Look {
    if is_dimmed {
        return Look::new().opacity(0.55);
    }
    Look::new()
}

fn is_dimmed_at(index: usize, active_index: Option<usize>) -> bool {
    let Some(active_index) = active_index else {
        return false;
    };
    index != active_index
}

fn color_at(series_index: usize) -> Option<Hsla> {
    let entry = PLANS.get(series_index)?;
    Some(mark_color_of(entry.series, PLANS.len()))
}

fn mode_words_of(mode: BarMode) -> &'static str {
    if mode == BarMode::Stacked {
        return "stacked on one another";
    }
    "side by side"
}

fn summary_of(categories: &[&str], series: &[BarSeries], mode: BarMode) -> String {
    let (Some(first), Some(last)) = (categories.first(), categories.last()) else {
        return String::from("Nothing to draw yet.");
    };
    if series.is_empty() {
        return String::from("Nothing to draw yet.");
    }
    let names: Vec<&str> = series.iter().map(|entry| entry.name).collect();
    let name_list = names.join(", ");
    let mode_words = mode_words_of(mode);
    format!("{name_list} from {first} to {last}, drawn {mode_words}.")
}

fn formatted_at(entry: &BarSeries, category_index: usize) -> String {
    let value = value_at(entry, category_index);
    format_signed(value)
}

fn axis_labels_of() -> Vec<AxisLabel> {
    QUARTERS
        .iter()
        .enumerate()
        .map(|(index, category)| AxisLabel {
            id: format!("{index}-{category}"),
            text: category.to_string(),
            ratio: column_center_of(index, CATEGORY_COUNT),
            is_strong: false,
        })
        .collect()
}

fn tick_labels_of(scale: &Scale) -> Vec<AxisLabel> {
    let domain = scale.domain();
    scale
        .ticks
        .iter()
        .map(|tick| AxisLabel {
            id: js_number(*tick),
            text: format_compact(*tick),
            ratio: ratio_of(*tick, domain),
            is_strong: false,
        })
        .collect()
}

fn legend_of() -> Vec<LegendEntry> {
    PLANS
        .iter()
        .map(|entry| LegendEntry {
            id: entry.id.to_string(),
            label: entry.name.to_string(),
            color: mark_color_of(entry.series, PLANS.len()),
            is_off: false,
        })
        .collect()
}

fn rows_of() -> Vec<DataRow> {
    QUARTERS
        .iter()
        .enumerate()
        .map(|(index, category)| DataRow {
            id: format!("{index}-{category}"),
            label: category.to_string(),
            cells: PLANS
                .iter()
                .map(|entry| formatted_at(entry, index))
                .collect(),
        })
        .collect()
}

fn columns_of() -> Vec<String> {
    let mut columns = vec![CATEGORY_NOUN.to_string()];
    let names = PLANS.iter().map(|entry| entry.name.to_string());
    columns.extend(names);
    columns
}

fn plan_totals_of(plans: &[BarSeries]) -> Vec<PlanTotal> {
    plans
        .iter()
        .map(|plan| PlanTotal {
            name: plan.name,
            total: sum_of(plan.values),
        })
        .collect()
}

fn leader_of(totals: &[PlanTotal]) -> Option<PlanTotal> {
    let mut leader = *totals.first()?;
    for candidate in totals {
        if candidate.total > leader.total {
            leader = *candidate;
        }
    }
    Some(leader)
}

fn is_deeper_than(value: f64, deepest: Option<&Loss>) -> bool {
    let Some(deepest) = deepest else {
        return true;
    };
    value < deepest.seats
}

fn deepest_loss_of(plans: &[BarSeries]) -> Option<Loss> {
    let mut deepest: Option<Loss> = None;
    for plan in plans {
        for (index, value) in plan.values.iter().enumerate() {
            let is_loss = *value < 0.0;
            let is_deeper = is_deeper_than(*value, deepest.as_ref());
            let is_new_deepest = is_loss && is_deeper;
            if !is_new_deepest {
                continue;
            }
            let quarter = QUARTERS.get(index).copied().unwrap_or_default();
            deepest = Some(Loss {
                name: plan.name,
                quarter,
                seats: *value,
            });
        }
    }
    deepest
}

fn loss_sentence_of(loss: Option<&Loss>) -> String {
    let Some(loss) = loss else {
        return String::from("No plan lost seats in any quarter.");
    };
    let seats = js_number(loss.seats.abs());
    format!("{} lost {seats} in {}.", loss.name, loss.quarter)
}

fn mode_id_of(mode: BarMode) -> &'static str {
    match mode {
        BarMode::Grouped => "grouped",
        BarMode::Stacked => "stacked",
    }
}

fn mode_of(id: &str) -> BarMode {
    if id == "stacked" {
        return BarMode::Stacked;
    }
    BarMode::Grouped
}

fn modes() -> Vec<Segment> {
    vec![
        Segment::new("grouped", "Grouped"),
        Segment::new("stacked", "Stacked"),
    ]
}

fn bar_style_of(bar: &Bar, orientation: Orientation) -> Look {
    let box_style = box_style_of(bar, orientation);
    let corners = rounded_end_of(bar, orientation);
    let corners_style = corners_style_of(corners);
    let color = color_at(bar.series_index).unwrap_or_default();
    cn([box_style, Look::new().bg(color), corners_style])
}

fn bar_looks_of(index: usize, active_index: Option<usize>) -> Look {
    let is_dimmed = is_dimmed_at(index, active_index);
    cn([bar_look(), dimmed_of(is_dimmed)])
}

fn gridline_style_of(tick: f64, domain: Domain) -> Look {
    let ratio = ratio_of(tick, domain);
    let left = relative(ratio as f32);
    Look::new().left(left)
}

struct BarMarks {
    key: Key,
    bars: Vec<Bar>,
    orientation: Orientation,
    reading: Reading,
}

component!(BarMarks);

impl BarMarks {
    #[track_caller]
    pub fn new(bars: Vec<Bar>, orientation: Orientation, reading: Reading) -> Self {
        Self {
            key: Key::here(),
            bars,
            orientation,
            reading,
        }
    }
}

impl RenderOnce for BarMarks {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self {
            bars,
            orientation,
            reading,
            ..
        } = self;

        let active_index = active_index_of(reading.is_active(), reading.shown_index());
        div()
            .look(Look::new().absolute().inset_0())
            .data("aria-hidden", true)
            .children(bars.iter().enumerate().map(|(index, bar)| {
                html::tag()
                    .key(format!("{}-{}", bar.category_index, bar.series_index))
                    .look(cn([
                        bar_looks_of(index, active_index),
                        bar_style_of(bar, orientation),
                    ]))
                    .on_pointer_enter({
                        let reading = reading.clone();
                        move |_| reading.point_to(Some(index))
                    })
                    .child(div().look(bar_target_look()))
            }))
    }
}

struct HorizontalFrame {
    key: Key,
    label: String,
    scale: Scale,
    height: f64,
    reading: Reading,
    children: Vec<AnyElement>,
}

component!(HorizontalFrame);

impl HorizontalFrame {
    #[track_caller]
    pub fn new(scale: Scale, reading: Reading) -> Self {
        Self {
            key: Key::here(),
            label: String::new(),
            scale,
            height: 0.0,
            reading,
            children: Vec::new(),
        }
    }

    pub fn label(mut self, label: impl Into<String>) -> Self {
        self.label = label.into();
        self
    }

    pub fn height(mut self, height: f64) -> Self {
        self.height = height;
        self
    }
}

impl ParentElement for HorizontalFrame {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

impl RenderOnce for HorizontalFrame {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self {
            label,
            scale,
            height,
            reading,
            children,
            ..
        } = self;

        let size = px(height as f32);
        let domain = scale.domain();
        let tick_labels = tick_labels_of(&scale);
        div()
            .look(
                Look::new()
                    .grid()
                    .grid_columns(&[Track::Auto, Track::Fr(1.0)])
                    .gap_x_2(),
            )
            .child(
                div()
                    .look(cn([Look::new().flex().flex_col(), Look::new().h(size)]))
                    .data("aria-hidden", true)
                    .children(QUARTERS.iter().enumerate().map(|(index, category)| {
                        div()
                            .id(format!("{index}-{category}"))
                            .look(category_row_look())
                            .child(*category)
                    })),
            )
            .child(
                html::tag()
                    .look(cn([plot_surface_look(), Look::new().h(size)]))
                    .role(Role::Group)
                    .tabindex(0)
                    .aria_label(label)
                    .on_pointer_leave({
                        let reading = reading.clone();
                        move |event| reading.leave(event)
                    })
                    .on_focus({
                        let reading = reading.clone();
                        move |_| reading.focus()
                    })
                    .on_blur({
                        let reading = reading.clone();
                        move |_| reading.blur()
                    })
                    .on_key_down(move |event| reading.press_key(event))
                    .child(
                        div()
                            .look(Look::new().pointer_events_none().absolute().inset_0())
                            .data("aria-hidden", true)
                            .children(scale.ticks.iter().copied().map(|tick| {
                                div().id(tick.to_string()).look(cn([
                                    cn([
                                        Look::new().hairline_l().absolute().top_0().bottom_0(),
                                        grid_tone_of(tick, &scale),
                                    ]),
                                    gridline_style_of(tick, domain),
                                ]))
                            })),
                    )
                    .children(children),
            )
            .child(div().look(Look::new()).data("aria-hidden", true))
            .child(CategoryAxis::new(tick_labels).look(Look::new().mt_2()))
    }
}

struct Headline {
    key: Key,
}

component!(Headline);

impl Headline {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Headline {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let all_seats: Vec<f64> = PLANS
            .iter()
            .flat_map(|plan| plan.values.iter().copied())
            .collect();
        let net_seats = sum_of(&all_seats);
        let net = format_signed(net_seats);
        let totals = plan_totals_of(&PLANS);
        let leader = leader_of(&totals).unwrap_or_default();
        let leader_name = leader.name;
        let leader_total = format_count(leader.total);
        let deepest_loss = deepest_loss_of(&PLANS);
        let loss_sentence = loss_sentence_of(deepest_loss.as_ref());
        div()
            .look(Look::new().flex().flex_col().gap_0p5())
            .child(
                div()
                    .look(Look::new().flex().items_baseline().gap_1p5())
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .text_2xl()
                                    .line_height(rems(2.0))
                                    .font_weight(FontWeight::SEMIBOLD)
                                    .tabular(),
                            )
                            .child(net),
                    )
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .text_color(theme().muted_foreground)
                                    .text_size(px(13.0)),
                            )
                            .child("net seats this year"),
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
                    .child(format!(
                        "{leader_name} added the most, {leader_total}. {loss_sentence}"
                    )),
            )
    }
}

struct BarChart {
    key: Key,
    mode: BarMode,
    guide_index: Option<usize>,
    actions: AnyElement,
}

component!(BarChart);

impl BarChart {
    #[track_caller]
    pub fn new(mode: BarMode) -> Self {
        Self {
            key: Key::here(),
            mode,
            guide_index: None,
            actions: Empty.into_any_element(),
        }
    }

    pub fn guide_index(mut self, guide_index: usize) -> Self {
        self.guide_index = Some(guide_index);
        self
    }

    pub fn actions(mut self, actions: impl IntoElement) -> Self {
        self.actions = actions.into_any_element();
        self
    }
}

impl RenderOnce for BarChart {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            mode,
            guide_index,
            actions,
            ..
        } = self;

        let frame_width = use_plot_width(window, cx, FALLBACK_WIDTH);
        let plot_box = use_plot_width(window, cx, FALLBACK_WIDTH);
        let tick_format = use_callback(window, cx, format_compact);
        let width = frame_width.width();
        let orientation = orientation_of(width);
        let scale = scale_of(mode, CATEGORY_COUNT, &PLANS);
        let room_for_plot = width - AXIS_ROOM_PX;
        let plot_width = room_for_plot.max(1.0);
        let layout = layout_of(orientation, CATEGORY_COUNT, plot_width);
        let bars = bars_of(mode, CATEGORY_COUNT, &PLANS, layout, &scale);
        let reading = use_reading(window, cx, bars.len(), 0, guide_index, None);
        let shown_bar = bars.get(reading.shown_index()).copied();
        let shown_series_index = shown_bar.map_or(0, |bar| bar.series_index);
        let shown_category_index = shown_bar.map_or(0, |bar| bar.category_index);
        let shown_category = QUARTERS
            .get(shown_category_index)
            .copied()
            .unwrap_or_default();
        let shown_entry = PLANS.get(shown_series_index);
        let shown_name = shown_entry.map_or("", |entry| entry.name);
        let shown_number = shown_bar.map_or(0.0, |bar| bar.value);
        let shown_value = format_signed(shown_number);
        let shown_color = color_at(shown_series_index);
        let anchor = anchor_for(shown_bar.as_ref(), orientation, layout);
        let has_shown_bar = shown_bar.is_some();
        let is_readout_shown = reading.is_active() && has_shown_bar;
        let summary = summary_of(&QUARTERS, &PLANS, mode);
        let spoken_reading = format!("{shown_category}, {shown_name}: {shown_value}");
        let spoken = reading_aloud(reading.is_reading_by_keys(), spoken_reading);
        let plot_label = format!("{TITLE}. Use the arrow keys to read each bar.");
        let is_horizontal = orientation == Orientation::Horizontal;
        let marks = Roots::new()
            .child(BarMarks::new(bars, orientation, reading.clone()))
            .child(
                Readout::new()
                    .ratio(anchor.ratio)
                    .top(anchor.top)
                    .is_visible(is_readout_shown)
                    .is_gliding(reading.is_gliding())
                    .has_crosshair(false)
                    .child(ReadoutTitle::new().child(shown_category))
                    .child(
                        ReadoutRow::new()
                            .value(shown_value)
                            .name(shown_name)
                            .when_some(shown_color, |parent, color| parent.color(color)),
                    ),
            );
        ChartCard::new()
            .look(Look::new().w_full())
            .title(TITLE)
            .note(NOTE)
            .summary(summary)
            .actions(actions)
            .child(Headline::new())
            .child(
                div()
                    .map(|parent| {
                        if is_horizontal {
                            return parent.child(
                                HorizontalFrame::new(scale, reading)
                                    .label(plot_label)
                                    .height(layout.band_length)
                                    .children(marks),
                            );
                        }
                        parent.child(
                            PlotFrame::new(
                                scale,
                                move |event| tick_format.call(event),
                                axis_labels_of(),
                                plot_box,
                                reading,
                            )
                            .label(plot_label)
                            .height(PLOT_HEIGHT)
                            .axis_align(LabelAlign::Center)
                            .by_marks(true)
                            .children(marks),
                        )
                    })
                    .child(frame_width.measured.probe()),
            )
            .child(Legend::new(legend_of()).label("Series"))
            .child(LiveRegion::new().message(spoken))
            .child(DataTable::new(columns_of(), rows_of()).caption(TITLE))
    }
}

pub struct Chart02 {
    key: Key,
}

component!(Chart02);
ndekoui_gpui::default_new!(Chart02);

#[allow(dead_code)]
impl Chart02 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Chart02 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let mode = use_signal(window, cx, || BarMode::Grouped);
        let guide = use_signal(window, cx, || None::<usize>);
        let change_mode = {
            let guide = guide.clone();
            let mode = mode.clone();
            move |next: BarMode| {
                guide.set(None);
                mode.set(next);
            }
        };
        let set_guide = {
            let guide = guide.clone();
            move |index: usize| guide.set(Some(index))
        };
        let grouped_walk = WalkOptions {
            start_after: 1100,
            step_ms: 380,
        };
        let stacked_walk = WalkOptions {
            start_after: 1300,
            step_ms: 380,
        };
        let mut steps = walk_steps(&WALK_GROUPED, set_guide, grouped_walk);
        steps.push(AutoplayStep::new(1000.0, {
            let change_mode = change_mode.clone();
            move || change_mode(BarMode::Stacked)
        }));
        steps.extend(walk_steps(&WALK_STACKED, set_guide, stacked_walk));
        steps.push(AutoplayStep::new(1000.0, {
            let change_mode = change_mode.clone();
            move || change_mode(BarMode::Grouped)
        }));
        steps.push(AutoplayStep::new(1400.0, hold));
        let options = AutoplayOptions::new().loop_after(1800.0).on_reset({
            let guide = guide.clone();
            let mode = mode.clone();
            move || {
                mode.set(BarMode::Grouped);
                guide.set(None);
            }
        });
        let (demo, kept) = use_chart_demo(window, cx, steps, options);
        let guide_index = while_demonstrating(demo.is_autoplaying(), guide());
        let mode_id = mode_id_of(mode());
        div()
            .look(cn([
                Look::new()
                    .flex()
                    .min_h(rems(24.5))
                    .w_full()
                    .max_w(rems(34.0)),
                Look::new().min_h(kept.min_height()),
            ]))
            .child(
                BarChart::new(mode())
                    .when_some(guide_index, |parent, guide_index| {
                        parent.guide_index(guide_index)
                    })
                    .actions(
                        Segments::new()
                            .value(mode_id)
                            .segments(modes())
                            .on_value_change(move |id: String| change_mode(mode_of(&id)))
                            .label("Arrangement of the bars")
                            .into_any_element(),
                    ),
            )
            .child(demo.probe())
            .child(kept.probe())
    }
}
