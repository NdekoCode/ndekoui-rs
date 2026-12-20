use std::f64::consts::{FRAC_1_SQRT_2, FRAC_PI_4};

use leptos::html::Div;
use leptos::prelude::*;
use leptos::wasm_bindgen::{JsCast, JsValue};
use leptos::web_sys::Element;
use ndekoui_leptos::{cn, use_prefers_reduced_motion};

use super::parts::demo_band::DemoBand;
use super::parts::hue::DEFAULT_HUE;
use super::parts::loops::{animate, use_loops};
use super::parts::math::{Point, towards};
use super::parts::seeded::{random_of, seed_of};
use super::parts::use_cells::use_cells;
use crate::components::ui::button::Button;

const DEFAULT_CELL: f64 = 32.0;

const MIN_CELL: f64 = 16.0;

/// A corner is rounded over a quarter of a cell. A run or a jog is never
/// shorter than a cell, so two rounded corners never meet.
const CORNER_SHARE: f64 = 0.25;

/// A route runs this many cells to the right before it may jog, and up to
/// five more.
const MIN_RUN: f64 = 3.0;

const RUN_SPREAD: f64 = 5.0;

/// A jog moves a route by one or two rows.
const MAX_JOG: f64 = 2.0;

/// Routes enter the box two rows apart.
const LANE_GAP: f64 = 2.0;

const REVERSED_SHARE: f64 = 0.4;

/// A line drawn through the middle of a pixel fills that pixel and no
/// other.
const HALF_PIXEL: f64 = 0.5;

const QUARTER_TURN_DEGREES: f64 = 90.0;

/// The length of half a rounded corner, in radii: an eighth of a circle.
const EIGHTH_TURN: f64 = FRAC_PI_4;

/// How far the middle of a rounded corner sits from the corner itself, in
/// radii, along each leg.
const ARC_INSET: f64 = 1.0 - FRAC_1_SQRT_2;

const SPEED_PX: f64 = 90.0;

/// One pulse for about this many pixels of route.
const PULSE_GAP_PX: f64 = 520.0;

const FADE_IN: &str = r#"[{"opacity":0},{"opacity":1}]"#;

const FADE_IN_OPTIONS: &str = r#"{"duration":500,"easing":"ease-out"}"#;

/// A pulse is a short dash centred on its place, with a tail that fades
/// behind it.
const PULSE: &str = "absolute top-0 left-0 -mt-px -ml-2 h-0.5 w-4 rounded-full from-transparent to-current opacity-90";

const NO_TRANSFORM: &str = "none";

const HEAD_RIGHT: &str = "bg-linear-to-r";

const HEAD_LEFT: &str = "bg-linear-to-l";

const HOST_CLASS: &str =
    "pointer-events-none absolute inset-0 overflow-hidden transition-colors duration-500";

/// A place on a route, the way a pulse faces there, and how much of the
/// route lies before it.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Stop {
    x: f64,
    y: f64,
    angle: f64,
    at: f64,
}

#[derive(Clone, Copy, Debug, PartialEq)]
struct Mark {
    x: f64,
    y: f64,
    angle: f64,
    length: f64,
}

#[derive(Clone, Debug, PartialEq)]
struct Route {
    id: String,
    path: String,
    stops: Vec<Stop>,
    length: f64,
    is_reversed: bool,
    /// Where along the route its first pulse starts, from 0 to 1.
    phase: f64,
}

#[derive(Clone, Debug, PartialEq)]
struct Pulse {
    id: String,
    route: Route,
    phase: f64,
    /// Where the pulse sits before it runs, and under reduced motion.
    rest: String,
}

/// A route as it is being walked: its path so far, and where the walk
/// stands.
struct Trace {
    parts: Vec<String>,
    marks: Vec<Mark>,
    length: f64,
    at: Point,
    heading: Point,
}

fn pixel_of(corner: Point, cell: f64) -> Point {
    let across = corner.x * cell;
    let down = corner.y * cell;
    Point {
        x: across + HALF_PIXEL,
        y: down + HALF_PIXEL,
    }
}

/// `Math.sign`: 0 stays 0, where `f64::signum` gives 1.
fn sign_of(value: f64) -> f64 {
    if value == 0.0 {
        return 0.0;
    }
    value.signum()
}

/// Routes only run along the grid, so a heading is one step along one
/// axis.
fn heading_of(from: Point, to: Point) -> Point {
    let across = to.x - from.x;
    let down = to.y - from.y;
    Point {
        x: sign_of(across),
        y: sign_of(down),
    }
}

/// A route never runs to the left: it faces right, down or up.
fn angle_of(heading: Point) -> f64 {
    heading.y * QUARTER_TURN_DEGREES
}

fn step_from(point: Point, heading: Point, distance: f64) -> Point {
    let across = heading.x * distance;
    let down = heading.y * distance;
    Point {
        x: point.x + across,
        y: point.y + down,
    }
}

fn distance_between(from: Point, to: Point) -> f64 {
    let across = to.x - from.x;
    let down = to.y - from.y;
    across.hypot(down)
}

/// The flag an SVG arc takes: 1 when the turn is clockwise on screen.
fn sweep_of(heading: Point, leaving: Point) -> u8 {
    let forward = heading.x * leaving.y;
    let sideways = heading.y * leaving.x;
    let is_clockwise = forward > sideways;
    u8::from(is_clockwise)
}

fn advance(trace: &mut Trace, point: Point, angle: f64, travelled: f64) {
    trace.length += travelled;
    trace.at = point;
    let mark = Mark {
        x: point.x,
        y: point.y,
        angle,
        length: trace.length,
    };
    trace.marks.push(mark);
}

/// One rounded corner: a quarter of a circle between a point short of the
/// corner and a point past it. A pulse is told where the arc starts, where
/// its middle is and where it ends, and turns as it goes from one to the
/// next, so it follows the arc closely on a straight glide.
fn turn(trace: &mut Trace, corner: Point, next: Point, radius: f64) {
    let heading = trace.heading;
    let leaving = heading_of(corner, next);
    let inset = radius * ARC_INSET;
    let half_arc = radius * EIGHTH_TURN;
    let enter = step_from(corner, heading, -radius);
    let exit = step_from(corner, leaving, radius);
    let pulled_back = step_from(corner, heading, -inset);
    let middle = step_from(pulled_back, leaving, inset);
    let angle_in = angle_of(heading);
    let angle_out = angle_of(leaving);
    let angle_sum = angle_in + angle_out;
    let angle_middle = angle_sum / 2.0;
    let straight = distance_between(trace.at, enter);
    let sweep = sweep_of(heading, leaving);
    let line_in = line_to(enter);
    let arc_out = format!("A{radius} {radius} 0 0 {sweep} {} {}", exit.x, exit.y);
    advance(trace, enter, angle_in, straight);
    advance(trace, middle, angle_middle, half_arc);
    advance(trace, exit, angle_out, half_arc);
    trace.parts.push(line_in);
    trace.parts.push(arc_out);
    trace.heading = leaving;
}

fn line_to(point: Point) -> String {
    format!("L{} {}", point.x, point.y)
}

fn stop_of(mark: &Mark, total: f64) -> Stop {
    let at = mark.length / total;
    Stop {
        x: mark.x,
        y: mark.y,
        angle: mark.angle,
        at,
    }
}

fn traced_of(points: &[Point], radius: f64) -> Option<Trace> {
    let first = *points.first()?;
    let second = *points.get(1)?;
    let last = *points.last()?;
    let heading = heading_of(first, second);
    let move_to = format!("M{} {}", first.x, first.y);
    let mut trace = Trace {
        parts: vec![move_to],
        marks: Vec::new(),
        length: 0.0,
        at: first,
        heading,
    };
    let first_angle = angle_of(heading);
    advance(&mut trace, first, first_angle, 0.0);
    for pair in points.windows(2).skip(1) {
        turn(&mut trace, pair[0], pair[1], radius);
    }
    let last_leg = distance_between(trace.at, last);
    let last_angle = angle_of(trace.heading);
    advance(&mut trace, last, last_angle, last_leg);
    let line_out = line_to(last);
    trace.parts.push(line_out);
    Some(trace)
}

/// The row a jog ends on: the side asked for when there is room, the
/// other side otherwise.
fn jog_of(row: f64, reach: f64, is_up: bool, rows: f64) -> f64 {
    let last_row = rows - 1.0;
    let lowest = last_row.max(1.0);
    let raised = row - reach;
    let up = raised.max(1.0);
    let lowered = row + reach;
    let down = lowered.min(lowest);
    let can_go_up = up != row;
    let can_go_down = down != row;
    let goes_up = is_up && can_go_up;
    if goes_up {
        return up;
    }
    if can_go_down {
        return down;
    }
    up
}

/// The corners of one route, in cells. It enters a cell before the left
/// edge and leaves past the right one. Every round draws the same three
/// numbers, whatever the size of the box, so a wider box shows more of the
/// same route and never another one.
fn corners_of(
    next: &mut impl FnMut() -> f64,
    first_row: f64,
    columns: f64,
    rows: f64,
) -> Vec<Point> {
    let last_column = columns + 1.0;
    let mut corners = vec![Point {
        x: -1.0,
        y: first_row,
    }];
    let mut column = -1.0;
    let mut row = first_row;
    while column < last_column {
        let run_roll = next() * RUN_SPREAD;
        let jog_roll = next() * MAX_JOG;
        let is_up = next() < 0.5;
        let run = MIN_RUN + run_roll.floor();
        let reach = 1.0 + jog_roll.floor();
        column += run;
        let target = jog_of(row, reach, is_up, rows);
        let has_room_left = column < last_column;
        let is_turning = target != row && has_room_left;
        if is_turning {
            let bend = Point { x: column, y: row };
            let landing = Point {
                x: column,
                y: target,
            };
            corners.push(bend);
            corners.push(landing);
            row = target;
        }
    }
    corners.push(Point { x: column, y: row });
    corners
}

fn route_of(seed: u32, lane: u32, columns: f64, rows: f64, cell: f64) -> Option<Route> {
    let lane_seed = seed_of(seed, lane);
    let mut next = random_of(lane_seed);
    let is_reversed = next() < REVERSED_SHARE;
    let phase = next();
    let rows_down = f64::from(lane) * LANE_GAP;
    let first_row = 1.0 + rows_down;
    let radius = cell * CORNER_SHARE;
    let corners = corners_of(&mut next, first_row, columns, rows);
    let points: Vec<Point> = corners
        .into_iter()
        .map(|corner| pixel_of(corner, cell))
        .collect();
    let trace = traced_of(&points, radius)?;
    let total = trace.length;
    let stops = trace
        .marks
        .iter()
        .map(|mark| stop_of(mark, total))
        .collect();
    let route = Route {
        id: format!("route-{lane}"),
        path: trace.parts.concat(),
        stops,
        length: total,
        is_reversed,
        phase,
    };
    Some(route)
}

fn routes_of(seed: u32, columns: f64, rows: f64, cell: f64) -> Vec<Route> {
    let last_row = rows - 1.0;
    let usable = last_row.max(1.0);
    let lanes_across = usable / LANE_GAP;
    let fitting = lanes_across.floor();
    let lanes = fitting.max(1.0);
    let lanes = lanes as u32;
    (0..lanes)
        .filter_map(|lane| route_of(seed, lane, columns, rows, cell))
        .collect()
}

/// `Math.round` to the hundredth.
fn rounded_of(value: f64) -> f64 {
    let scaled = value * 100.0;
    let lifted = scaled + 0.5;
    let hundredths = lifted.floor();
    hundredths / 100.0
}

fn transform_of(x: f64, y: f64, angle: f64) -> String {
    let x = rounded_of(x);
    let y = rounded_of(y);
    let angle = rounded_of(angle);
    format!("translate({x}px, {y}px) rotate({angle}deg)")
}

/// Where a pulse is and how it faces once it has covered `phase` of its
/// route.
fn rest_of(route: &Route, phase: f64) -> String {
    let Some(mut before) = route.stops.first() else {
        return NO_TRANSFORM.to_string();
    };
    for stop in &route.stops {
        let is_past = stop.at > phase;
        if is_past {
            let span = stop.at - before.at;
            let covered = phase - before.at;
            let share = covered / span;
            let x = towards(before.x, stop.x, share);
            let y = towards(before.y, stop.y, share);
            let angle = towards(before.angle, stop.angle, share);
            return transform_of(x, y, angle);
        }
        before = stop;
    }
    NO_TRANSFORM.to_string()
}

fn pulses_on(route: &Route) -> Vec<Pulse> {
    let pulses_across = route.length / PULSE_GAP_PX;
    let wanted = pulses_across.round();
    let count = wanted.max(1.0);
    let count = count as u32;
    (0..count)
        .map(|index| {
            let spread = f64::from(index) / f64::from(count);
            let shifted = route.phase + spread;
            let phase = shifted % 1.0;
            let id = format!("{}-{index}", route.id);
            let rest = rest_of(route, phase);
            Pulse {
                id,
                route: route.clone(),
                phase,
                rest,
            }
        })
        .collect()
}

fn pulses_of(routes: &[Route]) -> Vec<Pulse> {
    routes.iter().flat_map(pulses_on).collect()
}

fn keyframe_of(stop: &Stop) -> String {
    let transform = transform_of(stop.x, stop.y, stop.angle);
    format!("{{\"offset\":{},\"transform\":\"{transform}\"}}", stop.at)
}

fn direction_of(is_reversed: bool) -> &'static str {
    if is_reversed {
        return "reverse";
    }
    "normal"
}

fn head_of(is_reversed: bool) -> &'static str {
    if is_reversed {
        return HEAD_LEFT;
    }
    HEAD_RIGHT
}

/// One pulse travels its whole route at a steady speed, by a transform
/// alone, and starts over.
fn travel_of(element: &Element, pulse: &Pulse) -> Option<JsValue> {
    let route = &pulse.route;
    let seconds = route.length / SPEED_PX;
    let duration = seconds * 1000.0;
    let frames: Vec<String> = route.stops.iter().map(keyframe_of).collect();
    let frames = frames.join(",");
    let frames = format!("[{frames}]");
    let direction = direction_of(route.is_reversed);
    let options = format!(
        "{{\"duration\":{duration},\"iterationStart\":{},\"direction\":\"{direction}\"}}",
        pulse.phase
    );
    animate(element, &frames, &options, true)
}

fn travels_of(group: &Element, pulses: &[Pulse]) -> Vec<JsValue> {
    let Ok(elements) = group.query_selector_all("[data-pulse]") else {
        return Vec::new();
    };
    let mut travels = Vec::new();
    for (index, pulse) in pulses.iter().enumerate() {
        let Ok(index) = u32::try_from(index) else {
            break;
        };
        let node = elements.item(index);
        let element = node.and_then(|node| node.dyn_into::<Element>().ok());
        let Some(element) = element else {
            continue;
        };
        if let Some(travel) = travel_of(&element, pulse) {
            travels.push(travel);
        }
    }
    travels
}

/// A pulse at rest on its route, its head facing the way it travels.
fn pulse_view_of(pulse: Pulse) -> impl IntoView {
    let style = format!("transform:{}", pulse.rest);
    let class = cn(&[PULSE, head_of(pulse.route.is_reversed)]);
    view! { <span data-pulse="" style=style class=class /> }
}

/// The routes and their pulses, for one seed. A new seed mounts a new one,
/// which fades in.
#[component]
fn Traces(
    seed: u32,
    #[prop(into)] columns: Signal<f64>,
    #[prop(into)] rows: Signal<f64>,
    cell: f64,
) -> impl IntoView {
    let group = NodeRef::<Div>::new();
    let should_reduce_motion = use_prefers_reduced_motion();
    let routes = Memo::new(move |_| routes_of(seed, columns.get(), rows.get(), cell));
    let pulses = Memo::new(move |_| routes.with(|routes| pulses_of(routes)));
    let loops = use_loops(group);
    // Effects run after mount, and never on the server.
    Effect::new(move |has_faded: Option<bool>| {
        let Some(element) = group.get() else {
            return false;
        };
        let is_first = has_faded != Some(true);
        if is_first {
            let _ = animate(&element, FADE_IN, FADE_IN_OPTIONS, false);
        }
        true
    });
    Effect::new(move |_| {
        let reduce = should_reduce_motion.get();
        let current = pulses.get();
        let Some(element) = group.get() else {
            return;
        };
        if reduce {
            loops.replace(Vec::new());
            return;
        }
        let travels = travels_of(&element, &current);
        loops.replace(travels);
    });
    let width = move || {
        let drawn = columns.get() + 2.0;
        drawn * cell
    };
    let height = move || {
        let drawn = rows.get() + 1.0;
        drawn * cell
    };
    let paths = move || {
        routes
            .get()
            .into_iter()
            .map(|route| view! { <path d=route.path /> })
            .collect_view()
    };
    let spots = move || pulses.get().into_iter().map(pulse_view_of).collect_view();
    view! {
        <div node_ref=group class="absolute inset-0">
            <svg
                aria-hidden="true"
                width=width
                height=height
                fill="none"
                stroke="currentColor"
                stroke-width=1
                class="text-border absolute top-0 left-0"
            >
                {paths}
            </svg>
            {spots}
        </div>
    }
}

/// Faint routes with rounded corners, drawn from a seed in the border
/// colour, and pulses of the hue that travel along them. A pulse is moved
/// by a transform alone, so nothing is repainted while it travels. It
/// fills its parent, which must be positioned. Under reduced motion the
/// pulses rest on their routes.
#[component]
fn SignalLines(
    #[prop(into, optional)] class: MaybeProp<String>,
    /// Any colour token, such as `var(--primary)` or `var(--series-2)`.
    /// The pulses wear it.
    #[prop(into, default = Signal::stored(DEFAULT_HUE.to_string()))]
    hue: Signal<String>,
    /// The same seed always draws the same routes.
    #[prop(into, default = Signal::stored(1))]
    seed: Signal<u32>,
    /// The side of a cell of the grid the routes follow, in pixels.
    #[prop(default = DEFAULT_CELL)]
    size: f64,
) -> impl IntoView {
    let host = NodeRef::<Div>::new();
    let cell = MIN_CELL.max(size);
    let cells = use_cells(host, Signal::stored(cell));
    let columns = Memo::new(move |_| cells.get().columns);
    let rows = Memo::new(move |_| cells.get().rows);
    let has_cells = Memo::new(move |_| {
        let has_columns = columns.get() > 0.0;
        let has_rows = rows.get() > 0.0;
        has_columns && has_rows
    });
    // A new seed, or the first measure, mounts new traces.
    let traces = move || {
        let shows = has_cells.get();
        let current_seed = seed.get();
        shows.then(|| view! { <Traces seed=current_seed columns=columns rows=rows cell=cell /> })
    };
    let host_class = move || {
        let caller_class = class.get().unwrap_or_default();
        cn(&[HOST_CLASS, &caller_class])
    };
    let host_style = move || format!("color:{}", hue.get());
    view! {
        <div node_ref=host aria-hidden="true" style=host_style class=host_class>
            {traces}
        </div>
    }
}

/// Routes drawn from a seed behind a band, with pulses that travel along
/// them, and a button that draws new routes.
#[component]
pub fn Background10() -> impl IntoView {
    let seed = RwSignal::new(1_u32);
    view! {
        <DemoBand
            title="Signals that travel along quiet routes"
            background=move || view! { <SignalLines seed=seed /> }
        >
            <Button on_click=move |_| seed.update(|current| *current += 1)>"Draw new routes"</Button>
        </DemoBand>
    }
}
