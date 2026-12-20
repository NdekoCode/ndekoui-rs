use leptos::ev;
use leptos::html::Span;
use leptos::prelude::*;
use leptos::wasm_bindgen::{JsCast, JsValue};
use leptos::web_sys::Element;
use leptos::web_sys::js_sys::{Function, JSON, Reflect};
use ndekoui_leptos::cn;
use ndekoui_leptos::use_prefers_reduced_motion;

use crate::components::core::dotted_map::DottedMap;
use crate::components::core::motion_number::MotionNumber;
use crate::components::lib::agent_run::series_color_of;
use crate::components::lib::demonstration::pressed_quiet_of;

use super::data::{
    REGION_COUNT, REGIONS, ROUTES, Region, RegionId, agent_of, index_of, region_of, route_between,
    touches_region,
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

/// The keyframes of a light, as the JSON arrays `element.animate` takes.
struct Motion {
    travel: String,
    bend: String,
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

/// A quadratic curve is the straight line between its ends plus a parabola
/// away from it. The light travels the line on one element and the
/// parabola on the one inside it, both on transform.
fn motion_of(flight: &Flight, scale: f64) -> Motion {
    let from = place_of(flight.from);
    let to = place_of(flight.to);
    let bend = route_bend_of(flight);
    let span_x = to.x - from.x;
    let span_y = to.y - from.y;
    let dx = span_x * scale;
    let dy = span_y * scale;
    let top_x = bend.x * scale;
    let top_y = bend.y * scale;
    let travel = format!(
        r#"[{{"translate":"0px 0px","opacity":0}},{{"opacity":1,"offset":0.12}},{{"opacity":1,"offset":0.86}},{{"translate":"{dx}px {dy}px","opacity":0}}]"#
    );
    let lift = format!(
        r#"[{{"translate":"0px 0px","easing":"{RISE}"}},{{"translate":"{top_x}px {top_y}px","offset":0.5,"easing":"{FALL}"}},{{"translate":"0px 0px"}}]"#
    );
    Motion { travel, bend: lift }
}

fn timing_of() -> String {
    format!(r#"{{"duration":{FLIGHT_MS},"fill":"forwards"}}"#)
}

/// The method `name` of `object`, when it has one.
fn method_of(object: &JsValue, name: &str) -> Option<Function> {
    let key = JsValue::from_str(name);
    let found = Reflect::get(object, &key).ok()?;
    found.dyn_into::<Function>().ok()
}

/// `element.animate(keyframes, options)`, both written as JSON. It is
/// `None` when the page refuses it.
fn animate(element: &Element, keyframes: &str, options: &str) -> Option<JsValue> {
    let keyframes = JSON::parse(keyframes).ok()?;
    let options = JSON::parse(options).ok()?;
    let animate = method_of(element, "animate")?;
    animate.call2(element, &keyframes, &options).ok()
}

fn call(animation: &JsValue, name: &str) {
    let Some(method) = method_of(animation, name) else {
        return;
    };
    let _ = method.call0(animation);
}

fn play_state_of(animation: &JsValue) -> String {
    let key = JsValue::from_str("playState");
    let found = Reflect::get(animation, &key).ok();
    let state = found.and_then(|found| found.as_string());
    state.unwrap_or_default()
}

/// Pauses the running animations while the map is not active and resumes
/// the paused ones once it is. A finished light is never paused: playing
/// it again would send it back to its start.
fn follow_activity(animations: &[JsValue], is_active: bool) {
    for animation in animations {
        let play_state = play_state_of(animation);
        let is_running = play_state == "running";
        let is_paused = play_state == "paused";
        let should_pause = !is_active && is_running;
        let should_resume = is_active && is_paused;
        if should_pause {
            call(animation, PAUSE);
        }
        if should_resume {
            call(animation, PLAY);
        }
    }
}

/// The width of the overlay that holds `element`, in pixels.
fn overlay_width_of(element: &Element) -> Option<f64> {
    let found = element.closest("[data-map-overlay]");
    let found = found.ok()?;
    let overlay = found?;
    let width = overlay.client_width();
    Some(f64::from(width))
}

#[component]
fn RouteLayer(#[prop(into)] selected_id: Signal<Option<RegionId>>) -> impl IntoView {
    let routes = ROUTES
        .iter()
        .map(|route| {
            let route = *route;
            let from = place_of(route.from);
            let to = place_of(route.to);
            let path = arc_path_of(from, to);
            let class = move || {
                let is_lit = touches_region(&route, selected_id.get());
                cn(&[ROUTE_LINE, route_tone_of(is_lit)])
            };
            view! { <path d=path class=class></path> }
        })
        .collect_view();
    view! {
        <svg
            viewBox=view_box()
            aria-hidden="true"
            class="pointer-events-none absolute inset-0 size-full overflow-visible"
        >
            {routes}
        </svg>
    }
}

/// One light, once: it leaves when its run departs and fades as the run
/// lands. While `is_active` is false, off screen and in a hidden tab, the
/// light waits where it is, as the session does.
#[component]
fn FlightLight(flight: Flight, #[prop(into)] is_active: Signal<bool>) -> impl IntoView {
    let travel_ref = NodeRef::<Span>::new();
    let bend_ref = NodeRef::<Span>::new();
    let animations = StoredValue::new_local(Vec::<JsValue>::new());
    let start = share_of_region(flight.from);
    let agent = agent_of(flight.agent_id);
    let color = series_color_of(agent.series);
    let dot_style = format!("background-color:{color}");
    // Effects run after mount, and never on the server.
    Effect::new(move |_| {
        let travel = travel_ref.get();
        let bend = bend_ref.get();
        let (Some(travel), Some(bend)) = (travel, bend) else {
            return;
        };
        let is_made = animations.with_value(|made| !made.is_empty());
        if is_made {
            return;
        }
        let Some(width) = overlay_width_of(&travel) else {
            return;
        };
        let scale = width / VIEW_WIDTH;
        let motion = motion_of(&flight, scale);
        let timing = timing_of();
        let moving = animate(&travel, &motion.travel, &timing);
        let bending = animate(&bend, &motion.bend, &timing);
        let mut made = Vec::new();
        made.extend(moving);
        made.extend(bending);
        let is_active_now = is_active.get_untracked();
        follow_activity(&made, is_active_now);
        animations.set_value(made);
    });
    Effect::new(move |_| {
        let active = is_active.get();
        animations.with_value(|made| follow_activity(made, active));
    });
    on_cleanup(move || {
        animations.try_with_value(|made| {
            for animation in made {
                call(animation, CANCEL);
            }
        });
    });
    view! {
        <span
            aria-hidden="true"
            style=anchor_style_of(start)
            class="pointer-events-none absolute size-0"
        >
            <span node_ref=travel_ref class="absolute opacity-0">
                <span node_ref=bend_ref class="absolute">
                    <span
                        style=dot_style
                        class="ring-card absolute -top-1 -left-1 size-2 rounded-full ring-2"
                    ></span>
                </span>
            </span>
        </span>
    }
}

#[component]
fn RegionMarker(
    region: Region,
    #[prop(into)] runs: Signal<i32>,
    #[prop(into)] is_pinned: Signal<bool>,
    #[prop(into)] is_pressed: Signal<bool>,
    /// The flight that landed here last: a ring answers each new one.
    #[prop(into)]
    landing_id: Signal<Option<&'static str>>,
    on_toggle: Callback<RegionId>,
) -> impl IntoView {
    let should_reduce_motion = use_prefers_reduced_motion();
    let share = share_of_region(region.id);
    let is_near_top = share.top < NEAR_TOP;
    // A new landing draws a new ring, as React's key does; the same one
    // keeps it.
    let ring_ids = move || {
        let landed = landing_id.get();
        let is_still = should_reduce_motion.get();
        landed.filter(|_| !is_still)
    };
    let pinned = move || is_pinned.get().to_string();
    let label = move || pinned_line_of(region.id, runs.get());
    let marker_class = move || cn(&[MARKER, pressed_quiet_of(is_pressed.get())]);
    let dot_style = move || dot_style_of(runs.get());
    let dot_class = move || cn(&[DOT, dot_ring_of(is_pinned.get())]);
    let bubble_class = cn(&[BUBBLE, bubble_place_of(is_near_top)]);
    let name = region.name;
    let place = region.place;
    let title = format!("{name}, {place}");
    let count = Signal::derive(move || f64::from(runs.get()));
    let runs_word = move || runs_now_word_of(runs.get());
    view! {
        <span style=anchor_style_of(share) class="absolute size-0">
            <button
                type="button"
                aria-pressed=pinned
                aria-label=label
                data-pinned=pinned
                on:click=move |_| on_toggle.run(region.id)
                class=marker_class
            >
                <span aria-hidden="true" class="absolute inset-0 flex items-center justify-center">
                    <For
                        each=ring_ids
                        key=|id| *id
                        children=move |_| view! { <span class=LANDING_RING></span> }
                    />
                    <span style=dot_style class=dot_class></span>
                </span>
                <span aria-hidden="true" style=bubble_shift_of(share) class=bubble_class>
                    <span class="block font-medium">{title}</span>
                    <span class="text-muted-foreground flex items-baseline gap-1">
                        <MotionNumber value=count />
                        {runs_word}
                    </span>
                </span>
            </button>
        </span>
    }
}

/// The dotted map with an overlay drawn in its own units: routes as curves,
/// a light along a route for each run handed off, and a button on each
/// region. Under reduced motion the routes stay drawn and still, and no
/// light travels.
#[component]
pub fn MapStage(
    #[prop(into)] runs: Signal<[i32; REGION_COUNT]>,
    #[prop(into)] flights: Signal<Vec<Flight>>,
    #[prop(into)] landings: Signal<[Option<&'static str>; REGION_COUNT]>,
    #[prop(into)] selected_id: Signal<Option<RegionId>>,
    /// The marker a demonstration presses, shown held down.
    #[prop(into)]
    pressed: Signal<Option<&'static str>>,
    #[prop(into)] is_active: Signal<bool>,
    #[prop(into)] on_toggle: Callback<RegionId>,
    #[prop(into)] on_clear: Callback<()>,
) -> impl IntoView {
    let should_reduce_motion = use_prefers_reduced_motion();
    let clear_on_escape = move |event: ev::KeyboardEvent| {
        let is_escape = event.key() == "Escape";
        let pinned_id = selected_id.get_untracked();
        let has_pinned = pinned_id.is_some();
        let should_clear = is_escape && has_pinned;
        if should_clear {
            on_clear.run(());
        }
    };
    let lights = move || {
        let shows_flights = !should_reduce_motion.get();
        shows_flights.then(|| {
            view! {
                <For each=move || flights.get() key=|flight| flight.id let:flight>
                    <FlightLight flight=flight is_active=is_active />
                </For>
            }
        })
    };
    let markers = REGIONS
        .iter()
        .map(|region| {
            let region = *region;
            let index = index_of(region.id);
            let press = marker_press_of(region.id);
            let region_runs = Signal::derive(move || runs.with(|runs| runs[index]));
            let is_pinned = Signal::derive(move || selected_id.get() == Some(region.id));
            let is_pressed = Signal::derive(move || pressed.get() == Some(press));
            let landing_id = Signal::derive(move || landings.with(|landings| landings[index]));
            view! {
                <RegionMarker
                    region=region
                    runs=region_runs
                    is_pinned=is_pinned
                    is_pressed=is_pressed
                    landing_id=landing_id
                    on_toggle=on_toggle
                />
            }
        })
        .collect_view();
    view! {
        <div class="relative">
            <DottedMap label="World map of live runs" dot_class="text-foreground/15" />
            <div data-map-overlay="true" on:keydown=clear_on_escape class="absolute inset-0">
                <RouteLayer selected_id=selected_id />
                {lights}
                {markers}
            </div>
        </div>
    }
}
