use std::cmp::Ordering;
use std::collections::{HashMap, HashSet};
use std::f64::consts::PI;
use std::sync::LazyLock;

use gpui::{KeyDownEvent, Role};
use ndekoui_gpui::html::PointerEvent;
use ndekoui_gpui::number_format::NumberFormatOptions;
use ndekoui_gpui::paint::Shapes;
use ndekoui_gpui::prelude::*;
use ndekoui_gpui::time::Frames;
use ndekoui_gpui::{html, js_cos, js_sin, paint};

use crate::components::core::motion_number::MotionNumber;
use crate::components::core::word_roll::WordRoll;
use crate::components::hooks::use_autoplay::{AutoplayOptions, AutoplayStep};
use crate::components::lib::agent_run::{SeriesSlot, series_color_of};
use crate::components::lib::demonstration::{hold, spoken_unless};
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::live_region::LiveRegion;

use super::parts::axis::{
    AxisLabel, CategoryAxis, GridLines, ValueAxis, label_step_of, spaced_labels_of,
};
use super::parts::chart_card::ChartCard;
use super::parts::data_table::{DataRow, DataTable};
use super::parts::format::{
    COUNT_FORMAT, format_compact, format_count, formatted, js_number, to_fixed,
};
use super::parts::plot::plot_surface_look;
use super::parts::random::{SeededRandom, seeded_random, spread_of};
use super::parts::readout::{Readout, ReadoutRow, ReadoutTitle};
use super::parts::scale::{
    Domain, Scale, clamp, extent_of, nice_scale_of, percent_of, ratio_of, sum_of, with_zero,
};
use super::parts::use_chart_demo::use_chart_demo;
use super::parts::use_plot_width::use_plot_width;
use super::parts::use_reading::{reading_aloud, use_reading};

#[derive(Clone)]
struct Model {
    id: &'static str,
    name: &'static str,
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

#[derive(Clone, Copy, Debug, PartialEq)]
struct PlotPoint {
    x: f64,
    y: f64,
}

#[derive(Clone, Debug, PartialEq)]
struct Placed {
    point: ScatterPoint,
    place: PlotPoint,
    color: Hsla,
    group_name: &'static str,
}

#[derive(Clone, Debug, PartialEq)]
struct Selection {
    ids: HashSet<String>,
    lasso: Option<Vec<PlotPoint>>,
    group_id: Option<&'static str>,
}

#[derive(Clone)]
struct Layout {
    x_scale: Scale,
    y_scale: Scale,
    placed: Vec<Placed>,
}

#[derive(Clone, Debug, PartialEq)]
struct Figures {
    count: usize,
    average_y: f64,
    leader: &'static str,
}

#[derive(Clone)]
struct Oval {
    center: PlotPoint,
    radius_x: f64,
    radius_y: f64,
}

const PLOT_HEIGHT: f64 = 220.0;

const MAX_LINES: f64 = 4.0;

const FALLBACK_WIDTH: f64 = 460.0;

const LASSO_UNITS: f64 = 1000.0;

const LASSO_VIEW_BOX: &str = "0 0 1000 1000";

const MIN_LASSO_PLACES: usize = 6;

const MIN_STEP: f64 = 0.012;

const HOVER_REACH_PX: f64 = 28.0;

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

const NOUN: &str = "requests";

const GROUP_NOUN: &str = "models";

const X_NAME: &str = "tokens";

const Y_NAME: &str = "latency";

const Y_UNIT: &str = "s";

const GROUP_PICKER_LABEL: &str = "Select the requests of one group";

fn headline_look() -> Look {
    Look::new()
        .text_color(theme().muted_foreground)
        .flex()
        .flex_wrap()
        .items_baseline()
        .gap_x_1p5()
        .text_size(px(13.0))
}

fn count_figure_look() -> Look {
    Look::new()
        .text_color(theme().foreground)
        .text_2xl()
        .line_height(rems(2.0))
        .font_weight(FontWeight::SEMIBOLD)
}

fn strong_words_look() -> Look {
    Look::new()
        .text_color(theme().foreground)
        .font_weight(FontWeight::MEDIUM)
}

fn layer_look() -> Look {
    Look::new()
        .pointer_events_none()
        .absolute()
        .inset_0()
        .size_full()
        .overflow_visible()
}

fn dot_look() -> Look {
    Look::new()
        .stroke(theme().card)
        .stroke_width(px(1.5))
        .transition(Moves::OPACITY, 200, Curve::Default)
}

fn settled_lasso_look() -> Look {
    Look::new()
        .fill(theme().foreground.opacity(0.04))
        .stroke(theme().foreground.opacity(0.5))
        .stroke_width(px(1.5))
        .stroke_dash(&[4.0, 3.0])
}

fn drawn_lasso_look() -> Look {
    Look::new()
        .stroke(theme().foreground.opacity(0.6))
        .fill_none()
        .stroke_width(px(1.5))
}

fn ring_look() -> Look {
    Look::new()
        .ring(px(2.0), theme().foreground.opacity(0.5))
        .pointer_events_none()
        .absolute()
        .size_3p5()
        .translate(relative(-0.5), relative(-0.5))
        .rounded_full()
}

fn group_button_look() -> Look {
    Look::new()
        .flex()
        .h_7()
        .cursor_pointer()
        .items_center()
        .gap_2()
        .rounded(theme().radius_md)
        .px_1p5()
        .text_xs()
        .line_height(rems(1.0))
        .hover(|look| look.bg(theme().foreground.opacity(0.05)))
        .focus_visible(|look| look.ring_color(theme().ring.opacity(0.25)))
}

fn group_button_motion_look() -> Look {
    Look::new()
        .transition(Moves::COLORS | Moves::MOVE, 150, Curve::OutStrong)
        .focus_visible(|look| look.ring_width(px(3.0)))
        .active(|look| look.scale(0.97))
}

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

const TOKEN_PULL: f64 = 0.5;

const LOOP_CORNERS: usize = 40;

const FULL_TURN: f64 = PI * 2.0;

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

const READ_SWIFT_MS: f64 = TRACE_MS + 2600.0;

const READ_MAX_MS: f64 = TRACE_MS + 1800.0;

static LAYOUT: LazyLock<Layout> = LazyLock::new(sample_layout);

static MAX_LOOP: LazyLock<Vec<PlotPoint>> = LazyLock::new(|| loop_of(&MAX_OVAL, 5));

static SWIFT_LOOP: LazyLock<Vec<PlotPoint>> = LazyLock::new(|| loop_of(&SWIFT_OVAL, 9));

fn scale_of(values: &[f64]) -> Scale {
    let extent = extent_of(values);
    let domain = with_zero(extent);
    nice_scale_of(domain, MAX_LINES)
}

fn color_of(group: Option<&Model>) -> Hsla {
    let Some(group) = group else {
        return theme().muted_foreground;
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

fn dimmed_of(is_dimmed: bool) -> Look {
    if is_dimmed {
        return Look::new().opacity(0.16);
    }
    Look::new()
}

fn pressed_of(is_pressed: bool) -> Look {
    if is_pressed {
        return Look::new().bg(theme().foreground.opacity(0.06));
    }
    Look::new()
}

fn hidden_unless(is_shown: bool) -> Look {
    if is_shown {
        return Look::new();
    }
    Look::new().hidden()
}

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

fn loop_of(oval: &Oval, seed: u32) -> Vec<PlotPoint> {
    let mut random = seeded_random(seed);
    (0..LOOP_CORNERS)
        .map(|corner| corner_at(oval, corner, &mut random))
        .collect()
}

fn drawn_corners_of(progress: f64, corner_count: usize) -> usize {
    let drawn = progress * corner_count as f64;
    let whole = drawn.ceil() as usize;
    whole.min(corner_count)
}

fn place_from(event: &PointerEvent, width: f64) -> PlotPoint {
    let offset = event.element_coordinates();
    let x = offset.x / width;
    let y = offset.y / PLOT_HEIGHT;
    PlotPoint { x, y }
}

#[derive(Clone, Copy, PartialEq)]
struct Lasso {
    selection: Signal<Option<Selection>>,
    is_drawing: Signal<bool>,
    drawn: Signal<Option<String>>,
    tracing: Signal<Option<Task>>,
}

impl Lasso {
    fn write(&self, path: &[PlotPoint]) {
        let points = lasso_points_of(path);
        let drawn = self.drawn;
        drawn.set(Some(points));
    }

    fn stop_tracing(&self) {
        let tracing = self.tracing;
        let running = *tracing.peek();
        tracing.set(None);
        let Some(task) = running else {
            return;
        };
        task.cancel();
    }

    fn select_lasso(&self, path: &[PlotPoint]) {
        let layout: &'static Layout = &LAYOUT;
        let selection = lasso_selection_of(&layout.placed, path);
        let is_drawing = self.is_drawing;
        let selected = self.selection;
        is_drawing.set(false);
        selected.set(Some(selection));
    }

    fn clear(&self) {
        self.stop_tracing();
        let is_drawing = self.is_drawing;
        let selected = self.selection;
        is_drawing.set(false);
        selected.set(None);
    }

    fn trace(&self, path: &'static [PlotPoint], duration_ms: f64) {
        self.stop_tracing();
        let is_drawing = self.is_drawing;
        is_drawing.set(true);
        let lasso = *self;
        let task = spawn(async move {
            lasso.play_trace(path, duration_ms).await;
        });
        let tracing = self.tracing;
        tracing.set(Some(task));
    }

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

#[track_caller]
fn use_lasso(window: &mut Window, cx: &mut App) -> Lasso {
    let selection = use_signal(window, cx, || {
        let layout: &'static Layout = &LAYOUT;
        let opening = lasso_selection_of(&layout.placed, &MAX_LOOP);
        Some(opening)
    });
    let is_drawing = use_signal(window, cx, || false);
    let drawn = use_signal(window, cx, || None::<String>);
    let tracing = use_signal(window, cx, || None::<Task>);
    Lasso {
        selection,
        is_drawing,
        drawn,
        tracing,
    }
}

fn dot_looks_of(selection: Option<&Selection>, entry: &Placed) -> Look {
    let is_outside = is_outside_of(selection, &entry.point.id);
    cn([dot_look(), dimmed_of(is_outside)])
}

fn fill_of(entry: &Placed) -> Look {
    Look::new().fill(entry.color)
}

struct Dots {
    key: Key,
    lasso: Lasso,
}

component!(Dots);

impl Dots {
    #[track_caller]
    pub fn new(lasso: Lasso) -> Self {
        Self {
            key: Key::here(),
            lasso,
        }
    }
}

impl RenderOnce for Dots {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { lasso, .. } = self;

        let layout: &'static Layout = &LAYOUT;
        let selection = lasso.selection.read();
        paint::vector_of_box()
            .look(layer_look())
            .data("aria-hidden", true)
            .shapes(layout.placed.iter().map(|entry| {
                paint::circle_at(&percent_of(entry.place.x), &percent_of(entry.place.y), 4.0).look(
                    cn([dot_looks_of(selection.as_ref(), entry), fill_of(entry)]),
                )
            }))
    }
}

fn drawn_lasso(lasso: Lasso) -> Shapes {
    let points = lasso.drawn.read().clone().unwrap_or_default();
    let is_drawing = *lasso.is_drawing.read();
    let looks = cn([drawn_lasso_look(), hidden_unless(is_drawing)]);
    Shapes::new().shape(
        paint::points("polyline", &points)
            .look(looks)
            .attribute("vector-effect", "non-scaling-stroke"),
    )
}

fn pressed_text_of(is_pressed: bool) -> String {
    is_pressed.to_string()
}

fn group_button_looks_of(is_pressed: bool) -> Look {
    cn([
        group_button_look(),
        group_button_motion_look(),
        pressed_of(is_pressed),
    ])
}

fn dot_style_of(model: &Model) -> Look {
    let color = series_color_of(model.series);
    Look::new().bg(color)
}

struct GroupPicker {
    key: Key,
    selected_group_id: Option<&'static str>,
    on_toggle: EventHandler<&'static str>,
}

component!(GroupPicker);

impl GroupPicker {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            selected_group_id: None,
            on_toggle: Callback::new(|_| {}),
        }
    }

    pub fn selected_group_id(mut self, selected_group_id: &'static str) -> Self {
        self.selected_group_id = Some(selected_group_id);
        self
    }

    pub fn on_toggle(mut self, on_toggle: impl Fn(&'static str) + 'static) -> Self {
        self.on_toggle = Callback::new(on_toggle);
        self
    }
}

impl RenderOnce for GroupPicker {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self {
            selected_group_id,
            on_toggle,
            ..
        } = self;

        div()
            .look(
                Look::new()
                    .mx_neg_1p5()
                    .flex()
                    .flex_wrap()
                    .gap_x_1()
                    .gap_y_0p5(),
            )
            .role(Role::Group)
            .aria_label(GROUP_PICKER_LABEL)
            .children(MODELS.iter().map(|model| {
                html::button()
                    .key(model.id)
                    .look(group_button_looks_of(selected_group_id == Some(model.id)))
                    .aria_pressed(pressed_text_of(selected_group_id == Some(model.id)) == "true")
                    .on_click({
                        let model = model.clone();
                        let on_toggle = on_toggle.clone();
                        move |_| on_toggle.call(model.id)
                    })
                    .child(
                        div()
                            .look(cn([
                                Look::new().size_2().flex_shrink_0().rounded_full(),
                                dot_style_of(model),
                            ]))
                            .data("aria-hidden", true),
                    )
                    .child(model.name)
            }))
    }
}

struct LassoScatter {
    key: Key,
    lasso: Lasso,
}

component!(LassoScatter);

impl LassoScatter {
    #[track_caller]
    pub fn new(lasso: Lasso) -> Self {
        Self {
            key: Key::here(),
            lasso,
        }
    }
}

impl RenderOnce for LassoScatter {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self { lasso, .. } = self;

        let layout: &'static Layout = &LAYOUT;
        let plot_width = use_plot_width(window, cx, FALLBACK_WIDTH);
        let has_selected_by_hand = use_signal(window, cx, || false);
        let drawing = use_signal(window, cx, || None::<Vec<PlotPoint>>);
        let format_y = use_callback(window, cx, format_seconds);
        let reading = use_reading(window, cx, layout.placed.len(), 0, None, None);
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
        let shown_color = shown.map(|entry| entry.color);
        let shown_top = shown_place.y * PLOT_HEIGHT;
        let is_still = !is_drawing;
        let has_shown = shown.is_some();
        let is_readout_shown = reading.is_active() && is_still && has_shown;
        let ring_left = relative(shown_place.x as f32);
        let ring_top = relative(shown_place.y as f32);
        let leader_words = leader_words_of(has_selection, figures.leader);
        let leader_widths = vec![leader_words.clone()];
        let headline = headline_of(&figures, &leader_words);
        let summary = format!("{headline}.");
        let point_reading = format!("{shown_name}: {shown_y} {Y_NAME}, {shown_x} {X_NAME}");
        let spoken_point = reading_aloud(reading.is_reading_by_keys(), point_reading);
        let spoken_selection =
            spoken_selection_of(has_selection, &headline, has_selected_by_hand());
        let tick_labels = tick_labels_of(&layout.x_scale, plot_width.width());
        let plot_looks = cn([
            plot_surface_look(),
            Look::new().cursor_crosshair().select_none(),
        ]);
        let plot_height = px(PLOT_HEIGHT as f32);
        let start_lasso = {
            let drawing = drawing.clone();
            let has_selected_by_hand = has_selected_by_hand.clone();
            let lasso = lasso.clone();
            let plot_width = plot_width.clone();
            let reading = reading.clone();
            move |event: PointerEvent| {
                let button = event.trigger_button();
                let is_primary = button == Some(MouseButton::Left);
                if !is_primary {
                    return;
                }
                lasso.stop_tracing();
                let place = place_from(&event, plot_width.width());
                let path = vec![place];
                lasso.write(&path);
                drawing.set(Some(path));
                reading.point_to(None);
                has_selected_by_hand.set(true);
                let drawing_flag = lasso.is_drawing;
                drawing_flag.set(true);
            }
        };
        let move_pointer = {
            let drawing = drawing.clone();
            let lasso = lasso.clone();
            let layout = layout.clone();
            let plot_width = plot_width.clone();
            let reading = reading.clone();
            move |event: PointerEvent| {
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
            }
        };
        let end_lasso = {
            let drawing = drawing.clone();
            let lasso = lasso.clone();
            move |_: PointerEvent| {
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
            }
        };
        let cancel_lasso = {
            let lasso = lasso.clone();
            move |_: PointerEvent| {
                drawing.set(None);
                let drawing_flag = lasso.is_drawing;
                drawing_flag.set(false);
            }
        };
        let toggle_group = {
            let lasso = lasso.clone();
            let layout = layout.clone();
            let selected_group_id = selected_group_id.clone();
            move |group_id: &'static str| {
                lasso.stop_tracing();
                has_selected_by_hand.set(true);
                let drawing_flag = lasso.is_drawing;
                drawing_flag.set(false);
                let selected = lasso.selection;
                let is_picked = selected_group_id == Some(group_id);
                if is_picked {
                    selected.set(None);
                    return;
                }
                let picked = group_selection_of(&layout.placed, group_id);
                selected.set(Some(picked));
            }
        };
        let clear_on_escape = {
            let lasso = lasso.clone();
            move |event: KeyDownEvent| {
                let key = html::key_of(&event).to_string();
                let is_escape = key == "Escape";
                if is_escape {
                    lasso.clear();
                }
            }
        };
        ChartCard::new()
            .look(Look::new().w_full())
            .title(TITLE)
            .note(NOTE)
            .summary(summary)
            .actions(
                Button::new()
                    .r#type("button")
                    .variant(ButtonVariant::Ghost)
                    .size(ButtonSize::Sm)
                    .disabled(!has_selection)
                    .on_click({
                        let lasso = lasso.clone();
                        move |_| lasso.clear()
                    })
                    .child("Clear selection")
                    .into_any_element(),
            )
            .child(
                html::tag()
                    .look(Look::new().flex().flex_col().gap_4())
                    .on_key_down(clear_on_escape)
                    .child(
                        div()
                            .look(headline_look())
                            .child(
                                MotionNumber::new()
                                    .look(count_figure_look())
                                    .value(figures.count as f64)
                                    .format(COUNT_FORMAT),
                            )
                            .child(div().child("requests,"))
                            .child(
                                MotionNumber::new()
                                    .look(strong_words_look())
                                    .value(figures.average_y)
                                    .format(AVERAGE_FORMAT)
                                    .suffix(Y_UNIT),
                            )
                            .child(div().child("average latency,"))
                            .child(
                                WordRoll::new()
                                    .look(strong_words_look())
                                    .text(leader_words)
                                    .labels(leader_widths),
                            ),
                    )
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .grid()
                                    .grid_columns(&[Track::Auto, Track::Fr(1.0)])
                                    .gap_x_2(),
                            )
                            .child(
                                ValueAxis::new(layout.y_scale.clone(), move |event| {
                                    format_y.call(event)
                                })
                                .height(PLOT_HEIGHT),
                            )
                            .child(
                                html::tag()
                                    .look(cn([plot_looks, Look::new().h(plot_height)]))
                                    .role(Role::Group)
                                    .tabindex(0)
                                    .aria_label(PLOT_LABEL)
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
                                    .on_key_down({
                                        let reading = reading.clone();
                                        move |event| reading.press_key(event)
                                    })
                                    .captures_pointer(true)
                                    .on_pointer_down(start_lasso)
                                    .on_pointer_move(move_pointer)
                                    .on_pointer_up(end_lasso)
                                    .on_pointer_cancel(cancel_lasso)
                                    .child(
                                        GridLines::new(layout.y_scale.clone()).height(PLOT_HEIGHT),
                                    )
                                    .child(Dots::new(lasso))
                                    .child(
                                        paint::vector_in(LASSO_VIEW_BOX)
                                            .look(layer_look())
                                            .data("aria-hidden", true)
                                            .stretched()
                                            .shape(
                                                paint::points("polygon", &settled_points)
                                                    .look(settled_lasso_look())
                                                    .attribute(
                                                        "vector-effect",
                                                        "non-scaling-stroke",
                                                    ),
                                            )
                                            .shapes(drawn_lasso(lasso)),
                                    )
                                    .when(is_readout_shown, |parent| {
                                        parent.child(
                                            div()
                                                .look(cn([
                                                    ring_look(),
                                                    Look::new().left(ring_left).top(ring_top),
                                                ]))
                                                .data("aria-hidden", true),
                                        )
                                    })
                                    .child(
                                        Readout::new()
                                            .ratio(shown_place.x)
                                            .top(shown_top)
                                            .is_visible(is_readout_shown)
                                            .is_gliding(reading.is_gliding())
                                            .has_crosshair(false)
                                            .child(ReadoutTitle::new().child(shown_name))
                                            .child(
                                                ReadoutRow::new()
                                                    .value(shown_y)
                                                    .name(Y_NAME)
                                                    .when_some(shown_color, |parent, color| {
                                                        parent.color(color)
                                                    }),
                                            )
                                            .child(ReadoutRow::new().value(shown_x).name(X_NAME)),
                                    )
                                    .child(plot_width.measured.probe()),
                            )
                            .child(div().look(Look::new()).data("aria-hidden", true))
                            .child(CategoryAxis::new(tick_labels).look(Look::new().mt_2())),
                    )
                    .child(
                        GroupPicker::new()
                            .when_some(selected_group_id, |parent, selected_group_id| {
                                parent.selected_group_id(selected_group_id)
                            })
                            .on_toggle(toggle_group),
                    )
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .text_color(theme().muted_foreground)
                                    .text_xs()
                                    .line_height(rems(1.0)),
                            )
                            .child(HINT),
                    ),
            )
            .child(LiveRegion::new().message(spoken_point))
            .child(LiveRegion::new().message(spoken_selection))
            .child(DataTable::new(columns_of(), rows_of(&layout.placed)).caption(CAPTION))
    }
}

pub struct Chart11 {
    key: Key,
}

component!(Chart11);
ndekoui_gpui::default_new!(Chart11);

#[allow(dead_code)]
impl Chart11 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Chart11 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let lasso = use_lasso(window, cx);
        let max_loop: &'static [PlotPoint] = &MAX_LOOP;
        let swift_loop: &'static [PlotPoint] = &SWIFT_LOOP;
        let steps = vec![
            AutoplayStep::new(2200.0, {
                let lasso = lasso.clone();
                move || lasso.clear()
            }),
            AutoplayStep::new(900.0, {
                let lasso = lasso.clone();
                move || lasso.trace(swift_loop, TRACE_MS)
            }),
            AutoplayStep::new(READ_SWIFT_MS, {
                let lasso = lasso.clone();
                move || lasso.clear()
            }),
            AutoplayStep::new(900.0, {
                let lasso = lasso.clone();
                let max_loop = max_loop;
                move || lasso.trace(max_loop, TRACE_MS)
            }),
            AutoplayStep::new(READ_MAX_MS, hold),
        ];
        let options = AutoplayOptions::new().loop_after(1200.0).on_reset({
            let lasso = lasso.clone();
            move || lasso.select_lasso(max_loop)
        });
        let (demo, kept) = use_chart_demo(window, cx, steps, options);
        div()
            .look(cn([
                Look::new()
                    .flex()
                    .min_h(rems(28.5))
                    .w_full()
                    .max_w(rems(34.0)),
                Look::new().min_h(kept.min_height()),
            ]))
            .child(LassoScatter::new(lasso))
            .child(demo.probe())
            .child(kept.probe())
    }
}
