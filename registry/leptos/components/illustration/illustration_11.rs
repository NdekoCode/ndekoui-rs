use std::cell::RefCell;
use std::rc::{Rc, Weak};

use leptos::html::Div;
use leptos::prelude::*;
use leptos::wasm_bindgen::JsCast;
use leptos::web_sys::{HtmlElement, KeyboardEvent, MouseEvent, PointerEvent};
use ndekoui_leptos::{use_id, use_prefers_reduced_motion};

use super::parts::geometry::{degrees_of, radians_of, rounded};
use crate::components::core::globe::{Globe, GlobeArc, GlobeLocation, GlobeMarker};
use crate::components::core::motion_number::MotionNumber;
use crate::components::core::word_roll::WordRoll;
use crate::components::hooks::use_autoplay::{AutoplayOptions, AutoplayStep, use_autoplay};
use crate::components::lib::demonstration::spoken_unless;
use crate::components::ui::live_region::LiveRegion;

struct WheelPlace {
    id: &'static str,
    name: &'static str,
    location: GlobeLocation,
}

/// Where an option of the wheel stands: its `transform` and its opacity.
struct Pose {
    transform: String,
    opacity: f64,
}

/// A point of the sphere of radius one: towards longitude zero, towards
/// longitude 90 east, towards the north pole.
type Direction = [f64; 3];

const ITEM_PX: f64 = 36.0;

/// The wheel is a drum: each item sits this many degrees further round it
/// than the one before.
const STEP_DEG: f64 = 22.0;

const QUARTER_TURN_DEG: f64 = 90.0;

const SMALLEST_SCALE: f64 = 0.72;

/// A press becomes a drag once the pointer has moved this far: under it,
/// it is a tap on a region.
const DRAG_AFTER_PX: f64 = 4.0;

/// Past its first or last region the wheel gives, a third as far as it is
/// pulled.
const GIVE_PAST_END: f64 = 0.35;

/// How far a flick carries the wheel: where it would land after this long
/// at the speed it was let go.
const MOMENTUM_MS: f64 = 260.0;

const HELD_STILL_MS: f64 = 80.0;

const GLIDE_EASE_MS: f64 = 130.0;

/// A frame that comes late, after a hidden tab, turns the wheel no further
/// than this long would.
const MAX_STEP_MS: f64 = 50.0;

const SETTLED_WITHIN: f64 = 0.002;

const MAX_ECHOES: usize = 16;

const EARTH_RADIUS_KM: f64 = 6371.0;

/// A round trip over fibre covers about a hundred kilometres each way per
/// millisecond, after a fixed cost at both ends.
const FIXED_LATENCY_MS: f64 = 8.0;

const KM_PER_ROUND_TRIP_MS: f64 = 50.0;

/// How far to the side of the route the globe looks from. Seen from
/// straight above the middle of the route, its arc lies edge on and reads
/// as a straight line.
const VIEW_ASIDE_DEG: f64 = 20.0;

const OPTION_SELECTOR: &str = "[role=\"option\"]";

const WHEEL_CLASS: &str = "bg-foreground/[0.03] focus-visible:ring-ring focus-visible:ring-offset-background relative h-44 w-full max-w-56 shrink-0 cursor-grab touch-none overflow-hidden rounded-xl outline-none select-none focus-visible:ring-2 focus-visible:ring-offset-2 active:cursor-grabbing @md:w-44";

const BAND_CLASS: &str =
    "bg-foreground/[0.06] absolute inset-x-2 top-1/2 h-9 -translate-y-1/2 rounded-lg";

const OPTION_CLASS: &str = "text-muted-foreground aria-selected:text-foreground absolute inset-x-0 top-1/2 -mt-[18px] flex h-9 cursor-pointer items-center justify-center text-[15px] font-medium transition-colors duration-150";

/// `Math.round`: a half goes up, toward positive infinity, where Rust's
/// `round` goes away from zero.
fn js_round(value: f64) -> f64 {
    let lifted = value + 0.5;
    lifted.floor()
}

fn drum_radius_px() -> f64 {
    let step = radians_of(STEP_DEG);
    let reach = step.sin();
    ITEM_PX / reach
}

fn pose_of(offset: f64) -> Pose {
    let angle = offset * STEP_DEG;
    let is_behind = angle.abs() >= QUARTER_TURN_DEG;
    if is_behind {
        return Pose {
            transform: "translateY(0px) scale(0)".to_string(),
            opacity: 0.0,
        };
    }
    let radians = radians_of(angle);
    let facing = radians.cos();
    let rise = radians.sin();
    let fall = rise * drum_radius_px();
    let shrink = 1.0 - SMALLEST_SCALE;
    let grown = shrink * facing;
    let down = rounded(fall);
    let raw_scale = SMALLEST_SCALE + grown;
    let scale = rounded(raw_scale);
    let presence = facing * facing;
    let opacity = rounded(presence);
    let transform = format!("translateY({down}px) scale({scale})");
    Pose { transform, opacity }
}

/// The pose as React writes its style object on the server.
fn style_of(pose: &Pose) -> String {
    format!("transform:{};opacity:{}", pose.transform, pose.opacity)
}

fn bounded_index_of(index: f64, last_index: f64) -> f64 {
    let at_least_first = index.max(0.0);
    at_least_first.min(last_index)
}

fn with_give_of(raw: f64, last_index: f64) -> f64 {
    if raw < 0.0 {
        return raw * GIVE_PAST_END;
    }
    if raw > last_index {
        let past = raw - last_index;
        let given = past * GIVE_PAST_END;
        return last_index + given;
    }
    raw
}

fn share_of(elapsed_ms: f64, ease_ms: f64) -> f64 {
    let time_constants = elapsed_ms / ease_ms;
    let decay = (-time_constants).exp();
    1.0 - decay
}

fn now_of() -> f64 {
    let performance = window().performance();
    performance.map(|clock| clock.now()).unwrap_or_default()
}

fn key_step_of(key: &str) -> Option<f64> {
    match key {
        "ArrowUp" => Some(-1.0),
        "ArrowDown" => Some(1.0),
        _ => None,
    }
}

/// The wheel moves outside the reactive graph: a drag and a glide write the
/// pose of every item to its element, and frames are asked for only while
/// it turns. The component hears about it when another region reaches the
/// centre.
struct Wheel {
    me: Weak<RefCell<Wheel>>,
    host: HtmlElement,
    items: Vec<HtmlElement>,
    last_index: f64,
    /// Indexes the wheel itself reported while it turned: the parent only
    /// hands them back.
    echoes: Vec<usize>,
    position: f64,
    target: f64,
    reported: usize,
    velocity: f64,
    is_pressed: bool,
    is_dragging: bool,
    press_y: f64,
    grab_y: f64,
    grab_position: f64,
    last_move_at: f64,
    frame: Option<AnimationFrameRequestHandle>,
    last_tick: f64,
    on_nearest: Callback<usize>,
}

type SharedWheel = Rc<RefCell<Wheel>>;

type StoredWheel = StoredValue<Option<SharedWheel>, LocalStorage>;

fn items_of(host: &HtmlElement) -> Vec<HtmlElement> {
    let mut items = Vec::new();
    let Ok(found) = host.query_selector_all(OPTION_SELECTOR) else {
        return items;
    };
    let count = found.length();
    for at in 0..count {
        let Some(node) = found.get(at) else {
            continue;
        };
        let Ok(item) = node.dyn_into::<HtmlElement>() else {
            continue;
        };
        items.push(item);
    }
    items
}

fn wheel_of(host: HtmlElement, start_index: usize, on_nearest: Callback<usize>) -> SharedWheel {
    let items = items_of(&host);
    let last = items.len().saturating_sub(1);
    let start = start_index as f64;
    Rc::new_cyclic(|me| {
        let wheel = Wheel {
            me: me.clone(),
            host,
            items,
            last_index: last as f64,
            echoes: Vec::new(),
            position: start,
            target: start,
            reported: start_index,
            velocity: 0.0,
            is_pressed: false,
            is_dragging: false,
            press_y: 0.0,
            grab_y: 0.0,
            grab_position: 0.0,
            last_move_at: 0.0,
            frame: None,
            last_tick: 0.0,
            on_nearest,
        };
        RefCell::new(wheel)
    })
}

fn paint(wheel: &Wheel) {
    for (index, item) in wheel.items.iter().enumerate() {
        let offset = index as f64 - wheel.position;
        let pose = pose_of(offset);
        let opacity = pose.opacity.to_string();
        let style = item.style();
        let _ = style.set_property("transform", &pose.transform);
        let _ = style.set_property("opacity", &opacity);
    }
}

fn report(wheel: &mut Wheel) {
    let closest = js_round(wheel.position);
    let bounded = bounded_index_of(closest, wheel.last_index);
    let nearest = bounded as usize;
    if nearest == wheel.reported {
        return;
    }
    wheel.reported = nearest;
    wheel.echoes.push(nearest);
    if wheel.echoes.len() > MAX_ECHOES {
        wheel.echoes.remove(0);
    }
    wheel.on_nearest.run(nearest);
}

fn show(wheel: &mut Wheel) {
    paint(wheel);
    report(wheel);
}

fn frame_requested(wheel: &Wheel) -> Option<AnimationFrameRequestHandle> {
    let me = wheel.me.clone();
    let requested = request_animation_frame_with_handle(move || tick_of(&me));
    requested.ok()
}

fn tick_of(me: &Weak<RefCell<Wheel>>) {
    let Some(shared) = me.upgrade() else {
        return;
    };
    tick(&mut shared.borrow_mut());
}

fn tick(wheel: &mut Wheel) {
    let now = now_of();
    let since_last = now - wheel.last_tick;
    let elapsed = since_last.min(MAX_STEP_MS);
    let gap = wheel.target - wheel.position;
    let share = share_of(elapsed, GLIDE_EASE_MS);
    let glided = gap * share;
    wheel.last_tick = now;
    wheel.position += glided;
    let left = wheel.target - wheel.position;
    let is_settled = left.abs() < SETTLED_WITHIN;
    if is_settled {
        wheel.position = wheel.target;
        wheel.frame = None;
        show(wheel);
        return;
    }
    show(wheel);
    wheel.frame = frame_requested(wheel);
}

fn wake(wheel: &mut Wheel) {
    let is_awake = wheel.frame.is_some();
    if is_awake {
        return;
    }
    wheel.last_tick = now_of();
    wheel.frame = frame_requested(wheel);
}

fn sleep(wheel: &mut Wheel) {
    let pending = wheel.frame.take();
    if let Some(pending) = pending {
        pending.cancel();
    }
}

fn aim_at(wheel: &mut Wheel, index: f64, is_instant: bool) {
    wheel.target = bounded_index_of(index, wheel.last_index);
    if is_instant {
        sleep(wheel);
        wheel.position = wheel.target;
        show(wheel);
        return;
    }
    wake(wheel);
}

/// The region under a tap. Items sit closer together towards the rims of
/// the drum, so the height is read back as an angle.
fn tapped_index_of(wheel: &Wheel, event: &PointerEvent) -> f64 {
    let rect = wheel.host.get_bounding_client_rect();
    let half_height = rect.height() / 2.0;
    let middle = rect.top() + half_height;
    let client_y = f64::from(event.client_y());
    let from_centre = client_y - middle;
    let from_middle = from_centre / drum_radius_px();
    let at_least = from_middle.max(-1.0);
    let reach = at_least.min(1.0);
    let radians = reach.asin();
    let items_away = degrees_of(radians) / STEP_DEG;
    let landing = wheel.position + items_away;
    js_round(landing)
}

/// True for an index the wheel itself reported while it turned: the
/// parent only hands it back.
fn is_echo(wheel: &mut Wheel, index: usize) -> bool {
    let found = wheel.echoes.iter().position(|echo| *echo == index);
    let Some(at) = found else {
        return false;
    };
    let later = wheel.echoes.split_off(at + 1);
    wheel.echoes = later;
    true
}

fn glide_to(wheel: &mut Wheel, index: usize, is_instant: bool) {
    let place = index as f64;
    let is_there = wheel.position == place;
    let is_heading = wheel.target == place;
    if is_there && is_heading {
        return;
    }
    wheel.echoes.clear();
    aim_at(wheel, place, is_instant);
}

fn step_by(wheel: &mut Wheel, by: f64, is_instant: bool) {
    let next = wheel.target + by;
    aim_at(wheel, next, is_instant);
}

fn press(wheel: &mut Wheel, event: &PointerEvent) {
    let is_main_button = event.button() == 0;
    if !is_main_button {
        return;
    }
    wheel.is_pressed = true;
    wheel.is_dragging = false;
    wheel.press_y = f64::from(event.client_y());
    let pointer = event.pointer_id();
    let _ = wheel.host.set_pointer_capture(pointer);
}

fn drag(wheel: &mut Wheel, event: &PointerEvent) {
    if !wheel.is_pressed {
        return;
    }
    let client_y = f64::from(event.client_y());
    if !wheel.is_dragging {
        let moved = client_y - wheel.press_y;
        let travelled = moved.abs();
        if travelled < DRAG_AFTER_PX {
            return;
        }
        wheel.is_dragging = true;
        wheel.grab_y = client_y;
        wheel.grab_position = wheel.position;
        wheel.last_move_at = event.time_stamp();
        wheel.velocity = 0.0;
        sleep(wheel);
    }
    let pulled_px = wheel.grab_y - client_y;
    let pulled = pulled_px / ITEM_PX;
    let raw = wheel.grab_position + pulled;
    let next = with_give_of(raw, wheel.last_index);
    let since_last = event.time_stamp() - wheel.last_move_at;
    let elapsed = since_last.max(1.0);
    let moved = next - wheel.position;
    let speed = moved / elapsed;
    let kept = wheel.velocity * 0.6;
    let added = speed * 0.4;
    wheel.velocity = kept + added;
    wheel.position = next;
    wheel.last_move_at = event.time_stamp();
    show(wheel);
}

fn release(wheel: &mut Wheel, event: &PointerEvent, is_instant: bool) {
    if !wheel.is_pressed {
        return;
    }
    let was_dragging = wheel.is_dragging;
    wheel.is_pressed = false;
    wheel.is_dragging = false;
    if !was_dragging {
        let tapped = tapped_index_of(wheel, event);
        aim_at(wheel, tapped, is_instant);
        return;
    }
    let still_for = event.time_stamp() - wheel.last_move_at;
    if still_for > HELD_STILL_MS {
        wheel.velocity = 0.0;
    }
    let carried = wheel.velocity * MOMENTUM_MS;
    let flung_to = wheel.position + carried;
    let landing = js_round(flung_to);
    aim_at(wheel, landing, is_instant);
}

fn cancel(wheel: &mut Wheel, is_instant: bool) {
    let closest = js_round(wheel.position);
    wheel.is_pressed = false;
    wheel.is_dragging = false;
    aim_at(wheel, closest, is_instant);
}

fn shared_in(wheel: StoredWheel) -> Option<SharedWheel> {
    let found = wheel.try_with_value(Clone::clone);
    found.flatten()
}

fn distance_km_of(from: GlobeLocation, to: GlobeLocation) -> f64 {
    let from_latitude = radians_of(from.0);
    let to_latitude = radians_of(to.0);
    let latitude_gap = to_latitude - from_latitude;
    let longitude_degrees_gap = to.1 - from.1;
    let longitude_gap = radians_of(longitude_degrees_gap);
    let half_latitude_gap = latitude_gap / 2.0;
    let half_longitude_gap = longitude_gap / 2.0;
    let latitude_sine = half_latitude_gap.sin();
    let longitude_sine = half_longitude_gap.sin();
    let latitude_chord = latitude_sine * latitude_sine;
    let longitude_chord = longitude_sine * longitude_sine;
    let from_ring = from_latitude.cos();
    let to_ring = to_latitude.cos();
    let shrink = from_ring * to_ring;
    let shrunk_chord = shrink * longitude_chord;
    let chord = latitude_chord + shrunk_chord;
    let half_chord = chord.sqrt();
    let half_angle = half_chord.asin();
    let angle = 2.0 * half_angle;
    EARTH_RADIUS_KM * angle
}

/// A rough round trip between two places, from the distance alone. It is
/// an estimate for a demo, never a measure.
fn latency_ms_of(from: GlobeLocation, to: GlobeLocation) -> f64 {
    let distance = distance_km_of(from, to);
    let travel = distance / KM_PER_ROUND_TRIP_MS;
    let latency = FIXED_LATENCY_MS + travel;
    js_round(latency)
}

fn direction_of(location: GlobeLocation) -> Direction {
    let latitude_angle = radians_of(location.0);
    let longitude_angle = radians_of(location.1);
    let ring = latitude_angle.cos();
    let x = ring * longitude_angle.cos();
    let y = ring * longitude_angle.sin();
    let z = latitude_angle.sin();
    [x, y, z]
}

fn location_of(direction: Direction) -> GlobeLocation {
    let [x, y, z] = direction;
    let flat = x.hypot(y);
    let latitude_angle = z.atan2(flat);
    let longitude_angle = y.atan2(x);
    let latitude = degrees_of(latitude_angle);
    let longitude = degrees_of(longitude_angle);
    (rounded(latitude), rounded(longitude))
}

fn sum_of(first: Direction, second: Direction) -> Direction {
    let x = first[0] + second[0];
    let y = first[1] + second[1];
    let z = first[2] + second[2];
    [x, y, z]
}

fn scaled_of(direction: Direction, factor: f64) -> Direction {
    let [x, y, z] = direction;
    [x * factor, y * factor, z * factor]
}

/// A route with no length or no side has no direction there: it stays at
/// zero instead of dividing by it.
fn unit_of(direction: Direction) -> Direction {
    let [x, y, z] = direction;
    let flat = x.hypot(y);
    let length = flat.hypot(z);
    if length == 0.0 {
        return direction;
    }
    scaled_of(direction, 1.0 / length)
}

fn cross_of(first: Direction, second: Direction) -> Direction {
    let x_up = first[1] * second[2];
    let x_down = first[2] * second[1];
    let y_up = first[2] * second[0];
    let y_down = first[0] * second[2];
    let z_up = first[0] * second[1];
    let z_down = first[1] * second[0];
    [x_up - x_down, y_up - y_down, z_up - z_down]
}

/// The pole of the circle the route runs along, taken on its southern
/// side: looked at from there, the arc bows upwards.
fn south_side_of(start: Direction, end: Direction) -> Direction {
    let across = cross_of(start, end);
    let pole = unit_of(across);
    let is_northern = pole[2] > 0.0;
    if is_northern {
        return scaled_of(pole, -1.0);
    }
    pole
}

/// Where the globe turns to: the middle of the route seen from a little to
/// its south, so both ends stay in sight when they can.
fn view_of(from: GlobeLocation, to: GlobeLocation) -> GlobeLocation {
    let start = direction_of(from);
    let end = direction_of(to);
    let sum = sum_of(start, end);
    let middle = unit_of(sum);
    let side = south_side_of(start, end);
    let aside = radians_of(VIEW_ASIDE_DEG);
    let middle_share = aside.cos();
    let side_share = aside.sin();
    let from_middle = scaled_of(middle, middle_share);
    let from_side = scaled_of(side, side_share);
    let view = sum_of(from_middle, from_side);
    location_of(view)
}

/// What the globe shows for the route to the region at the centre.
#[derive(Clone, PartialEq)]
struct Route {
    markers: Vec<GlobeMarker>,
    arcs: Vec<GlobeArc>,
    focus: GlobeLocation,
    latency_ms: f64,
}

fn route_of(region: &WheelPlace) -> Route {
    let visitor_marker = GlobeMarker {
        location: VISITOR.location,
        size: None,
        label: Some(format!("Visitor in {}", VISITOR.name)),
    };
    let region_marker = GlobeMarker {
        location: region.location,
        size: None,
        label: Some(format!("Region {}", region.name)),
    };
    let arc = GlobeArc {
        from: VISITOR.location,
        to: region.location,
    };
    let focus = view_of(VISITOR.location, region.location);
    let latency_ms = latency_ms_of(VISITOR.location, region.location);
    Route {
        markers: vec![visitor_marker, region_marker],
        arcs: vec![arc],
        focus,
        latency_ms,
    }
}

/// The region at `index`. The wheel and the tour only ever give an index
/// of the list; one past it would read the last region.
fn region_at(index: usize) -> &'static WheelPlace {
    let last = REGIONS.len() - 1;
    let bounded = index.min(last);
    &REGIONS[bounded]
}

fn option_id_of(base_id: &str, place: &WheelPlace) -> String {
    format!("{base_id}-{}", place.id)
}

fn region_names() -> Vec<String> {
    REGIONS.iter().map(|place| place.name.to_string()).collect()
}

/// A wheel of server regions next to a globe: turning the wheel, by drag,
/// tap, click or keys, draws the route from the visitor to the region at
/// its centre and rolls the estimated round trip.
#[component]
fn RegionWheel(
    /// The region at the centre of the wheel. The wheel glides to it when it
    /// changes from outside.
    #[prop(into)]
    index: Signal<usize>,
    /// Called as the wheel turns, each time another region reaches its
    /// centre.
    on_index_change: Callback<usize>,
) -> impl IntoView {
    let host_ref = NodeRef::<Div>::new();
    let wheel: StoredWheel = StoredValue::new_local(None);
    let start_index = index.get_untracked();
    let is_still = use_prefers_reduced_motion();
    let base_id = use_id();
    let last_index = REGIONS.len() - 1;
    // Effects run after mount, and never on the server.
    Effect::new(move |_| {
        let Some(host) = host_ref.get() else {
            return;
        };
        let host: HtmlElement = host.unchecked_into();
        let created = wheel_of(host, start_index, on_index_change);
        wheel.set_value(Some(created));
    });
    Effect::new(move |_| {
        let current = index.get();
        let still = is_still.get();
        let Some(shared) = shared_in(wheel) else {
            return;
        };
        let mut held = shared.borrow_mut();
        let was_reported = is_echo(&mut held, current);
        if was_reported {
            return;
        }
        glide_to(&mut held, current, still);
    });
    on_cleanup(move || {
        if let Some(shared) = shared_in(wheel) {
            sleep(&mut shared.borrow_mut());
        }
        wheel.try_set_value(None);
    });
    let press_with = move |event: PointerEvent| {
        let Some(shared) = shared_in(wheel) else {
            return;
        };
        press(&mut shared.borrow_mut(), &event);
    };
    let drag_with = move |event: PointerEvent| {
        let Some(shared) = shared_in(wheel) else {
            return;
        };
        drag(&mut shared.borrow_mut(), &event);
    };
    let release_with = move |event: PointerEvent| {
        let still = is_still.get_untracked();
        let Some(shared) = shared_in(wheel) else {
            return;
        };
        release(&mut shared.borrow_mut(), &event, still);
    };
    let cancel_with = move |_event: PointerEvent| {
        let still = is_still.get_untracked();
        let Some(shared) = shared_in(wheel) else {
            return;
        };
        cancel(&mut shared.borrow_mut(), still);
    };
    let turn_with_keys = move |event: KeyboardEvent| {
        let Some(shared) = shared_in(wheel) else {
            return;
        };
        let still = is_still.get_untracked();
        let key = event.key();
        if let Some(step) = key_step_of(&key) {
            event.prevent_default();
            step_by(&mut shared.borrow_mut(), step, still);
            return;
        }
        if key == "Home" {
            event.prevent_default();
            glide_to(&mut shared.borrow_mut(), 0, still);
            return;
        }
        if key == "End" {
            event.prevent_default();
            glide_to(&mut shared.borrow_mut(), last_index, still);
        }
    };
    let options = REGIONS
        .iter()
        .enumerate()
        .map(|(place_index, place)| {
            let option_id = option_id_of(&base_id, place);
            let offset = place_index as f64 - start_index as f64;
            let pose = pose_of(offset);
            let pose_style = style_of(&pose);
            let is_selected = move || {
                let is_centred = index.get() == place_index;
                is_centred.to_string()
            };
            let glide_here = move |_event: MouseEvent| {
                let still = is_still.get_untracked();
                let Some(shared) = shared_in(wheel) else {
                    return;
                };
                glide_to(&mut shared.borrow_mut(), place_index, still);
            };
            view! {
                <div
                    id=option_id
                    role="option"
                    aria-selected=is_selected
                    style=pose_style
                    on:click=glide_here
                    class=OPTION_CLASS
                >
                    {place.name}
                </div>
            }
        })
        .collect_view();
    let active_id = move || {
        let region = region_at(index.get());
        option_id_of(&base_id, region)
    };
    let route = Memo::new(move |_| {
        let region = region_at(index.get());
        route_of(region)
    });
    let markers = Signal::derive(move || route.with(|route| route.markers.clone()));
    let arcs = Signal::derive(move || route.with(|route| route.arcs.clone()));
    let focus = Signal::derive(move || route.with(|route| Some(route.focus)));
    let latency = Signal::derive(move || route.with(|route| route.latency_ms));
    let region_name = Signal::derive(move || {
        let region = region_at(index.get());
        region.name.to_string()
    });
    let globe_label = Signal::derive(move || {
        let region = region_at(index.get());
        format!("Route from {} to {}", VISITOR.name, region.name)
    });
    view! {
        <div class="@container w-full max-w-[34rem]">
            <div class="flex flex-col items-center gap-4 @md:flex-row @md:gap-6">
                <div
                    node_ref=host_ref
                    role="listbox"
                    aria-label="Server region"
                    aria-activedescendant=active_id
                    tabindex="0"
                    on:keydown=turn_with_keys
                    on:pointerdown=press_with
                    on:pointermove=drag_with
                    on:pointerup=release_with
                    on:pointercancel=cancel_with
                    class=WHEEL_CLASS
                >
                    <span aria-hidden="true" class=BAND_CLASS></span>
                    {options}
                </div>
                <div class="flex w-full min-w-0 flex-1 flex-col items-center gap-2">
                    <Globe
                        focus=focus
                        markers=markers
                        arcs=arcs
                        auto_rotate=false
                        label=globe_label
                        class="max-w-56"
                    />
                    <div class="flex flex-col items-center">
                        <p class="text-muted-foreground flex items-baseline gap-1 text-xs">
                            {VISITOR.name}
                            " to"
                            <WordRoll text=region_name labels=region_names() />
                        </p>
                        <p class="text-2xl leading-8 font-semibold tabular-nums">
                            <MotionNumber value=latency />
                            <span class="text-muted-foreground ms-1 text-sm font-normal">"ms"</span>
                        </p>
                        <p class="text-muted-foreground text-xs">"Estimate for this demo"</p>
                    </div>
                </div>
            </div>
        </div>
    }
}

const VISITOR: WheelPlace = WheelPlace {
    id: "lagos",
    name: "Lagos",
    location: (6.5, 3.4),
};

static REGIONS: [WheelPlace; 9] = [
    WheelPlace {
        id: "oregon",
        name: "Oregon",
        location: (45.5, -122.7),
    },
    WheelPlace {
        id: "virginia",
        name: "Virginia",
        location: (38.9, -77.5),
    },
    WheelPlace {
        id: "sao-paulo",
        name: "São Paulo",
        location: (-23.5, -46.6),
    },
    WheelPlace {
        id: "dublin",
        name: "Dublin",
        location: (53.3, -6.3),
    },
    WheelPlace {
        id: "frankfurt",
        name: "Frankfurt",
        location: (50.1, 8.7),
    },
    WheelPlace {
        id: "cape-town",
        name: "Cape Town",
        location: (-33.9, 18.4),
    },
    WheelPlace {
        id: "mumbai",
        name: "Mumbai",
        location: (19.1, 72.9),
    },
    WheelPlace {
        id: "singapore",
        name: "Singapore",
        location: (1.35, 103.8),
    },
    WheelPlace {
        id: "tokyo",
        name: "Tokyo",
        location: (35.7, 139.7),
    },
];

const START_INDEX: usize = 4;

const TOUR: [usize; 4] = [8, 2, 5, 1];

const TOUR_HOLD_MS: f64 = 2800.0;

fn tour_step_of(index: RwSignal<usize>, stop: usize) -> AutoplayStep {
    AutoplayStep::new(TOUR_HOLD_MS, move || index.set(stop))
}

fn announcement_of(index: usize) -> String {
    let region = region_at(index);
    let latency_ms = latency_ms_of(VISITOR.location, region.location);
    format!(
        "{}, about {latency_ms} milliseconds from {}",
        region.name, VISITOR.name
    )
}

/// A wheel of server regions that turns a globe to the route from the
/// visitor to the picked region, with an estimated round trip. It tours
/// four regions while nobody takes over.
#[component]
pub fn Illustration11() -> impl IntoView {
    let index = RwSignal::new(START_INDEX);
    let steps: Vec<AutoplayStep> = TOUR.iter().map(|stop| tour_step_of(index, *stop)).collect();
    let options = AutoplayOptions::new()
        .loop_after(TOUR_HOLD_MS)
        .on_reset(move || index.set(START_INDEX));
    let autoplay = use_autoplay::<Div>(steps, options);
    let is_autoplaying = autoplay.is_autoplaying;
    let message = Signal::derive(move || {
        let announcement = announcement_of(index.get());
        let demonstrating = is_autoplaying.get();
        spoken_unless(demonstrating, &announcement).to_string()
    });
    let change_index = Callback::new(move |next: usize| index.set(next));
    view! {
        <div node_ref=autoplay.node_ref class="flex w-full justify-center">
            <RegionWheel index=index on_index_change=change_index />
            <LiveRegion message=message />
        </div>
    }
}
