use std::cmp::Ordering;
use std::collections::{HashMap, HashSet};
use std::f64::consts::PI;
use std::sync::LazyLock;

use leptos::ev::{KeyboardEvent, PointerEvent};
use leptos::prelude::*;
use leptos::wasm_bindgen::JsCast;
use leptos::web_sys::Element;
use ndekoui_leptos::number_format::NumberFormatOptions;
use ndekoui_leptos::time::now_ms;
use ndekoui_leptos::{cn, js_cos, js_sin};

use super::parts::axis::{
    AxisLabel, CategoryAxis, GridLines, TickFormat, ValueAxis, label_step_of, spaced_labels_of,
};
use super::parts::chart_card::ChartCard;
use super::parts::data_table::{DataRow, DataTable};
use super::parts::format::{
    COUNT_FORMAT, format_compact, format_count, formatted, js_number, px_of, to_fixed,
};
use super::parts::plot::PLOT_SURFACE;
use super::parts::random::{SeededRandom, seeded_random, spread_of};
use super::parts::readout::{Readout, ReadoutRow, ReadoutTitle};
use super::parts::scale::{
    Domain, Scale, clamp, extent_of, nice_scale_of, percent_of, ratio_of, sum_of, with_zero,
};
use super::parts::use_chart_demo::use_chart_demo;
use super::parts::use_plot_width::use_plot_width;
use super::parts::use_reading::{reading_aloud, use_reading};
use crate::components::core::motion_number::MotionNumber;
use crate::components::core::word_roll::WordRoll;
use crate::components::hooks::use_autoplay::{AutoplayOptions, AutoplayStep};
use crate::components::lib::agent_run::{SeriesSlot, series_color_of};
use crate::components::lib::demonstration::{hold, spoken_unless};
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::live_region::LiveRegion;

/// One model and how its sample requests are drawn: where they gather in tokens and in seconds,
/// and how far they stray from there.
struct Model {
    id: &'static str,
    name: &'static str,
    /// Fixed per group, so a colour always names the same thing.
    series: SeriesSlot,
    seed: u32,
    request_count: usize,
    tokens: f64,
    token_spread: f64,
    seconds: f64,
    second_spread: f64,
}

#[derive(Clone, Debug, PartialEq)]
struct ScatterPoint {
    id: String,
    group_id: &'static str,
    x: f64,
    y: f64,
}

/// A place in the plot as shares of its width and height, from its top left corner.
#[derive(Clone, Copy, Debug, PartialEq)]
struct PlotPoint {
    x: f64,
    y: f64,
}

#[derive(Clone, Debug, PartialEq)]
struct Placed {
    point: ScatterPoint,
    place: PlotPoint,
    color: &'static str,
    group_name: &'static str,
}

#[derive(Clone, Debug, PartialEq)]
struct Selection {
    ids: HashSet<String>,
    /// The outline that was drawn, or `None` when a whole group was picked.
    lasso: Option<Vec<PlotPoint>>,
    group_id: Option<&'static str>,
}

struct Layout {
    x_scale: Scale,
    y_scale: Scale,
    /// The points from left to right: the order the arrow keys read them in.
    placed: Vec<Placed>,
}

#[derive(Clone, Debug, PartialEq)]
struct Figures {
    count: usize,
    /// The average of the vertical measure, and the group most points belong to.
    average_y: f64,
    leader: &'static str,
}

struct Oval {
    center: PlotPoint,
    radius_x: f64,
    radius_y: f64,
}

const PLOT_HEIGHT: f64 = 220.0;

const MAX_LINES: f64 = 4.0;

const FALLBACK_WIDTH: f64 = 460.0;

/// The lasso is drawn in a box of this many units a side, stretched to the plot.
const LASSO_UNITS: f64 = 1000.0;

const LASSO_VIEW_BOX: &str = "0 0 1000 1000";

/// A lasso of fewer places than this is a click, which clears the selection.
const MIN_LASSO_PLACES: usize = 6;

/// A new place is kept once the pointer has moved this share of the plot away from the last one.
const MIN_STEP: f64 = 0.012;

/// How close the pointer has to be to a point to read it, in pixels.
const HOVER_REACH_PX: f64 = 28.0;

const FALLBACK_COLOR: &str = "var(--muted-foreground)";

const ORIGIN: PlotPoint = PlotPoint { x: 0.0, y: 0.0 };

const AVERAGE_FORMAT: NumberFormatOptions = NumberFormatOptions {
    minimum_fraction_digits: Some(1),
    maximum_fraction_digits: Some(1),
    ..NumberFormatOptions::new()
};

const TITLE: &str = "Latency against tokens";

const NOTE: &str = "Illustrative";

const CAPTION: &str = "Latency against tokens, by group";

const PLOT_LABEL: &str = "Latency against tokens. Use the arrow keys to read each point from left to right, or pick a group below.";

/// What one point is, in the plural, and what a group is.
const NOUN: &str = "requests";

const GROUP_NOUN: &str = "models";

/// What each axis measures, as the readout says it.
const X_NAME: &str = "tokens";

const Y_NAME: &str = "latency";

/// Written after the average of the vertical measure.
const Y_UNIT: &str = "s";

const GROUP_PICKER_LABEL: &str = "Select the requests of one group";

const HEADLINE: &str = "text-muted-foreground flex flex-wrap items-baseline gap-x-1.5 text-[13px]";

const COUNT_FIGURE: &str = "text-foreground text-2xl leading-8 font-semibold";

const STRONG_WORDS: &str = "text-foreground font-medium";

const LAYER: &str = "pointer-events-none absolute inset-0 size-full overflow-visible";

const DOT: &str = "stroke-card [stroke-width:1.5] transition-opacity duration-200";

const SETTLED_LASSO: &str = "fill-foreground/[0.04] stroke-foreground/50 [stroke-width:1.5] [stroke-dasharray:4_3] [stroke-linejoin:round]";

const DRAWN_LASSO: &str = "stroke-foreground/60 fill-none [stroke-width:1.5] [stroke-linecap:round] [stroke-linejoin:round]";

const RING: &str =
    "ring-foreground/50 pointer-events-none absolute size-3.5 -translate-1/2 rounded-full ring-2";

const GROUP_BUTTON: &str = "hover:bg-foreground/5 focus-visible:ring-ring/25 flex h-7 cursor-pointer items-center gap-2 rounded-md px-1.5 text-xs outline-none";

const GROUP_BUTTON_MOTION: &str = "transition-[background-color,scale] duration-150 ease-(--ease-out-strong) focus-visible:ring-[3px] active:scale-[0.97]";

const HINT: &str =
    "Draw around a cluster, or pick a group, to read it. Escape clears the selection";

static MODELS: [Model; 3] = [
    Model {
        id: "swift",
        name: "Lumen Swift",
        series: SeriesSlot::One,
        seed: 7,
        request_count: 130,
        tokens: 1400.0,
        token_spread: 900.0,
        seconds: 0.7,
        second_spread: 0.35,
    },
    Model {
        id: "standard",
        name: "Lumen",
        series: SeriesSlot::Two,
        seed: 19,
        request_count: 100,
        tokens: 3500.0,
        token_spread: 1100.0,
        seconds: 1.5,
        second_spread: 0.45,
    },
    Model {
        id: "max",
        name: "Lumen Max",
        series: SeriesSlot::Three,
        seed: 43,
        request_count: 82,
        tokens: 5900.0,
        token_spread: 1300.0,
        seconds: 2.8,
        second_spread: 0.6,
    },
];

const TOKEN_MIN: f64 = 80.0;

const TOKEN_MAX: f64 = 8000.0;

const SECOND_MIN: f64 = 0.1;

const SECOND_MAX: f64 = 4.0;

/// Longer requests take longer: a share of how far a request strays in tokens is added to its time.
const TOKEN_PULL: f64 = 0.5;

const LOOP_CORNERS: usize = 40;

const FULL_TURN: f64 = PI * 2.0;

/// How uneven a loop is: a hand does not draw a perfect oval.
const WOBBLE: f64 = 0.07;

const MAX_OVAL: Oval = Oval {
    center: PlotPoint { x: 0.74, y: 0.3 },
    radius_x: 0.21,
    radius_y: 0.24,
};

const SWIFT_OVAL: Oval = Oval {
    center: PlotPoint { x: 0.18, y: 0.82 },
    radius_x: 0.16,
    radius_y: 0.14,
};

const TRACE_MS: f64 = 1100.0;

/// A selection stays long enough to be read once its lasso is closed.
const READ_SWIFT_MS: f64 = TRACE_MS + 2600.0;

const READ_MAX_MS: f64 = TRACE_MS + 1800.0;

/// The sample requests placed on their scales, worked out once.
static LAYOUT: LazyLock<Layout> = LazyLock::new(sample_layout);

static MAX_LOOP: LazyLock<Vec<PlotPoint>> = LazyLock::new(|| loop_of(&MAX_OVAL, 5));

static SWIFT_LOOP: LazyLock<Vec<PlotPoint>> = LazyLock::new(|| loop_of(&SWIFT_OVAL, 9));

fn scale_of(values: &[f64]) -> Scale {
    let extent = extent_of(values);
    let domain = with_zero(extent);
    nice_scale_of(domain, MAX_LINES)
}

fn color_of(group: Option<&Model>) -> &'static str {
    let Some(group) = group else {
        return FALLBACK_COLOR;
    };
    series_color_of(group.series)
}

fn place_of(point: &ScatterPoint, x_scale: &Scale, y_scale: &Scale) -> PlotPoint {
    let x = ratio_of(point.x, x_scale.domain());
    let from_bottom = ratio_of(point.y, y_scale.domain());
    let y = 1.0 - from_bottom;
    PlotPoint { x, y }
}

fn placed_of(point: ScatterPoint, x_scale: &Scale, y_scale: &Scale) -> Placed {
    let group = MODELS
        .iter()
        .find(|candidate| candidate.id == point.group_id);
    let place = place_of(&point, x_scale, y_scale);
    let color = color_of(group);
    let group_name = group.map_or("", |group| group.name);
    Placed {
        point,
        place,
        color,
        group_name,
    }
}

/// Left to right, as JavaScript's sort orders them: equal places keep their order.
fn by_place_x(first: &Placed, second: &Placed) -> Ordering {
    let order = first.place.x.partial_cmp(&second.place.x);
    order.unwrap_or(Ordering::Equal)
}

fn layout_of(points: Vec<ScatterPoint>) -> Layout {
    let x_values: Vec<f64> = points.iter().map(|point| point.x).collect();
    let y_values: Vec<f64> = points.iter().map(|point| point.y).collect();
    let x_scale = scale_of(&x_values);
    let y_scale = scale_of(&y_values);
    let mut placed: Vec<Placed> = points
        .into_iter()
        .map(|point| placed_of(point, &x_scale, &y_scale))
        .collect();
    placed.sort_by(by_place_x);
    Layout {
        x_scale,
        y_scale,
        placed,
    }
}

/// Whether a horizontal ray from a place crosses the edge between two corners of an outline.
fn ray_crosses(place: PlotPoint, from: PlotPoint, to: PlotPoint) -> bool {
    let is_from_below = from.y > place.y;
    let is_to_below = to.y > place.y;
    if is_from_below == is_to_below {
        return false;
    }
    let run = to.x - from.x;
    let rise = to.y - from.y;
    let climbed = place.y - from.y;
    let along = climbed / rise;
    let travelled = along * run;
    let crossing_x = from.x + travelled;
    place.x < crossing_x
}

/// A place is inside an outline when a ray from it crosses the outline an odd number of times.
fn is_inside(place: PlotPoint, outline: &[PlotPoint]) -> bool {
    let Some(mut previous) = outline.last().copied() else {
        return false;
    };
    let mut crossings = 0;
    for corner in outline {
        if ray_crosses(place, previous, *corner) {
            crossings += 1;
        }
        previous = *corner;
    }
    crossings % 2 == 1
}

fn ids_of(entries: &[&Placed]) -> HashSet<String> {
    entries.iter().map(|entry| entry.point.id.clone()).collect()
}

fn lasso_selection_of(placed: &[Placed], lasso: &[PlotPoint]) -> Selection {
    let held: Vec<&Placed> = placed
        .iter()
        .filter(|entry| is_inside(entry.place, lasso))
        .collect();
    Selection {
        ids: ids_of(&held),
        lasso: Some(lasso.to_vec()),
        group_id: None,
    }
}

fn members_of<'a>(placed: &'a [Placed], group_id: &str) -> Vec<&'a Placed> {
    placed
        .iter()
        .filter(|entry| entry.point.group_id == group_id)
        .collect()
}

fn group_selection_of(placed: &[Placed], group_id: &'static str) -> Selection {
    let members = members_of(placed, group_id);
    Selection {
        ids: ids_of(&members),
        lasso: None,
        group_id: Some(group_id),
    }
}

fn selected_of<'a>(placed: &'a [Placed], selection: Option<&Selection>) -> Vec<&'a Placed> {
    let Some(selection) = selection else {
        return placed.iter().collect();
    };
    placed
        .iter()
        .filter(|entry| selection.ids.contains(&entry.point.id))
        .collect()
}

fn group_id_of(selection: Option<&Selection>) -> Option<&'static str> {
    selection?.group_id
}

/// A dot outside the selection fades; with nothing selected every dot is drawn in full.
fn is_outside_of(selection: Option<&Selection>, id: &str) -> bool {
    let Some(selection) = selection else {
        return false;
    };
    !selection.ids.contains(id)
}

fn corner_of(place: PlotPoint) -> String {
    let x = place.x * LASSO_UNITS;
    let y = place.y * LASSO_UNITS;
    let left = to_fixed(x, 1);
    let top = to_fixed(y, 1);
    format!("{left},{top}")
}

fn lasso_points_of(path: &[PlotPoint]) -> String {
    let corners: Vec<String> = path.iter().map(|place| corner_of(*place)).collect();
    corners.join(" ")
}

/// The outline of the selection, once the lasso that drew it is closed.
fn settled_points_of(selection: Option<&Selection>, is_drawing: bool) -> String {
    if is_drawing {
        return String::new();
    }
    let lasso = selection.and_then(|selection| selection.lasso.as_deref());
    let path = lasso.unwrap_or_default();
    lasso_points_of(path)
}

fn is_far_enough(from: PlotPoint, to: PlotPoint) -> bool {
    let dx = (to.x - from.x).abs();
    let dy = (to.y - from.y).abs();
    dx + dy >= MIN_STEP
}

/// Keeps a new place of a lasso once the pointer has moved far enough from the last one.
fn add_place(path: &mut Vec<PlotPoint>, place: PlotPoint) -> bool {
    let Some(last) = path.last().copied() else {
        return false;
    };
    if !is_far_enough(last, place) {
        return false;
    }
    path.push(place);
    true
}

fn pixels_between(first: PlotPoint, second: PlotPoint, width: f64, height: f64) -> f64 {
    let dx = first.x - second.x;
    let dy = first.y - second.y;
    let across = dx * width;
    let down = dy * height;
    across.hypot(down)
}

/// The point nearest to the pointer, when one is within reach.
fn nearest_to(placed: &[Placed], pointer: PlotPoint, width: f64, height: f64) -> Option<usize> {
    let mut nearest = None;
    let mut nearest_distance = HOVER_REACH_PX;
    for (index, entry) in placed.iter().enumerate() {
        let distance = pixels_between(entry.place, pointer, width, height);
        if distance < nearest_distance {
            nearest = Some(index);
            nearest_distance = distance;
        }
    }
    nearest
}

fn leader_of(entries: &[&Placed]) -> &'static str {
    let mut counts: HashMap<&str, usize> = HashMap::new();
    let mut leader = "";
    let mut leader_count = 0;
    for entry in entries {
        let count = counts.entry(entry.group_name).or_insert(0);
        *count += 1;
        if *count > leader_count {
            leader = entry.group_name;
            leader_count = *count;
        }
    }
    leader
}

fn figures_of(entries: &[&Placed]) -> Figures {
    let values: Vec<f64> = entries.iter().map(|entry| entry.point.y).collect();
    let count = entries.len();
    let total = sum_of(&values);
    let divisor = count.max(1) as f64;
    let average_y = total / divisor;
    let leader = leader_of(entries);
    Figures {
        count,
        average_y,
        leader,
    }
}

fn selected_figures_of(placed: &[Placed], selection: Option<&Selection>) -> Figures {
    let selected = selected_of(placed, selection);
    figures_of(&selected)
}

fn dimmed_of(is_dimmed: bool) -> &'static str {
    if is_dimmed {
        return "opacity-[0.16]";
    }
    ""
}

fn pressed_of(is_pressed: bool) -> &'static str {
    if is_pressed {
        return "bg-foreground/[0.06]";
    }
    ""
}

fn hidden_unless(is_shown: bool) -> &'static str {
    if is_shown {
        return "";
    }
    "hidden"
}

/// The last label of the horizontal axis names what it measures.
fn last_label_of(text: String, is_last: bool) -> String {
    if is_last {
        return format!("{text} {X_NAME}");
    }
    text
}

fn tick_label_of(tick: f64, last_tick: Option<f64>, domain: Domain) -> AxisLabel {
    let text = format_compact(tick);
    let is_last = last_tick == Some(tick);
    AxisLabel {
        id: js_number(tick),
        text: last_label_of(text, is_last),
        ratio: ratio_of(tick, domain),
        is_strong: false,
    }
}

/// The ticks that fit the width of the plot, counted back from the last, which names the measure.
fn tick_labels_of(scale: &Scale, plot_width: f64) -> Vec<AxisLabel> {
    let last_tick = scale.ticks.last().copied();
    let domain = scale.domain();
    let all: Vec<AxisLabel> = scale
        .ticks
        .iter()
        .map(|tick| tick_label_of(*tick, last_tick, domain))
        .collect();
    let step = label_step_of(all.len(), plot_width);
    spaced_labels_of(all, step)
}

/// Without a selection the headline says how wide it reads; with one, which group leads in it.
fn leader_words_of(has_selection: bool, leader: &str) -> String {
    if !has_selection {
        let group_count = MODELS.len();
        return format!("across {group_count} {GROUP_NOUN}");
    }
    format!("mostly {leader}")
}

fn headline_of(figures: &Figures, leader_words: &str) -> String {
    let count = figures.count;
    let average_text = formatted(figures.average_y, &AVERAGE_FORMAT);
    format!("{count} {NOUN}, {average_text}{Y_UNIT} average {Y_NAME}, {leader_words}")
}

/// A selection is said once a person has made one: what a demonstration draws stays silent.
fn spoken_selection_of(has_selection: bool, headline: &str, has_selected_by_hand: bool) -> String {
    if !has_selection {
        return String::new();
    }
    let is_demonstrating = !has_selected_by_hand;
    let spoken = spoken_unless(is_demonstrating, headline);
    spoken.to_string()
}

fn format_seconds(seconds: f64) -> String {
    let figure = formatted(seconds, &AVERAGE_FORMAT);
    format!("{figure}s")
}

fn row_of(placed: &[Placed], model: &Model) -> DataRow {
    let members = members_of(placed, model.id);
    let figures = figures_of(&members);
    let average = formatted(figures.average_y, &AVERAGE_FORMAT);
    let count = format_count(figures.count as f64);
    DataRow {
        id: model.id.to_string(),
        label: model.name.to_string(),
        cells: vec![count, format!("{average}{Y_UNIT}")],
    }
}

fn rows_of(placed: &[Placed]) -> Vec<DataRow> {
    MODELS.iter().map(|model| row_of(placed, model)).collect()
}

fn columns_of() -> Vec<String> {
    let average = format!("Average {Y_NAME}");
    vec![String::from("Group"), NOUN.to_string(), average]
}

fn request_of(model: &Model, index: usize, random: &mut SeededRandom) -> ScatterPoint {
    let token_drift = spread_of(random);
    let pull = token_drift * TOKEN_PULL;
    let time_drift = spread_of(random) + pull;
    let token_offset = token_drift * model.token_spread;
    let time_offset = time_drift * model.second_spread;
    let tokens = model.tokens + token_offset;
    let seconds = model.seconds + time_offset;
    ScatterPoint {
        id: format!("{}-{index}", model.id),
        group_id: model.id,
        x: clamp(tokens, TOKEN_MIN, TOKEN_MAX),
        y: clamp(seconds, SECOND_MIN, SECOND_MAX),
    }
}

fn requests_of(model: &Model) -> Vec<ScatterPoint> {
    let mut random = seeded_random(model.seed);
    (0..model.request_count)
        .map(|index| request_of(model, index, &mut random))
        .collect()
}

fn sample_layout() -> Layout {
    let requests: Vec<ScatterPoint> = MODELS.iter().flat_map(requests_of).collect();
    layout_of(requests)
}

fn corner_at(oval: &Oval, corner: usize, random: &mut SeededRandom) -> PlotPoint {
    let progress = corner as f64 / LOOP_CORNERS as f64;
    let turn = progress * FULL_TURN;
    let stray = spread_of(random) * WOBBLE;
    let stretch = 1.0 + stray;
    let offset_x = js_cos(turn) * oval.radius_x;
    let offset_y = js_sin(turn) * oval.radius_y;
    let x = oval.center.x + offset_x * stretch;
    let y = oval.center.y + offset_y * stretch;
    PlotPoint { x, y }
}

/// A loop round a cluster, the way a hand draws it.
fn loop_of(oval: &Oval, seed: u32) -> Vec<PlotPoint> {
    let mut random = seeded_random(seed);
    (0..LOOP_CORNERS)
        .map(|corner| corner_at(oval, corner, &mut random))
        .collect()
}

/// How many corners of a traced lasso are drawn at this point of its trace.
fn drawn_corners_of(progress: f64, corner_count: usize) -> usize {
    let drawn = progress * corner_count as f64;
    let whole = drawn.ceil() as usize;
    whole.min(corner_count)
}

fn plot_of(event: &PointerEvent) -> Option<Element> {
    let target = event.current_target()?;
    target.dyn_into::<Element>().ok()
}

fn place_from(event: &PointerEvent) -> PlotPoint {
    let Some(plot) = plot_of(event) else {
        return ORIGIN;
    };
    let rect = plot.get_bounding_client_rect();
    let left = event.client_x() as f64 - rect.left();
    let top = event.client_y() as f64 - rect.top();
    let x = left / rect.width();
    let y = top / rect.height();
    PlotPoint { x, y }
}

fn nearest_index_of(placed: &[Placed], event: &PointerEvent) -> Option<usize> {
    let plot = plot_of(event)?;
    let rect = plot.get_bounding_client_rect();
    let pointer = place_from(event);
    nearest_to(placed, pointer, rect.width(), rect.height())
}

/// Keeps the pointer on the plot while a lasso is drawn, even past its edges.
fn capture_pointer(event: &PointerEvent) {
    let Some(plot) = plot_of(event) else {
        return;
    };
    let _ = plot.set_pointer_capture(event.pointer_id());
}

/// The selection of the scatter and the lasso being drawn, shared with the demonstration, which
/// traces, selects and clears from outside as React's handle does.
#[derive(Clone, Copy)]
struct Lasso {
    selection: RwSignal<Option<Selection>>,
    is_drawing: RwSignal<bool>,
    /// The `points` of the outline being drawn: none until something is drawn.
    drawn: RwSignal<Option<String>>,
    /// Counts the traces, so a stopped one leaves its frames alone.
    tracing: StoredValue<u64>,
}

impl Lasso {
    fn write(&self, path: &[PlotPoint]) {
        let points = lasso_points_of(path);
        self.drawn.set(Some(points));
    }

    fn stop_tracing(&self) {
        self.tracing.update_value(|run| *run += 1);
    }

    /// Selects what a lasso holds at once, with nothing drawn on the way.
    fn select_lasso(&self, path: &[PlotPoint]) {
        let layout: &'static Layout = &LAYOUT;
        let selection = lasso_selection_of(&layout.placed, path);
        self.is_drawing.set(false);
        self.selection.set(Some(selection));
    }

    fn clear(&self) {
        self.stop_tracing();
        self.is_drawing.set(false);
        self.selection.set(None);
    }

    /// Draws a lasso through these places over a duration, then selects what it holds.
    fn trace(&self, path: &'static [PlotPoint], duration_ms: f64) {
        self.stop_tracing();
        self.is_drawing.set(true);
        let run = self.tracing.get_value();
        let started_at = now_ms();
        play_trace(*self, run, started_at, path, duration_ms);
    }
}

/// One frame of a traced lasso, then the next, until it closes or a newer trace takes over.
fn play_trace(
    lasso: Lasso,
    run: u64,
    started_at: f64,
    path: &'static [PlotPoint],
    duration_ms: f64,
) {
    request_animation_frame(move || {
        let current = lasso.tracing.try_get_value();
        let is_current = current == Some(run);
        if !is_current {
            return;
        }
        let elapsed = now_ms() - started_at;
        let progress = elapsed / duration_ms;
        let bounded = progress.clamp(0.0, 1.0);
        let corner_count = drawn_corners_of(bounded, path.len());
        lasso.write(&path[..corner_count]);
        if bounded >= 1.0 {
            lasso.select_lasso(path);
            return;
        }
        play_trace(lasso, run, started_at, path, duration_ms);
    });
}

/// The lasso the piece opens with already holds a cluster.
fn use_lasso() -> Lasso {
    let layout: &'static Layout = &LAYOUT;
    let opening = lasso_selection_of(&layout.placed, &MAX_LOOP);
    Lasso {
        selection: RwSignal::new(Some(opening)),
        is_drawing: RwSignal::new(false),
        drawn: RwSignal::new(None),
        tracing: StoredValue::new(0),
    }
}

/// Three hundred dots, each fading when the selection leaves it out.
#[component]
fn Dots(selection: RwSignal<Option<Selection>>) -> impl IntoView {
    let layout: &'static Layout = &LAYOUT;
    let dots = move || {
        layout
            .placed
            .iter()
            .map(|entry| {
                let classes = move || {
                    let is_outside = selection
                        .with(|selection| is_outside_of(selection.as_ref(), &entry.point.id));
                    cn(&[DOT, dimmed_of(is_outside)])
                };
                let cx = percent_of(entry.place.x);
                let cy = percent_of(entry.place.y);
                let fill = format!("fill:{}", entry.color);
                view! { <circle cx=cx cy=cy r="4" class=classes style=fill></circle> }
            })
            .collect_view()
    };
    view! {
        <svg aria-hidden="true" class=LAYER>
            {dots}
        </svg>
    }
}

/// The legend is also the way in for the keyboard: a group button selects every point of that group.
#[component]
fn GroupPicker(
    #[prop(into)] selected_group_id: Signal<Option<&'static str>>,
    on_toggle: Callback<&'static str>,
) -> impl IntoView {
    let buttons = move || {
        MODELS
            .iter()
            .map(|model| {
                let id = model.id;
                let is_pressed = move || selected_group_id.get() == Some(id);
                let classes = move || cn(&[GROUP_BUTTON, GROUP_BUTTON_MOTION, pressed_of(is_pressed())]);
                let pressed_text = move || is_pressed().to_string();
                let dot_color = series_color_of(model.series);
                let dot = format!("background-color:{dot_color}");
                view! {
                    <button
                        type="button"
                        aria-pressed=pressed_text
                        on:click=move |_| on_toggle.run(id)
                        class=classes
                    >
                        <span aria-hidden="true" class="size-2 shrink-0 rounded-full" style=dot></span>
                        {model.name}
                    </button>
                }
            })
            .collect_view()
    };
    view! {
        <div role="group" aria-label=GROUP_PICKER_LABEL class="-mx-1.5 flex flex-wrap gap-x-1 gap-y-0.5">
            {buttons}
        </div>
    }
}

/// Latency against tokens for three hundred requests. A person draws a lasso around a cluster, or
/// picks a model, and the headline reads what the selection holds; the arrow keys read each point.
#[component]
fn LassoScatter(lasso: Lasso) -> impl IntoView {
    let layout: &'static Layout = &LAYOUT;
    let plot_width = use_plot_width(FALLBACK_WIDTH);
    let has_selected_by_hand = RwSignal::new(false);
    let drawing = StoredValue::new(None::<Vec<PlotPoint>>);
    let count = layout.placed.len();
    let reading = use_reading(Signal::stored(count), 0, Signal::stored(None), None);
    let shown = move || layout.placed.get(reading.shown_index());
    let shown_place = move || shown().map_or(ORIGIN, |entry| entry.place);
    let shown_x = Signal::derive(move || {
        let value = shown().map_or(0.0, |entry| entry.point.x);
        format_compact(value)
    });
    let shown_y = Signal::derive(move || {
        let value = shown().map_or(0.0, |entry| entry.point.y);
        format_seconds(value)
    });
    let shown_name = Signal::derive(move || {
        let name = shown().map_or("", |entry| entry.group_name);
        name.to_string()
    });
    let shown_color = Signal::derive(move || shown().map(|entry| entry.color.to_string()));
    let shown_ratio = Signal::derive(move || shown_place().x);
    let shown_top = Signal::derive(move || shown_place().y * PLOT_HEIGHT);
    let is_readout_shown = Signal::derive(move || {
        let is_active = reading.is_active();
        let is_still = !lasso.is_drawing.get();
        let has_shown = shown().is_some();
        is_active && is_still && has_shown
    });
    let is_gliding = Signal::derive(move || reading.is_gliding());
    let ring_style = move || {
        let place = shown_place();
        let left = percent_of(place.x);
        let top = percent_of(place.y);
        format!("left:{left};top:{top}")
    };
    let figures = Memo::new(move |_| {
        lasso
            .selection
            .with(|selection| selected_figures_of(&layout.placed, selection.as_ref()))
    });
    let has_selection = Signal::derive(move || lasso.selection.with(Option::is_some));
    let has_no_selection = Signal::derive(move || !has_selection.get());
    let leader_words = Memo::new(move |_| {
        let leader = figures.with(|figures| figures.leader);
        leader_words_of(has_selection.get(), leader)
    });
    let leader_widths = Signal::derive(move || vec![leader_words.get()]);
    let headline = Memo::new(move |_| {
        let words = leader_words.get();
        figures.with(|figures| headline_of(figures, &words))
    });
    let summary = Signal::derive(move || format!("{}.", headline.get()));
    let shown_count = Signal::derive(move || figures.with(|figures| figures.count as f64));
    let shown_average = Signal::derive(move || figures.with(|figures| figures.average_y));
    let spoken_point = Signal::derive(move || {
        let name = shown_name.get();
        let y = shown_y.get();
        let x = shown_x.get();
        let point_reading = format!("{name}: {y} {Y_NAME}, {x} {X_NAME}");
        reading_aloud(reading.is_reading_by_keys(), point_reading)
    });
    let spoken_selection = Signal::derive(move || {
        let words = headline.get();
        spoken_selection_of(has_selection.get(), &words, has_selected_by_hand.get())
    });
    let settled_points = move || {
        let is_drawing = lasso.is_drawing.get();
        lasso
            .selection
            .with(|selection| settled_points_of(selection.as_ref(), is_drawing))
    };
    let drawn_classes = move || {
        let is_drawing = lasso.is_drawing.get();
        cn(&[DRAWN_LASSO, hidden_unless(is_drawing)])
    };
    let selected_group_id = Signal::derive(move || {
        lasso
            .selection
            .with(|selection| group_id_of(selection.as_ref()))
    });
    let tick_labels = Signal::derive(move || tick_labels_of(&layout.x_scale, plot_width.width()));
    let format_y: TickFormat = format_seconds;
    let plot_classes = cn(&[PLOT_SURFACE, "cursor-crosshair select-none"]);
    let plot_height = px_of(PLOT_HEIGHT);
    let plot_style = format!("height:{plot_height}");
    let start_lasso = move |event: PointerEvent| {
        if event.button() != 0 {
            return;
        }
        lasso.stop_tracing();
        capture_pointer(&event);
        let place = place_from(&event);
        let path = vec![place];
        lasso.write(&path);
        drawing.set_value(Some(path));
        reading.point_to(None);
        has_selected_by_hand.set(true);
        lasso.is_drawing.set(true);
    };
    let move_pointer = move |event: PointerEvent| {
        let mut current = drawing.get_value();
        let Some(path) = current.as_mut() else {
            let nearest = nearest_index_of(&layout.placed, &event);
            reading.point_to(nearest);
            return;
        };
        let place = place_from(&event);
        let has_grown = add_place(path, place);
        if !has_grown {
            return;
        }
        lasso.write(path);
        drawing.set_value(current);
    };
    let end_lasso = move |_: PointerEvent| {
        let Some(path) = drawing.get_value() else {
            return;
        };
        drawing.set_value(None);
        let is_click = path.len() < MIN_LASSO_PLACES;
        if is_click {
            lasso.clear();
            return;
        }
        lasso.select_lasso(&path);
    };
    let cancel_lasso = move |_: PointerEvent| {
        drawing.set_value(None);
        lasso.is_drawing.set(false);
    };
    let toggle_group = Callback::new(move |group_id: &'static str| {
        lasso.stop_tracing();
        has_selected_by_hand.set(true);
        lasso.is_drawing.set(false);
        let is_picked = selected_group_id.get_untracked() == Some(group_id);
        if is_picked {
            lasso.selection.set(None);
            return;
        }
        let picked = group_selection_of(&layout.placed, group_id);
        lasso.selection.set(Some(picked));
    });
    let clear_on_escape = move |event: KeyboardEvent| {
        if event.key() == "Escape" {
            lasso.clear();
        }
    };
    let ring = move || {
        is_readout_shown.get().then(|| {
            view! { <span aria-hidden="true" class=RING style=ring_style></span> }
        })
    };
    let headline_view = move || {
        view! {
            <p class=HEADLINE>
                <MotionNumber value=shown_count format=COUNT_FORMAT class=COUNT_FIGURE />
                <span>"requests,"</span>
                <MotionNumber
                    value=shown_average
                    format=AVERAGE_FORMAT
                    suffix=Y_UNIT
                    class=STRONG_WORDS
                />
                <span>"average latency,"</span>
                <WordRoll text=leader_words labels=leader_widths class=STRONG_WORDS />
            </p>
        }
        .into_any()
    };
    let plot_view = move || {
        view! {
            <div class="grid grid-cols-[auto_minmax(0,1fr)] gap-x-2">
                <ValueAxis scale=layout.y_scale.clone() height=PLOT_HEIGHT format=format_y />
                <div
                    node_ref=plot_width.node()
                    role="group"
                    tabindex="0"
                    aria-label=PLOT_LABEL
                    class=plot_classes.clone()
                    style=plot_style.clone()
                    on:pointerleave=move |event| reading.leave(&event)
                    on:focus=move |event| reading.focus(&event)
                    on:blur=move |_| reading.blur()
                    on:keydown=move |event| reading.press_key(&event)
                    on:pointerdown=start_lasso
                    on:pointermove=move_pointer
                    on:pointerup=end_lasso
                    on:pointercancel=cancel_lasso
                >
                    <GridLines scale=layout.y_scale.clone() height=PLOT_HEIGHT />
                    <Dots selection=lasso.selection />
                    <svg aria-hidden="true" viewBox=LASSO_VIEW_BOX preserveAspectRatio="none" class=LAYER>
                        <polygon
                            points=settled_points
                            vector-effect="non-scaling-stroke"
                            class=SETTLED_LASSO
                        ></polygon>
                        <polyline
                            points=move || lasso.drawn.get()
                            vector-effect="non-scaling-stroke"
                            class=drawn_classes
                        ></polyline>
                    </svg>
                    {ring}
                    <Readout
                        ratio=shown_ratio
                        top=shown_top
                        is_visible=is_readout_shown
                        is_gliding=is_gliding
                        has_crosshair=false
                    >
                        <ReadoutTitle>{shown_name}</ReadoutTitle>
                        <ReadoutRow value=shown_y name=Y_NAME color=shown_color />
                        <ReadoutRow value=shown_x name=X_NAME />
                    </Readout>
                </div>
                <span aria-hidden="true"></span>
                <CategoryAxis labels=tick_labels class="mt-2" />
            </div>
        }
        .into_any()
    };
    let actions = move || {
        view! {
            <Button
                r#type="button"
                variant=ButtonVariant::Ghost
                size=ButtonSize::Sm
                disabled=has_no_selection
                on_click=move |_| lasso.clear()
            >
                "Clear selection"
            </Button>
        }
    };
    view! {
        <ChartCard title=TITLE note=NOTE summary=summary actions=actions class="w-full">
            <div class="flex flex-col gap-4" on:keydown=clear_on_escape>
                {headline_view}
                {plot_view}
                <GroupPicker selected_group_id=selected_group_id on_toggle=toggle_group />
                <p class="text-muted-foreground text-xs text-pretty">{HINT}</p>
            </div>
            <LiveRegion message=spoken_point />
            <LiveRegion message=spoken_selection />
            <DataTable caption=CAPTION columns=columns_of() rows=rows_of(&layout.placed) />
        </ChartCard>
    }
    .into_any()
}

/// Latency against tokens for three models. A demonstration clears the opening lasso, traces one
/// round the fast model's cluster, then one round the largest model's, until a person takes over.
#[component]
pub fn Chart11() -> impl IntoView {
    let lasso = use_lasso();
    let max_loop: &'static [PlotPoint] = &MAX_LOOP;
    let swift_loop: &'static [PlotPoint] = &SWIFT_LOOP;
    let steps = vec![
        AutoplayStep::new(2200.0, move || lasso.clear()),
        AutoplayStep::new(900.0, move || lasso.trace(swift_loop, TRACE_MS)),
        AutoplayStep::new(READ_SWIFT_MS, move || lasso.clear()),
        AutoplayStep::new(900.0, move || lasso.trace(max_loop, TRACE_MS)),
        AutoplayStep::new(READ_MAX_MS, hold),
    ];
    let options = AutoplayOptions::new()
        .loop_after(1200.0)
        .on_reset(move || lasso.select_lasso(max_loop));
    let demo = use_chart_demo(steps, options);
    view! {
        <div node_ref=demo.node_ref class="flex min-h-[28.5rem] w-full max-w-[34rem]">
            <LassoScatter lasso=lasso />
        </div>
    }
}
