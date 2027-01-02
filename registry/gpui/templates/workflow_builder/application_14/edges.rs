use std::collections::BTreeMap;

use gpui::Hsla;
use ndekoui_gpui::drawing::{RenderRoots, Roots, roots};
use ndekoui_gpui::motion::{CubicBezier, Transition, use_moving_value};
use ndekoui_gpui::paint;
use ndekoui_gpui::prelude::*;

use super::layout::{FlowEdge, FlowLayout, Point, length_of};
use super::run::{Run, StepStatus, TRAVEL_MS};

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum EdgeTone {
    Idle,
    Taken,
    LeftOut,
}

const LINEAR: CubicBezier = CubicBezier::new(0.0, 0.0, 1.0, 1.0);

const EASE: CubicBezier = CubicBezier::new(0.4, 0.0, 0.2, 1.0);

const EASE_IN_OUT: CubicBezier = CubicBezier::new(0.42, 0.0, 0.58, 1.0);

const TRAVEL_SECONDS: f64 = TRAVEL_MS / 1000.0;

const TONE_CHANGE: Transition = Transition::tween(0.3, EASE);

const NEW_LINE: Transition = Transition::tween(0.5, LINEAR);

const REDRAWN_LINE: Transition = Transition::tween(0.3, EASE);

const FILL: Transition = Transition::tween(TRAVEL_SECONDS, LINEAR);

const REDRAWN_FILL: Transition = Transition::tween(TRAVEL_SECONDS, EASE);

/// A line drawn again waits for the steps to be on their way.
const REDRAW_DELAY: f64 = 0.15;

/// Room for the stroke around the line.
const EDGE_MARGIN: f64 = 4.0;

const LEFT_OUT_OPACITY: f64 = 0.35;

fn course_of(course: Transition, cx: &App) -> Transition {
    if prefers_reduced_motion(cx) {
        return Transition::Instant;
    }
    course
}

/// Goes from 0 to 1 once the piece is on the screen.
#[track_caller]
fn use_entrance(window: &mut Window, cx: &mut App, course: Transition, delay: f64) -> f64 {
    let has_entered = use_hook(window, cx, || CopyValue::new(false));
    let is_in = has_entered.get();
    let target = f64::from(u8::from(is_in));
    let course = course_of(course, cx);
    let share = use_moving_value(window, cx, target, &course, delay);
    if !is_in {
        has_entered.set(true);
        window.request_animation_frame();
    }
    share
}

/// How a line comes on the canvas.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Entrance {
    Still,
    Drawn,
    Faded,
}

fn entrance_of(is_new: bool, is_redrawn: bool) -> Entrance {
    if is_new {
        return Entrance::Drawn;
    }
    if is_redrawn {
        return Entrance::Faded;
    }
    Entrance::Still
}

#[derive(Clone, Copy)]
struct Stroke {
    color: Hsla,
    width: Pixels,
    /// The part that is drawn, from the start of the line.
    drawn: f64,
}

/// A line in a picture as large as itself, in the units of the plane.
fn edge_drawing(edge: &FlowEdge, stroke: Stroke) -> impl IntoElement + use<> {
    let across = edge.points.iter().map(|point| point.x);
    let down = edge.points.iter().map(|point| point.y);
    let left = across.clone().fold(f64::MAX, f64::min) - EDGE_MARGIN;
    let right = across.fold(f64::MIN, f64::max) + EDGE_MARGIN;
    let top = down.clone().fold(f64::MAX, f64::min) - EDGE_MARGIN;
    let bottom = down.fold(f64::MIN, f64::max) + EDGE_MARGIN;
    let width = right - left;
    let height = bottom - top;
    let line = Look::new()
        .fill_none()
        .stroke(stroke.color)
        .stroke_width(stroke.width);
    let line = paint::path(&edge.path).look(line);
    let line = match stroke.drawn >= 1.0 {
        true => line,
        false => line
            .attribute("pathLength", 1)
            .attribute("stroke-dasharray", format!("{} 1", stroke.drawn)),
    };
    let place = Look::new()
        .pointer_events_none()
        .absolute()
        .left(px(left as f32))
        .top(px(top as f32))
        .w(px(width as f32))
        .h(px(height as f32));
    paint::vector_in(&format!("{left} {top} {width} {height}"))
        .look(place)
        .shape(line)
}

/// The mark of a run on a line. It runs along the line, or fades in on a line drawn again.
struct EdgeFill {
    key: Key,
    edge: FlowEdge,
    fades: bool,
    opacity: f32,
}

component!(EdgeFill);

impl RenderOnce for EdgeFill {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            edge,
            fades,
            opacity,
            ..
        } = self;

        let fades = *use_hook(window, cx, || CopyValue::new(fades)).peek();
        let (course, delay) = match fades {
            true => (REDRAWN_FILL, REDRAW_DELAY),
            false => (FILL, 0.0),
        };
        let share = use_entrance(window, cx, course, delay);
        let (drawn, shown) = match fades {
            true => (1.0, share as f32),
            false => (share, 1.0),
        };
        let stroke = Stroke {
            color: theme().primary.opacity(shown * opacity),
            width: px(2.0),
            drawn,
        };
        edge_drawing(&edge, stroke)
    }
}

struct EdgePath {
    key: Key,
    edge: FlowEdge,
    tone: EdgeTone,
    is_new: bool,
    is_redrawn: bool,
}

component!(EdgePath);

impl RenderOnce for EdgePath {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            edge,
            tone,
            is_new,
            is_redrawn,
            ..
        } = self;

        let is_taken = tone == EdgeTone::Taken;
        let came_taken = use_hook(window, cx, || CopyValue::new(is_taken));
        if !is_taken {
            came_taken.set(false);
        }
        let entrance = use_hook(window, cx, || {
            CopyValue::new(entrance_of(is_new, is_redrawn))
        });
        let (course, delay) = match entrance.get() {
            Entrance::Still => (Transition::Instant, 0.0),
            Entrance::Drawn => (NEW_LINE, 0.0),
            Entrance::Faded => (REDRAWN_LINE, REDRAW_DELAY),
        };
        let share = use_entrance(window, cx, course, delay);
        let (drawn, shown) = match entrance.get() {
            Entrance::Still => (1.0, 1.0),
            Entrance::Drawn => (share, 1.0),
            Entrance::Faded => (1.0, share as f32),
        };
        let standing = match tone {
            EdgeTone::Idle | EdgeTone::Taken => 1.0,
            EdgeTone::LeftOut => LEFT_OUT_OPACITY,
        };
        let change = course_of(TONE_CHANGE, cx);
        let opacity = use_moving_value(window, cx, standing, &change, 0.0) as f32;
        let stroke = Stroke {
            color: theme().foreground.opacity(0.25 * shown * opacity),
            width: px(1.5),
            drawn,
        };
        let fill = is_taken.then(|| EdgeFill {
            key: Key::here(),
            edge: edge.clone(),
            fades: came_taken.get(),
            opacity,
        });
        let layer = Look::new()
            .pointer_events_none()
            .absolute()
            .top_0()
            .left_0();
        div()
            .look(layer)
            .child(edge_drawing(&edge, stroke))
            .children(fill)
    }
}

fn touches(edge: &FlowEdge, step_id: Option<&str>) -> bool {
    let Some(step_id) = step_id else {
        return false;
    };
    let is_from = edge.from_id == step_id;
    let is_to = edge.to_id.as_deref() == Some(step_id);
    is_from || is_to
}

fn label_tone_of(tone: EdgeTone) -> Look {
    match tone {
        EdgeTone::Idle => Look::new()
            .bg(theme().background)
            .text_color(theme().muted_foreground)
            .ring_color(theme().border),
        EdgeTone::Taken => Look::new()
            .bg(mix(theme().primary, theme().background, 0.1))
            .text_color(theme().primary_ink)
            .ring_color(theme().primary.opacity(0.4)),
        EdgeTone::LeftOut => Look::new()
            .bg(theme().background)
            .text_color(theme().muted_foreground)
            .ring_color(theme().border)
            .opacity(0.5),
    }
}

fn label_look() -> Look {
    Look::new()
        .ring_width(theme().hairline)
        .absolute()
        .top_0()
        .left_0()
        .flex()
        .h(px(18.0))
        .max_w(rems(11.0))
        .translate(relative(-0.5), relative(-0.5))
        .items_center()
        .rounded(theme().radius_md)
        .px_1p5()
        .text_size(px(11.0))
        .font_weight(FontWeight::MEDIUM)
        .whitespace_nowrap()
        .transition(Moves::COLORS | Moves::OPACITY, 300, Curve::Default)
}

fn dot_look() -> Look {
    Look::new()
        .bg(theme().primary)
        .pointer_events_none()
        .absolute()
        .top_0()
        .left_0()
        .mt_neg_1()
        .ml_neg_1()
        .size_2()
        .rounded_full()
}

fn is_stopped(status: Option<StepStatus>) -> bool {
    let was_skipped = status == Some(StepStatus::Skipped);
    let was_denied = status == Some(StepStatus::Denied);
    was_skipped || was_denied
}

fn is_left_out(run: &Run, edge: &FlowEdge) -> bool {
    let from_status = run.steps.get(&edge.from_id).map(|step_run| step_run.status);
    if is_stopped(from_status) {
        return true;
    }
    let Some(choice) = run.choices.get(&edge.from_id) else {
        return false;
    };
    let Some(output_id) = edge.output_id.as_ref() else {
        return false;
    };
    choice != output_id
}

fn tone_of(run: &Run, edge: &FlowEdge) -> EdgeTone {
    if run.taken.contains(&edge.id) {
        return EdgeTone::Taken;
    }
    if is_left_out(run, edge) {
        return EdgeTone::LeftOut;
    }
    EdgeTone::Idle
}

fn shown_label_of(label: &str) -> &str {
    if label.trim().is_empty() {
        return "Unnamed";
    }
    label
}

struct EdgeLabel {
    key: Key,
    label: String,
    at: Point,
    tone: EdgeTone,
}

component!(EdgeLabel);

impl EdgeLabel {
    #[track_caller]
    pub fn new(at: Point, tone: EdgeTone) -> Self {
        Self {
            key: Key::here(),
            label: String::new(),
            at,
            tone,
        }
    }

    pub fn label(mut self, label: impl Into<String>) -> Self {
        self.label = label.into();
        self
    }
}

impl RenderOnce for EdgeLabel {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self {
            label, at, tone, ..
        } = self;

        let anchor_style = Look::new().translate(px(at.x as f32), px(at.y as f32));
        let look = cn([label_look(), label_tone_of(tone)]);
        let shown = shown_label_of(&label);
        div()
            .look(cn([
                Look::new().absolute().top_0().left_0().size_0().transition(
                    Moves::MOVE,
                    300,
                    Curve::OutStrong,
                ),
                anchor_style,
            ]))
            .child(
                div()
                    .look(look)
                    .child(div().look(Look::new().truncate()).child(shown.to_string())),
            )
    }
}

fn shares_of(points: &[Point]) -> Vec<f64> {
    let total = length_of(points);
    let mut shares = vec![0.0];
    let mut travelled = 0.0;
    for side in points.windows(2) {
        travelled += length_of(side);
        shares.push(travelled / total);
    }
    shares
}

/// Where the dot is on its way, `share` being the part of the way behind it.
fn place_on(points: &[Point], share: f64) -> Point {
    let shares = shares_of(points);
    let last = points[points.len() - 1];
    let ahead = shares.iter().position(|reached| *reached > share);
    let Some(ahead) = ahead else {
        return last;
    };
    let from = points[ahead - 1];
    let to = points[ahead];
    let side = shares[ahead] - shares[ahead - 1];
    let done = (share - shares[ahead - 1]) / side;
    Point {
        x: from.x + (to.x - from.x) * done,
        y: from.y + (to.y - from.y) * done,
    }
}

const SEEN_FROM: f64 = 0.12;

const SEEN_UNTIL: f64 = 0.85;

fn dot_opacity_at(share: f64) -> f64 {
    if share < SEEN_FROM {
        return EASE_IN_OUT.ease(share / SEEN_FROM);
    }
    if share <= SEEN_UNTIL {
        return 1.0;
    }
    let left = (1.0 - share) / (1.0 - SEEN_UNTIL);
    EASE_IN_OUT.ease(left)
}

/// The dot that runs along the line the run just took. It keeps the way it started on.
struct TravelDot {
    key: Key,
    edge: FlowEdge,
}

component!(TravelDot);

impl RenderOnce for TravelDot {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let route = use_hook(window, cx, || CopyValue::new(self.edge.points));
        let share = use_entrance(window, cx, FILL, 0.0);
        let place = route.with(|route| place_on(route, share));
        let opacity = dot_opacity_at(share);
        let place = Look::new()
            .translate(px(place.x as f32), px(place.y as f32))
            .opacity(opacity as f32);
        div().look(cn([dot_look(), place]))
    }
}

fn dot_edge_of(last_taken: Option<&FlowEdge>, should_reduce_motion: bool) -> Option<FlowEdge> {
    if should_reduce_motion {
        return None;
    }
    let edge = last_taken?;
    let can_travel = length_of(&edge.points) > 0.0;
    if !can_travel {
        return None;
    }
    Some(edge.clone())
}

pub struct EdgeLayer {
    key: Key,
    layout: FlowLayout,
    run: Run,
    labels: BTreeMap<String, String>,
    arrived_id: Option<String>,
    has_edits: bool,
}

roots!(EdgeLayer);

#[allow(dead_code)]
impl EdgeLayer {
    #[track_caller]
    pub fn new(layout: FlowLayout, run: Run) -> Self {
        Self {
            key: Key::here(),
            layout,
            run,
            labels: Default::default(),
            arrived_id: None,
            has_edits: false,
        }
    }

    pub fn labels(mut self, labels: BTreeMap<String, String>) -> Self {
        self.labels = labels;
        self
    }

    pub fn arrived_id(mut self, arrived_id: Option<String>) -> Self {
        self.arrived_id = arrived_id;
        self
    }

    pub fn has_edits(mut self, has_edits: bool) -> Self {
        self.has_edits = has_edits;
        self
    }
}

impl RenderRoots for EdgeLayer {
    fn render_roots(self, window: &mut Window, cx: &mut App) -> Roots {
        let Self {
            layout,
            run,
            labels,
            arrived_id,
            has_edits,
            ..
        } = self;

        let should_reduce_motion = use_prefers_reduced_motion(window, cx);
        let last_taken_id = run.taken.last();
        let last_taken = layout
            .edges
            .iter()
            .find(|edge| Some(&edge.id) == last_taken_id);
        let dot_edge = dot_edge_of(last_taken, should_reduce_motion());
        let dot_mark = format!("{} {}", run.token, run.taken.len());
        let arrived = arrived_id.as_deref();
        let paths = layout.edges.iter().map(|edge| {
            let path = EdgePath {
                key: Key::here(),
                edge: edge.clone(),
                tone: tone_of(&run, edge),
                is_new: touches(edge, arrived),
                is_redrawn: has_edits,
            };
            path.key(format!("{} {}", edge.id, edge.path))
        });
        let edge_labels = layout.edges.iter().filter_map(|edge| {
            let label = labels.get(&edge.id)?;
            let at = edge.label_at?;
            let tone = tone_of(&run, edge);
            let shown = EdgeLabel::new(at, tone)
                .key(edge.id.clone())
                .label(label.clone())
                .into_any_element();
            Some(shown)
        });
        Roots::new()
            .children(paths)
            .children(edge_labels)
            .when_some(dot_edge, |parent, edge| {
                let dot = TravelDot {
                    key: Key::here(),
                    edge,
                };
                parent.child(dot.key(dot_mark))
            })
    }
}
