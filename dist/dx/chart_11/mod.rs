use std::cmp::Ordering;
use std::collections::{HashMap, HashSet};
use std::f64::consts::PI;
use std::sync::LazyLock;

use dioxus::core::Task;
use dioxus::html::input_data::MouseButton;
use dioxus::prelude::*;
use ndekoui_dioxus::number_format::NumberFormatOptions;
use ndekoui_dioxus::time::Frames;
use ndekoui_dioxus::{cn, js_cos, js_sin};

use self::parts::axis::{
    AxisLabel, CategoryAxis, GridLines, ValueAxis, label_step_of, spaced_labels_of,
};
use self::parts::chart_card::ChartCard;
use self::parts::data_table::{DataRow, DataTable};
use self::parts::format::{
    COUNT_FORMAT, format_compact, format_count, formatted, js_number, px_of, to_fixed,
};
use self::parts::plot::PLOT_SURFACE;
use self::parts::random::{SeededRandom, seeded_random, spread_of};
use self::parts::readout::{Readout, ReadoutRow, ReadoutTitle};
use self::parts::scale::{
    Domain, Scale, clamp, extent_of, nice_scale_of, percent_of, ratio_of, sum_of, with_zero,
};
use self::parts::use_chart_demo::use_chart_demo;
use self::parts::use_plot_width::use_plot_width;
use self::parts::use_reading::{reading_aloud, use_reading};
use crate::components::motion_number::MotionNumber;
use crate::components::motion_word_roll::WordRoll;
use crate::components::use_autoplay::{AutoplayOptions, AutoplayStep};
use crate::components::agent_run::{SeriesSlot, series_color_of};
use crate::components::demonstration::{hold, spoken_unless};
use crate::components::button::{Button, ButtonSize, ButtonVariant};
use crate::components::live_region::LiveRegion;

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

/// Keeps the pointer on the plot while a lasso is drawn, even past its edges, as
/// `setPointerCapture` does in React.
const CAPTURE: &str = r#"
const point = document.elementFromPoint(__X__, __Y__);
const plot = point?.closest('[role="group"]');
try {
  plot?.setPointerCapture(__POINTER__);
} catch (error) {}
"#;

fn capture_pointer(event: &PointerEvent) {
    let point = event.client_coordinates();
    let pointer = event.pointer_id().to_string();
    let x = point.x.to_string();
    let y = point.y.to_string();
    let with_x = CAPTURE.replace("__X__", &x);
    let with_y = with_x.replace("__Y__", &y);
    let script = with_y.replace("__POINTER__", &pointer);
    // The script needs no answer: it runs on its own.
    let _ = document::eval(&script);
}

/// Where the pointer is in the plot, from its place on the plot itself: every layer inside lets
/// the pointer through, so the plot is the target.
fn place_from(event: &PointerEvent, width: f64) -> PlotPoint {
    let offset = event.element_coordinates();
    let x = offset.x / width;
    let y = offset.y / PLOT_HEIGHT;
    PlotPoint { x, y }
}

/// The selection of the scatter and the lasso being drawn, shared with the demonstration, which
/// traces, selects and clears from outside as React's handle does.
#[derive(Clone, Copy, PartialEq)]
struct Lasso {
    selection: Signal<Option<Selection>>,
    is_drawing: Signal<bool>,
    /// The `points` of the outline being drawn: none until something is drawn.
    drawn: Signal<Option<String>>,
    tracing: Signal<Option<Task>>,
}

impl Lasso {
    fn write(&self, path: &[PlotPoint]) {
        let points = lasso_points_of(path);
        let mut drawn = self.drawn;
        drawn.set(Some(points));
    }

    fn stop_tracing(&self) {
        let mut tracing = self.tracing;
        let running = *tracing.peek();
        tracing.set(None);
        let Some(task) = running else {
            return;
        };
        task.cancel();
    }

    /// Selects what a lasso holds at once, with nothing drawn on the way.
    fn select_lasso(&self, path: &[PlotPoint]) {
        let layout: &'static Layout = &LAYOUT;
        let selection = lasso_selection_of(&layout.placed, path);
        let mut is_drawing = self.is_drawing;
        let mut selected = self.selection;
        is_drawing.set(false);
        selected.set(Some(selection));
    }

    fn clear(&self) {
        self.stop_tracing();
        let mut is_drawing = self.is_drawing;
        let mut selected = self.selection;
        is_drawing.set(false);
        selected.set(None);
    }

    /// Draws a lasso through these places over a duration, then selects what it holds.
    fn trace(&self, path: &'static [PlotPoint], duration_ms: f64) {
        self.stop_tracing();
        let mut is_drawing = self.is_drawing;
        is_drawing.set(true);
        let lasso = *self;
        let task = spawn(async move {
            lasso.play_trace(path, duration_ms).await;
        });
        let mut tracing = self.tracing;
        tracing.set(Some(task));
    }

    /// The trace on the page's frames: more corners drawn each frame, then the lasso closes.
    async fn play_trace(self, path: &'static [PlotPoint], duration_ms: f64) {
        let mut frames = Frames::start();
        while let Some(elapsed) = frames.next().await {
            let progress = elapsed / duration_ms;
            if progress >= 1.0 {
                break;
            }
            let bounded = progress.max(0.0);
            let corner_count = drawn_corners_of(bounded, path.len());
            self.write(&path[..corner_count]);
        }
        self.write(path);
        self.select_lasso(path);
    }
}

/// The lasso the piece opens with already holds a cluster.
fn use_lasso() -> Lasso {
    let selection = use_signal(|| {
        let layout: &'static Layout = &LAYOUT;
        let opening = lasso_selection_of(&layout.placed, &MAX_LOOP);
        Some(opening)
    });
    let is_drawing = use_signal(|| false);
    let drawn = use_signal(|| None::<String>);
    let tracing = use_signal(|| None::<Task>);
    Lasso {
        selection,
        is_drawing,
        drawn,
        tracing,
    }
}

fn dot_classes_of(selection: Option<&Selection>, entry: &Placed) -> String {
    let is_outside = is_outside_of(selection, &entry.point.id);
    cn(&[DOT, dimmed_of(is_outside)])
}

fn fill_of(entry: &Placed) -> String {
    format!("fill:{}", entry.color)
}

/// Three hundred dots, drawn again only when the selection changes, never when a readout moves.
#[component]
fn Dots(lasso: Lasso) -> Element {
    let layout: &'static Layout = &LAYOUT;
    let selection = lasso.selection.read();
    rsx! {
        svg { "aria-hidden": "true", class: LAYER,
            for entry in layout.placed.iter() {
                circle {
                    key: "{entry.point.id}",
                    "cx": percent_of(entry.place.x),
                    "cy": percent_of(entry.place.y),
                    "r": "4",
                    class: dot_classes_of(selection.as_ref(), entry),
                    style: fill_of(entry),
                }
            }
        }
    }
}

/// The outline being drawn, written on every frame of a trace without drawing the plot again.
#[component]
fn DrawnLasso(lasso: Lasso) -> Element {
    let points = lasso.drawn.read().clone();
    let is_drawing = *lasso.is_drawing.read();
    let classes = cn(&[DRAWN_LASSO, hidden_unless(is_drawing)]);
    rsx! {
        polyline {
            "points": points,
            "vector-effect": "non-scaling-stroke",
            class: classes,
        }
    }
}

fn pressed_text_of(is_pressed: bool) -> String {
    is_pressed.to_string()
}

fn group_button_classes_of(is_pressed: bool) -> String {
    cn(&[GROUP_BUTTON, GROUP_BUTTON_MOTION, pressed_of(is_pressed)])
}

fn dot_style_of(model: &Model) -> String {
    let color = series_color_of(model.series);
    format!("background-color:{color}")
}

/// The legend is also the way in for the keyboard: a group button selects every point of that group.
#[component]
fn GroupPicker(
    selected_group_id: Option<&'static str>,
    on_toggle: EventHandler<&'static str>,
) -> Element {
    rsx! {
        div {
            role: "group",
            "aria-label": GROUP_PICKER_LABEL,
            class: "-mx-1.5 flex flex-wrap gap-x-1 gap-y-0.5",
            for model in MODELS.iter() {
                button {
                    key: "{model.id}",
                    r#type: "button",
                    "aria-pressed": pressed_text_of(selected_group_id == Some(model.id)),
                    onclick: move |_| on_toggle.call(model.id),
                    class: group_button_classes_of(selected_group_id == Some(model.id)),
                    span {
                        "aria-hidden": "true",
                        class: "size-2 shrink-0 rounded-full",
                        style: dot_style_of(model),
                    }
                    "{model.name}"
                }
            }
        }
    }
}

/// Latency against tokens for three hundred requests. A person draws a lasso around a cluster, or
/// picks a model, and the headline reads what the selection holds; the arrow keys read each point.
#[component]
fn LassoScatter(lasso: Lasso) -> Element {
    let layout: &'static Layout = &LAYOUT;
    let plot_width = use_plot_width(FALLBACK_WIDTH);
    let mut has_selected_by_hand = use_signal(|| false);
    let mut drawing = use_signal(|| None::<Vec<PlotPoint>>);
    let format_y = use_callback(format_seconds);
    let reading = use_reading(layout.placed.len(), 0, None, None);
    let is_drawing = *lasso.is_drawing.read();
    let selection = lasso.selection.read();
    let figures = selected_figures_of(&layout.placed, selection.as_ref());
    let has_selection = selection.is_some();
    let selected_group_id = group_id_of(selection.as_ref());
    let settled_points = settled_points_of(selection.as_ref(), is_drawing);
    drop(selection);
    let shown = layout.placed.get(reading.shown_index());
    let shown_place = shown.map_or(ORIGIN, |entry| entry.place);
    let shown_x_value = shown.map_or(0.0, |entry| entry.point.x);
    let shown_y_value = shown.map_or(0.0, |entry| entry.point.y);
    let shown_x = format_compact(shown_x_value);
    let shown_y = format_seconds(shown_y_value);
    let shown_name = shown.map_or("", |entry| entry.group_name);
    let shown_color = shown.map(|entry| entry.color.to_string());
    let shown_top = shown_place.y * PLOT_HEIGHT;
    let is_still = !is_drawing;
    let has_shown = shown.is_some();
    let is_readout_shown = reading.is_active() && is_still && has_shown;
    let ring_left = percent_of(shown_place.x);
    let ring_top = percent_of(shown_place.y);
    let leader_words = leader_words_of(has_selection, figures.leader);
    // Last on its line, the phrase takes its new width at once: its words still roll, and no
    // width is animated frame by frame.
    let leader_widths = vec![leader_words.clone()];
    let headline = headline_of(&figures, &leader_words);
    let summary = format!("{headline}.");
    let point_reading = format!("{shown_name}: {shown_y} {Y_NAME}, {shown_x} {X_NAME}");
    let spoken_point = reading_aloud(reading.is_reading_by_keys(), point_reading);
    let spoken_selection = spoken_selection_of(has_selection, &headline, has_selected_by_hand());
    let tick_labels = tick_labels_of(&layout.x_scale, plot_width.width());
    let plot_classes = cn(&[PLOT_SURFACE, "cursor-crosshair select-none"]);
    let plot_height = px_of(PLOT_HEIGHT);
    let start_lasso = move |event: PointerEvent| {
        let button = event.trigger_button();
        let is_primary = button == Some(MouseButton::Primary);
        if !is_primary {
            return;
        }
        lasso.stop_tracing();
        capture_pointer(&event);
        let place = place_from(&event, plot_width.width());
        let path = vec![place];
        lasso.write(&path);
        drawing.set(Some(path));
        reading.point_to(None);
        has_selected_by_hand.set(true);
        let mut drawing_flag = lasso.is_drawing;
        drawing_flag.set(true);
    };
    let move_pointer = move |event: PointerEvent| {
        let width = plot_width.width();
        let place = place_from(&event, width);
        let mut current = drawing.peek().clone();
        let Some(path) = current.as_mut() else {
            let nearest = nearest_to(&layout.placed, place, width, PLOT_HEIGHT);
            reading.point_to(nearest);
            return;
        };
        let has_grown = add_place(path, place);
        if !has_grown {
            return;
        }
        lasso.write(path);
        drawing.set(current);
    };
    let end_lasso = move |_: PointerEvent| {
        let Some(path) = drawing.peek().clone() else {
            return;
        };
        drawing.set(None);
        let is_click = path.len() < MIN_LASSO_PLACES;
        if is_click {
            lasso.clear();
            return;
        }
        lasso.select_lasso(&path);
    };
    let cancel_lasso = move |_: PointerEvent| {
        drawing.set(None);
        let mut drawing_flag = lasso.is_drawing;
        drawing_flag.set(false);
    };
    let toggle_group = move |group_id: &'static str| {
        lasso.stop_tracing();
        has_selected_by_hand.set(true);
        let mut drawing_flag = lasso.is_drawing;
        drawing_flag.set(false);
        let mut selected = lasso.selection;
        let is_picked = selected_group_id == Some(group_id);
        if is_picked {
            selected.set(None);
            return;
        }
        let picked = group_selection_of(&layout.placed, group_id);
        selected.set(Some(picked));
    };
    let clear_on_escape = move |event: KeyboardEvent| {
        let key = event.key().to_string();
        let is_escape = key == "Escape";
        if is_escape {
            lasso.clear();
        }
    };
    rsx! {
        ChartCard {
            title: TITLE,
            note: NOTE,
            summary,
            actions: rsx! {
                Button {
                    r#type: "button",
                    variant: ButtonVariant::Ghost,
                    size: ButtonSize::Sm,
                    disabled: !has_selection,
                    onclick: move |_| lasso.clear(),
                    "Clear selection"
                }
            },
            class: "w-full",
            div { class: "flex flex-col gap-4", onkeydown: clear_on_escape,
                p { class: HEADLINE,
                    MotionNumber {
                        value: figures.count as f64,
                        format: COUNT_FORMAT,
                        class: COUNT_FIGURE,
                    }
                    span { "requests," }
                    MotionNumber {
                        value: figures.average_y,
                        format: AVERAGE_FORMAT,
                        suffix: Y_UNIT,
                        class: STRONG_WORDS,
                    }
                    span { "average latency," }
                    WordRoll {
                        text: leader_words,
                        labels: leader_widths,
                        class: STRONG_WORDS,
                    }
                }
                div { class: "grid grid-cols-[auto_minmax(0,1fr)] gap-x-2",
                    ValueAxis {
                        scale: layout.y_scale.clone(),
                        height: PLOT_HEIGHT,
                        format: format_y,
                    }
                    div {
                        role: "group",
                        tabindex: "0",
                        "aria-label": PLOT_LABEL,
                        class: "{plot_classes}",
                        style: "height:{plot_height}",
                        onresize: move |event| plot_width.measure(event),
                        onpointerleave: move |event| reading.leave(event),
                        onfocus: move |_| reading.focus(),
                        onblur: move |_| reading.blur(),
                        onkeydown: move |event| reading.press_key(event),
                        onpointerdown: start_lasso,
                        onpointermove: move_pointer,
                        onpointerup: end_lasso,
                        onpointercancel: cancel_lasso,
                        GridLines {
                            scale: layout.y_scale.clone(),
                            height: PLOT_HEIGHT,
                        }
                        Dots { lasso }
                        svg {
                            "aria-hidden": "true",
                            "viewBox": LASSO_VIEW_BOX,
                            "preserveAspectRatio": "none",
                            class: LAYER,
                            polygon {
                                "points": settled_points,
                                "vector-effect": "non-scaling-stroke",
                                class: SETTLED_LASSO,
                            }
                            DrawnLasso { lasso }
                        }
                        if is_readout_shown {
                            span {
                                "aria-hidden": "true",
                                class: RING,
                                style: "left:{ring_left};top:{ring_top}",
                            }
                        }
                        Readout {
                            ratio: shown_place.x,
                            top: shown_top,
                            is_visible: is_readout_shown,
                            is_gliding: reading.is_gliding(),
                            has_crosshair: false,
                            ReadoutTitle { "{shown_name}" }
                            ReadoutRow {
                                value: shown_y,
                                name: Y_NAME,
                                color: shown_color,
                            }
                            ReadoutRow { value: shown_x, name: X_NAME }
                        }
                    }
                    span { "aria-hidden": "true" }
                    CategoryAxis { labels: tick_labels, class: "mt-2" }
                }
                GroupPicker { selected_group_id, on_toggle: toggle_group }
                p { class: "text-muted-foreground text-xs text-pretty", "{HINT}" }
            }
            LiveRegion { message: spoken_point }
            LiveRegion { message: spoken_selection }
            DataTable {
                caption: CAPTION,
                columns: columns_of(),
                rows: rows_of(&layout.placed),
            }
        }
    }
}

/// Latency against tokens for three models. A demonstration clears the opening lasso, traces one
/// round the fast model's cluster, then one round the largest model's, until a person takes over.
#[component]
pub fn Chart11() -> Element {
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
    let (demo, kept) = use_chart_demo(steps, options);
    rsx! {
        div {
            class: "flex min-h-[28.5rem] w-full max-w-[34rem]",
            "data-ndekoui-autoplay": demo.mark(),
            "data-ndekoui-kept-height": kept.mark(),
            onmounted: move |event| {
                demo.on_mounted(event.clone());
                kept.on_mounted(event);
            },
            LassoScatter { lasso }
        }
    }
}

/// The parts this component shares with others of its category.
pub mod parts;
