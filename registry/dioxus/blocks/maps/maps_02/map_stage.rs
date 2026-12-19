use std::sync::atomic::{AtomicU64, Ordering};

use dioxus::document::Eval;
use dioxus::prelude::*;
use ndekoui_dioxus::cn;
use ndekoui_dioxus::use_prefers_reduced_motion;

use crate::components::core::dotted_map::DottedMap;
use crate::components::core::motion_number::MotionNumber;
use crate::components::lib::agent_run::series_color_of;
use crate::components::lib::demonstration::pressed_quiet_of;

use super::data::{
    REGION_COUNT, REGIONS, ROUTES, Region, RegionId, Route, agent_of, index_of, region_of,
    route_between, touches_region,
};
use super::projection::{
    MapPoint, Share, VIEW_WIDTH, arc_path_of, bend_of, point_of, share_of, view_box,
};
use super::session::{FLIGHT_MS, Flight, marker_press_of, pinned_line_of};

/// The first half of a parabola, as an easing: fast away from the chord,
/// slow at the top.
const RISE: &str = "cubic-bezier(0.3333, 0.6667, 0.6667, 1)";

/// The second half: slow from the top, fast back onto the chord.
const FALL: &str = "cubic-bezier(0.3333, 0, 0.6667, 0.3333)";

/// A marker this close to the top of the map opens its bubble below,
/// inside the map.
const NEAR_TOP: f64 = 0.35;

const DOT_SCALE_MIN: f64 = 0.75;

const DOT_SCALE_MAX: f64 = 1.35;

const DOT_SCALE_PER_RUN: f64 = 0.035;

const ROUTE_LINE: &str =
    "fill-none stroke-[1.25px] transition-[stroke] duration-200 [vector-effect:non-scaling-stroke]";

const MARKER: &str = "group/marker absolute size-6 -translate-x-1/2 -translate-y-1/2 cursor-pointer rounded-full outline-none transition-[scale,background-color] duration-150 ease-(--ease-out-strong) active:scale-[0.97] hover:z-10 focus-visible:z-10 data-[pinned=true]:z-10 focus-visible:ring-ring focus-visible:ring-offset-background focus-visible:ring-2 focus-visible:ring-offset-2";

const DOT: &str = "bg-primary size-3 rounded-full transition-[scale,box-shadow] duration-300 ease-(--ease-out-strong)";

const LANDING_RING: &str = "ring-primary/60 absolute size-3 scale-[2.6] rounded-full opacity-0 ring-1 transition-[scale,opacity] duration-700 ease-(--ease-out-strong) starting:scale-100 starting:opacity-100";

const BUBBLE: &str = "surface-raised pointer-events-none absolute left-1/2 z-10 w-max max-w-48 rounded-lg px-2 py-1 text-start text-xs leading-4 opacity-0 transition-opacity duration-100 group-hover/marker:opacity-100 group-focus-visible/marker:opacity-100 group-data-[pinned=true]/marker:opacity-100";

const PLAY: &str = "play";

const PAUSE: &str = "pause";

const CANCEL: &str = "cancel";

/// The slots of `FLY` that Rust fills.
const MARK_SLOT: &str = "__MARK__";

const SPANS_SLOT: &str = "__SPANS__";

const VIEW_WIDTH_SLOT: &str = "__VIEW_WIDTH__";

const DURATION_SLOT: &str = "__DURATION__";

const RISE_SLOT: &str = "__RISE__";

const FALL_SLOT: &str = "__FALL__";

/// Flies one light once its element is in the page. A quadratic curve is
/// the straight line between its ends plus a parabola away from it: the
/// light travels the line on one element and the parabola on the one
/// inside it, both on transform, scaled from map units to the overlay's
/// pixels. Then it pauses, plays or cancels them on each message. A
/// finished light is never paused: playing it again would send it back to
/// its start.
const FLY: &str = r#"
await new Promise((resolve) => requestAnimationFrame(resolve));
const travel = document.querySelector('[data-ndekoui-flight="__MARK__"]');
const bend = travel ? travel.firstElementChild : null;
const overlay = travel ? travel.closest("[data-map-overlay]") : null;
const animations = [];
if (travel && bend && overlay) {
  const [spanX, spanY, bendX, bendY] = __SPANS__;
  const scale = overlay.clientWidth / __VIEW_WIDTH__;
  const timing = { duration: __DURATION__, fill: "forwards" };
  const travelFrames = [
    { translate: "0px 0px", opacity: 0 },
    { opacity: 1, offset: 0.12 },
    { opacity: 1, offset: 0.86 },
    { translate: `${spanX * scale}px ${spanY * scale}px`, opacity: 0 },
  ];
  const liftFrames = [
    { translate: "0px 0px", easing: __RISE__ },
    { translate: `${bendX * scale}px ${bendY * scale}px`, offset: 0.5, easing: __FALL__ },
    { translate: "0px 0px" },
  ];
  animations.push(travel.animate(travelFrames, timing));
  animations.push(bend.animate(liftFrames, timing));
}
while (true) {
  const message = await dioxus.recv();
  if (message === "cancel") {
    for (const animation of animations) {
      animation.cancel();
    }
    break;
  }
  for (const animation of animations) {
    const isRunning = animation.playState === "running";
    const isPaused = animation.playState === "paused";
    if (message === "pause" && isRunning) {
      animation.pause();
    }
    if (message === "play" && isPaused) {
      animation.play();
    }
  }
}
"#;

/// The number of the next light.
static NEXT_LIGHT: AtomicU64 = AtomicU64::new(0);

fn place_of(id: RegionId) -> MapPoint {
    let region = region_of(id);
    point_of(region.latitude, region.longitude)
}

fn share_of_region(id: RegionId) -> Share {
    let point = place_of(id);
    share_of(point)
}

fn percent_of(share: f64) -> String {
    let percent = share * 100.0;
    format!("{percent}%")
}

fn anchor_style_of(share: Share) -> String {
    let left = percent_of(share.left);
    let top = percent_of(share.top);
    format!("left:{left};top:{top}")
}

fn clamp(value: f64, min: f64, max: f64) -> f64 {
    let at_least = value.max(min);
    at_least.min(max)
}

/// A busier region draws a larger dot.
fn dot_style_of(runs: i32) -> String {
    let grown = f64::from(runs) * DOT_SCALE_PER_RUN;
    let raw = DOT_SCALE_MIN + grown;
    let scale = clamp(raw, DOT_SCALE_MIN, DOT_SCALE_MAX);
    format!("scale:{scale}")
}

fn dot_ring_of(is_pinned: bool) -> &'static str {
    if is_pinned {
        return "ring-primary/25 ring-4";
    }
    "ring-card ring-2"
}

fn route_tone_of(is_lit: bool) -> &'static str {
    if is_lit {
        return "stroke-primary/70";
    }
    "stroke-foreground/20"
}

fn bubble_place_of(is_near_top: bool) -> &'static str {
    if is_near_top {
        return "top-full mt-1";
    }
    "bottom-full mb-1"
}

/// The bubble slides from its left edge to its right edge as its marker
/// crosses the map, so it never leaves it.
fn bubble_shift_of(share: Share) -> String {
    let percent = share.left * 100.0;
    format!("transform:translateX(-{percent}%)")
}

fn runs_now_word_of(count: i32) -> &'static str {
    if count == 1 {
        return "run now";
    }
    "runs now"
}

fn route_path_of(route: &Route) -> String {
    let from = place_of(route.from);
    let to = place_of(route.to);
    arc_path_of(from, to)
}

fn route_class_of(route: &Route, selected_id: Option<RegionId>) -> String {
    let is_lit = touches_region(route, selected_id);
    cn(&[ROUTE_LINE, route_tone_of(is_lit)])
}

fn runs_in(runs: &[i32; REGION_COUNT], id: RegionId) -> i32 {
    let index = index_of(id);
    runs[index]
}

fn landing_in(
    landings: &[Option<&'static str>; REGION_COUNT],
    id: RegionId,
) -> Option<&'static str> {
    let index = index_of(id);
    landings[index]
}

fn is_marker_pressed(pressed: Option<&'static str>, id: RegionId) -> bool {
    let press = marker_press_of(id);
    pressed == Some(press)
}

/// The bend of the route a flight follows, whichever way it travels it, so
/// the light stays on the drawn line.
fn route_bend_of(flight: &Flight) -> MapPoint {
    let route = route_between(flight.from, flight.to);
    let mut from_id = flight.from;
    let mut to_id = flight.to;
    if let Some(route) = route {
        from_id = route.from;
        to_id = route.to;
    }
    let from = place_of(from_id);
    let to = place_of(to_id);
    bend_of(from, to)
}

/// The line a flight crosses and the top of its parabola, in map units, as
/// the JavaScript array `[spanX, spanY, bendX, bendY]`.
fn spans_of(flight: &Flight) -> String {
    let from = place_of(flight.from);
    let to = place_of(flight.to);
    let bend = route_bend_of(flight);
    let span_x = to.x - from.x;
    let span_y = to.y - from.y;
    let bend_x = bend.x;
    let bend_y = bend.y;
    format!("[{span_x},{span_y},{bend_x},{bend_y}]")
}

fn fly(number: u64, flight: &Flight) -> Eval {
    let mark = number.to_string();
    let spans = spans_of(flight);
    let view_width = VIEW_WIDTH.to_string();
    let duration = FLIGHT_MS.to_string();
    let rise = format!("{RISE:?}");
    let fall = format!("{FALL:?}");
    let source = FLY.replace(MARK_SLOT, &mark);
    let source = source.replace(SPANS_SLOT, &spans);
    let source = source.replace(VIEW_WIDTH_SLOT, &view_width);
    let source = source.replace(DURATION_SLOT, &duration);
    let source = source.replace(RISE_SLOT, &rise);
    let source = source.replace(FALL_SLOT, &fall);
    document::eval(&source)
}

fn message_of(is_active: bool) -> &'static str {
    if is_active {
        return PLAY;
    }
    PAUSE
}

/// Tells the running script `message`, if one runs.
fn send(script: CopyValue<Option<Eval>>, message: &str) {
    let running = script.try_peek();
    let Ok(running) = running else {
        return;
    };
    let Some(running) = *running else {
        return;
    };
    let _ = running.send(message);
}

/// Cancels the light and lets go of its script, if one runs.
fn stop(mut script: CopyValue<Option<Eval>>) {
    send(script, CANCEL);
    let taken = script.try_write();
    let Ok(mut taken) = taken else {
        return;
    };
    *taken = None;
}

/// The value of the light's mark. It comes once the light has mounted.
fn mark_of(number: u64, has_mounted: bool) -> Option<String> {
    if !has_mounted {
        return None;
    }
    let value = number.to_string();
    Some(value)
}

#[component]
fn RouteLayer(selected_id: Option<RegionId>) -> Element {
    rsx! {
        svg {
            "viewBox": view_box(),
            "aria-hidden": "true",
            class: "pointer-events-none absolute inset-0 size-full overflow-visible",
            for route in ROUTES.iter() {
                path {
                    key: "{route.id}",
                    "d": route_path_of(route),
                    class: route_class_of(route, selected_id),
                }
            }
        }
    }
}

/// One light, once: it leaves when its run departs and fades as the run
/// lands. While `is_active` is false, off screen and in a hidden tab, the
/// light waits where it is, as the session does.
#[component]
fn FlightLight(flight: Flight, is_active: bool) -> Element {
    let number = use_hook(|| NEXT_LIGHT.fetch_add(1, Ordering::Relaxed));
    let mut is_mounted = use_signal(|| false);
    let script = use_hook(|| CopyValue::new(None::<Eval>));
    let mut latest = use_hook(|| CopyValue::new(is_active));
    latest.set(is_active);
    use_effect(move || {
        let has_mounted = is_mounted();
        stop(script);
        if !has_mounted {
            return;
        }
        let started = fly(number, &flight);
        let active = *latest.peek();
        let _ = started.send(message_of(active));
        let mut kept = script;
        kept.set(Some(started));
    });
    use_effect(use_reactive!(|is_active| {
        send(script, message_of(is_active));
    }));
    use_drop(move || stop(script));
    let start = share_of_region(flight.from);
    let agent = agent_of(flight.agent_id);
    let color = series_color_of(agent.series);
    let dot_style = format!("background-color:{color}");
    let mark = mark_of(number, is_mounted());
    rsx! {
        span {
            "aria-hidden": "true",
            style: anchor_style_of(start),
            class: "pointer-events-none absolute size-0",
            span {
                "data-ndekoui-flight": mark,
                onmounted: move |_| is_mounted.set(true),
                class: "absolute opacity-0",
                span { class: "absolute",
                    span {
                        style: dot_style,
                        class: "ring-card absolute -top-1 -left-1 size-2 rounded-full ring-2",
                    }
                }
            }
        }
    }
}

#[component]
fn RegionMarker(
    region: Region,
    runs: i32,
    is_pinned: bool,
    is_pressed: bool,
    /// The flight that landed here last: a ring answers each new one.
    landing_id: Option<&'static str>,
    on_toggle: EventHandler<RegionId>,
) -> Element {
    let should_reduce_motion = use_prefers_reduced_motion();
    let share = share_of_region(region.id);
    let is_near_top = share.top < NEAR_TOP;
    let shows_ring = !should_reduce_motion();
    // A new landing draws a new ring, as React's key does; the same one
    // keeps it.
    let ring = landing_id.filter(|_| shows_ring);
    let label = pinned_line_of(region.id, runs);
    let marker_class = cn(&[MARKER, pressed_quiet_of(is_pressed)]);
    let dot_class = cn(&[DOT, dot_ring_of(is_pinned)]);
    let bubble_class = cn(&[BUBBLE, bubble_place_of(is_near_top)]);
    let count = f64::from(runs);
    rsx! {
        span { style: anchor_style_of(share), class: "absolute size-0",
            button {
                r#type: "button",
                aria_pressed: "{is_pinned}",
                aria_label: label,
                "data-pinned": "{is_pinned}",
                onclick: move |_| on_toggle.call(region.id),
                class: marker_class,
                span {
                    "aria-hidden": "true",
                    class: "absolute inset-0 flex items-center justify-center",
                    for id in ring {
                        span { key: "{id}", class: LANDING_RING }
                    }
                    span { style: dot_style_of(runs), class: dot_class }
                }
                span {
                    "aria-hidden": "true",
                    style: bubble_shift_of(share),
                    class: bubble_class,
                    span { class: "block font-medium", "{region.name}, {region.place}" }
                    span { class: "text-muted-foreground flex items-baseline gap-1",
                        MotionNumber { value: count }
                        "{runs_now_word_of(runs)}"
                    }
                }
            }
        }
    }
}

/// The dotted map with an overlay drawn in its own units: routes as curves,
/// a light along a route for each run handed off, and a button on each
/// region. Under reduced motion the routes stay drawn and still, and no
/// light travels.
#[component]
pub fn MapStage(
    runs: [i32; REGION_COUNT],
    flights: Vec<Flight>,
    landings: [Option<&'static str>; REGION_COUNT],
    selected_id: Option<RegionId>,
    /// The marker a demonstration presses, shown held down.
    pressed: Option<&'static str>,
    is_active: bool,
    on_toggle: EventHandler<RegionId>,
    on_clear: EventHandler<()>,
) -> Element {
    let should_reduce_motion = use_prefers_reduced_motion();
    let shows_flights = !should_reduce_motion();
    let clear_on_escape = move |event: KeyboardEvent| {
        let is_escape = event.key() == Key::Escape;
        let has_pinned = selected_id.is_some();
        let should_clear = is_escape && has_pinned;
        if should_clear {
            on_clear.call(());
        }
    };
    rsx! {
        div { class: "relative",
            DottedMap {
                label: "World map of live runs",
                dot_class: "text-foreground/15",
            }
            div {
                "data-map-overlay": "true",
                onkeydown: clear_on_escape,
                class: "absolute inset-0",
                RouteLayer { selected_id }
                if shows_flights {
                    for flight in flights {
                        FlightLight { key: "{flight.id}", flight, is_active }
                    }
                }
                for region in REGIONS {
                    RegionMarker {
                        key: "{region.name}",
                        region,
                        runs: runs_in(&runs, region.id),
                        is_pinned: selected_id == Some(region.id),
                        is_pressed: is_marker_pressed(pressed, region.id),
                        landing_id: landing_in(&landings, region.id),
                        on_toggle,
                    }
                }
            }
        }
    }
}
