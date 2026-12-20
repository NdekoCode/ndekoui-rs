use std::f64::consts::{FRAC_1_SQRT_2, FRAC_PI_4};

use dioxus::prelude::*;
use ndekoui_dioxus::motion::use_measured_size;
use ndekoui_dioxus::{cn, use_prefers_reduced_motion};

use self::parts::demo_band::DemoBand;
use self::parts::hue::DEFAULT_HUE;
use self::parts::loops::{loops_js, use_scene};
use self::parts::math::{Point, towards};
use self::parts::seeded::{random_of, seed_of};
use self::parts::use_cells::cells_of;
use crate::components::button::Button;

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

/// Where a script takes the mark of its element.
const MARK_SLOT: &str = "__MARK__";

/// Fades the traces in, once, as they mount.
const FADE_IN: &str = r#"
await new Promise(requestAnimationFrame);
const group = document.querySelector(`[data-ndekoui-scene="__MARK__"]`);
group?.animate([{ opacity: 0 }, { opacity: 1 }], { duration: 500, easing: "ease-out" });
"#;

/// Each pulse travels its whole route at a steady speed, by a transform
/// alone, and starts over, while the traces show.
const TRAVEL_BODY: &str = r#"(host) => {
__HELPERS__
const pulses = __PULSES__;
const elements = host.querySelectorAll("[data-pulse]");
const travels = [];
elements.forEach((element, index) => {
  const pulse = pulses[index];
  if (pulse) {
    travels.push(element.animate(pulse.frames, pulse.timing));
  }
});
return runWhileShowing(host, travels);
}"#;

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

/// One pulse's keyframes and timing, as the travel script reads them.
fn pulse_script_of(pulse: &Pulse) -> String {
    let route = &pulse.route;
    let seconds = route.length / SPEED_PX;
    let duration = seconds * 1000.0;
    let frames: Vec<String> = route.stops.iter().map(keyframe_of).collect();
    let frames = frames.join(",");
    let direction = direction_of(route.is_reversed);
    let phase = pulse.phase;
    let timing = format!(
        "{{\"duration\":{duration},\"iterations\":Infinity,\"iterationStart\":{phase},\"direction\":\"{direction}\"}}"
    );
    format!("{{\"frames\":[{frames}],\"timing\":{timing}}}")
}

/// The travel script of the pulses, or none under reduced motion.
fn travel_body_of(pulses: &[Pulse], should_reduce_motion: bool) -> Option<String> {
    if should_reduce_motion {
        return None;
    }
    let scripts: Vec<String> = pulses.iter().map(pulse_script_of).collect();
    let scripts = scripts.join(",");
    let scripts = format!("[{scripts}]");
    let helpers = loops_js();
    let body = TRAVEL_BODY.replace("__HELPERS__", &helpers);
    let body = body.replace("__PULSES__", &scripts);
    Some(body)
}

/// The routes and their pulses, for one seed. A new seed mounts a new one,
/// which fades in.
#[component]
fn Traces(seed: u32, columns: f64, rows: f64, cell: f64) -> Element {
    let should_reduce_motion = use_prefers_reduced_motion();
    let routes = routes_of(seed, columns, rows, cell);
    let pulses = pulses_of(&routes);
    let body = travel_body_of(&pulses, should_reduce_motion());
    let scene = use_scene(body);
    // Effects run after mount, and never on the server.
    use_effect(move || {
        let Some(mark) = scene.mark() else {
            return;
        };
        let script = FADE_IN.replace(MARK_SLOT, &mark);
        // The fade needs no answer: it runs on its own.
        let _ = document::eval(&script);
    });
    let columns_drawn = columns + 2.0;
    let rows_drawn = rows + 1.0;
    let width = columns_drawn * cell;
    let height = rows_drawn * cell;
    rsx! {
        div {
            class: "absolute inset-0",
            "data-ndekoui-scene": scene.mark(),
            onmounted: move |event| scene.on_mounted(event),
            svg {
                "aria-hidden": "true",
                "width": "{width}",
                "height": "{height}",
                "fill": "none",
                "stroke": "currentColor",
                "stroke-width": "1",
                class: "text-border absolute top-0 left-0",
                for route in routes {
                    path { key: "{route.id}", "d": route.path }
                }
            }
            for pulse in pulses {
                span {
                    key: "{pulse.id}",
                    "data-pulse": "",
                    style: "transform:{pulse.rest}",
                    class: cn(&[PULSE, head_of(pulse.route.is_reversed)]),
                }
            }
        }
    }
}

/// Faint routes with rounded corners, drawn from a seed in the border
/// colour, and pulses of the hue that travel along them. A pulse is moved
/// by a transform alone, so nothing is repainted while it travels. It
/// fills its parent, which must be positioned. Under reduced motion the
/// pulses rest on their routes.
#[component]
fn SignalLines(
    #[props(into)] class: Option<String>,
    /// Any colour token, such as `var(--primary)` or `var(--series-2)`.
    /// The pulses wear it.
    #[props(into, default = DEFAULT_HUE.to_string())]
    hue: String,
    /// The same seed always draws the same routes.
    #[props(default = 1)]
    seed: u32,
    /// The side of a cell of the grid the routes follow, in pixels.
    #[props(default = DEFAULT_CELL)]
    size: f64,
) -> Element {
    let host = use_measured_size();
    let cell = MIN_CELL.max(size);
    let cells = cells_of(host.size(), cell);
    let has_columns = cells.columns > 0.0;
    let has_rows = cells.rows > 0.0;
    let has_cells = has_columns && has_rows;
    let caller_class = class.unwrap_or_default();
    let host_class = cn(&[HOST_CLASS, &caller_class]);
    rsx! {
        div {
            aria_hidden: "true",
            style: "color:{hue}",
            class: host_class,
            onresize: move |event| host.measure(event),
            if has_cells {
                Traces {
                    key: "{seed}",
                    seed,
                    columns: cells.columns,
                    rows: cells.rows,
                    cell,
                }
            }
        }
    }
}

/// Routes drawn from a seed behind a band, with pulses that travel along
/// them, and a button that draws new routes.
#[component]
pub fn Background10() -> Element {
    let mut seed = use_signal(|| 1_u32);
    let current = seed();
    rsx! {
        DemoBand {
            title: "Signals that travel along quiet routes",
            background: rsx! {
                SignalLines { seed: current }
            },
            Button { onclick: move |_| seed += 1, "Draw new routes" }
        }
    }
}

/// The parts this component shares with others of its category.
pub mod parts;
