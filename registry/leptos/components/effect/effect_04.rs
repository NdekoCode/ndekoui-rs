use std::cell::Cell;
use std::f64::consts::PI;
use std::rc::Rc;

use leptos::ev;
use leptos::html::{A, Div, Span};
use leptos::prelude::*;
use leptos::wasm_bindgen::{JsCast, JsValue};
use leptos::web_sys::js_sys::{Array, Object};
use leptos::web_sys::{DomRect, Element, FocusEvent, HtmlElement, PointerEvent};
use ndekoui_leptos::cn;
use ndekoui_leptos::icons::ArrowRightIcon;
use ndekoui_leptos::use_prefers_reduced_motion;
use ndekoui_leptos::visibility::use_in_view;

use crate::components::hooks::use_agent_run::use_document_visible;
use crate::components::hooks::use_autoplay::{AutoplayOptions, AutoplayStep, use_autoplay};

use super::parts::page::{animate, cancel, set_value};
use super::parts::rounded::hundredths_of;
use super::parts::use_hover::use_hover;

/// The outline of a pill: two straight edges joined by two half circles.
#[derive(Clone, Copy)]
struct Stadium {
    width: f64,
    height: f64,
    radius: f64,
    straight: f64,
    perimeter: f64,
}

#[derive(Clone, Copy)]
struct PillPoint {
    x: f64,
    y: f64,
}

/// A place the demonstration runs the light from, in shares of the pill.
#[derive(Clone, Copy)]
struct Reach {
    across: f64,
    down: f64,
}

type StoredLap = StoredValue<Option<JsValue>, LocalStorage>;

type StoredWatch = StoredValue<Option<WindowListenerHandle>, LocalStorage>;

/// The light runs once the pointer comes this close to the pill, and again
/// only after it went this far away.
const REACH_PX: f64 = 120.0;

const REARM_PX: f64 = 160.0;

/// The keyframes of a lap stand this far apart along the outline, so the
/// light rounds the ends of the pill.
const KEYFRAME_STEP_PX: f64 = 6.0;

const FEWEST_KEYFRAMES: f64 = 24.0;

const LAP_EASING: &str = "cubic-bezier(0.45, 0, 0.2, 1)";

const SHORTEST_LAP_MS: f64 = 900.0;

const LONGEST_LAP_MS: f64 = 1400.0;

const LAP_MS_PER_PX: f64 = 1.9;

/// The light comes up over the first part of the lap and fades over the
/// last, so it never starts or stops as a hard spot.
const FADE_IN_SHARE: f64 = 0.08;

const FADE_OUT_SHARE: f64 = 0.2;

/// The pill listens as soon as any part of it shows.
const ON_SCREEN_SHARE: f64 = 0.0;

const TOUCH: &str = "touch";

const FOCUS_VISIBLE: &str = ":focus-visible";

const PILL: &str = "group/pill bg-card hairline-ring ring-border hover:bg-foreground/[0.02] focus-visible:ring-ring/25 dark:bg-foreground/[0.04] dark:hover:bg-foreground/[0.06] relative inline-flex h-8 max-w-full items-center gap-2 rounded-full ps-3 pe-1 text-[13px] shadow-[0_1px_2px_rgb(0_0_0/0.04)] transition-[background-color,scale] duration-150 ease-(--ease-out-strong) outline-none focus-visible:ring-[3px] active:scale-[0.97]";

fn stadium_of(width: f64, height: f64) -> Stadium {
    let short_side = width.min(height);
    let radius = short_side / 2.0;
    let straight = (width - short_side).max(0.0);
    let ends = 2.0 * PI * radius;
    Stadium {
        width,
        height,
        radius,
        straight,
        perimeter: 2.0 * straight + ends,
    }
}

fn wrapped_distance_of(distance: f64, perimeter: f64) -> f64 {
    let remainder = distance % perimeter;
    (remainder + perimeter) % perimeter
}

fn point_on_cap(centre_x: f64, radius: f64, angle: f64) -> PillPoint {
    let x = centre_x + angle.cos() * radius;
    let y = radius + angle.sin() * radius;
    PillPoint { x, y }
}

/// The point of the outline this far along it, from the left end of the
/// top edge, going clockwise.
fn point_along(stadium: Stadium, distance: f64) -> PillPoint {
    let radius = stadium.radius;
    let straight = stadium.straight;
    let cap_length = PI * radius;
    let mut left = wrapped_distance_of(distance, stadium.perimeter);
    if left <= straight {
        return PillPoint {
            x: radius + left,
            y: 0.0,
        };
    }
    left -= straight;
    if left <= cap_length {
        let angle = left / radius - PI / 2.0;
        return point_on_cap(stadium.width - radius, radius, angle);
    }
    left -= cap_length;
    if left <= straight {
        return PillPoint {
            x: stadium.width - radius - left,
            y: stadium.height,
        };
    }
    left -= straight;
    let angle = left / radius + PI / 2.0;
    point_on_cap(radius, radius, angle)
}

/// How far along the outline, from the left end of the top edge, lies the
/// point nearest to `from`.
fn distance_nearest(stadium: Stadium, from: PillPoint) -> f64 {
    let width = stadium.width;
    let radius = stadium.radius;
    let straight = stadium.straight;
    let cap_length = PI * radius;
    let is_past_left_end = from.x < radius;
    let is_past_right_end = from.x > width - radius;
    let is_along_straight = !is_past_left_end && !is_past_right_end;
    if is_along_straight {
        let is_above = from.y < radius;
        if is_above {
            return from.x - radius;
        }
        let from_right_end = width - radius - from.x;
        return straight + cap_length + from_right_end;
    }
    if is_past_right_end {
        let angle = (from.y - radius).atan2(from.x - (width - radius));
        return straight + (angle + PI / 2.0) * radius;
    }
    let raw_angle = (from.y - radius).atan2(from.x - radius);
    let mut angle = raw_angle;
    if angle < 0.0 {
        angle += 2.0 * PI;
    }
    2.0 * straight + cap_length + (angle - PI / 2.0) * radius
}

fn fade_at(share: f64) -> f64 {
    if share < FADE_IN_SHARE {
        return share / FADE_IN_SHARE;
    }
    let fade_out_from = 1.0 - FADE_OUT_SHARE;
    if share > fade_out_from {
        let left = 1.0 - share;
        return left / FADE_OUT_SHARE;
    }
    1.0
}

fn keyframe_at(stadium: Stadium, start: f64, share: f64) -> Object {
    let distance = start + stadium.perimeter * share;
    let point = point_along(stadium, distance);
    let x = hundredths_of(point.x);
    let y = hundredths_of(point.y);
    let opacity = hundredths_of(fade_at(share));
    let keyframe = Object::new();
    let offset = JsValue::from_f64(share);
    set_value(&keyframe, "offset", &offset);
    let transform = format!("translate({x}px, {y}px)");
    let transform = JsValue::from_str(&transform);
    set_value(&keyframe, "transform", &transform);
    let opacity = JsValue::from_f64(opacity);
    set_value(&keyframe, "opacity", &opacity);
    keyframe
}

/// One lap of the outline as keyframes spaced by length, so the light keeps
/// one speed on the straight edges and round the ends.
fn lap_keyframes_of(stadium: Stadium, start: f64) -> Array {
    let step_count = (stadium.perimeter / KEYFRAME_STEP_PX).ceil();
    let steps = step_count.max(FEWEST_KEYFRAMES);
    let last = steps as u32;
    let keyframes = Array::new();
    for index in 0..=last {
        let share = f64::from(index) / steps;
        let keyframe = keyframe_at(stadium, start, share);
        keyframes.push(&keyframe);
    }
    keyframes
}

fn lap_duration_of(stadium: Stadium) -> f64 {
    let by_length = stadium.perimeter * LAP_MS_PER_PX;
    let at_least = by_length.max(SHORTEST_LAP_MS);
    at_least.min(LONGEST_LAP_MS)
}

/// A conic sweep would crawl along the long edges of a pill and leap round
/// its ends; the light is a small soft spot moved along the outline by a
/// Web Animation on its transform, and a mask keeps only the ring of the
/// pill, so it shows as the edge lighting up.
fn run_lap(pill: &HtmlElement, light: &Element, from: PillPoint) -> Option<JsValue> {
    let width = f64::from(pill.offset_width());
    let height = f64::from(pill.offset_height());
    let stadium = stadium_of(width, height);
    let start = distance_nearest(stadium, from);
    let keyframes = lap_keyframes_of(stadium, start);
    let options = Object::new();
    let duration = lap_duration_of(stadium);
    let duration = JsValue::from_f64(duration);
    set_value(&options, "duration", &duration);
    let easing = JsValue::from_str(LAP_EASING);
    set_value(&options, "easing", &easing);
    animate(light, &keyframes, &options)
}

fn cancel_lap(lap: StoredLap) {
    let running = lap.try_update_value(Option::take).flatten();
    let Some(running) = running else {
        return;
    };
    cancel(&running);
}

/// Stops the lap that runs and starts a new one from `from`.
fn start_lap(pill: &HtmlElement, light: &Element, from: PillPoint, lap: StoredLap) {
    cancel_lap(lap);
    let started = run_lap(pill, light, from);
    lap.set_value(started);
}

fn gap_to_box(bounds: &DomRect, x: f64, y: f64) -> f64 {
    let before_x = bounds.left() - x;
    let after_x = x - bounds.right();
    let across = before_x.max(0.0).max(after_x);
    let before_y = bounds.top() - y;
    let after_y = y - bounds.bottom();
    let down = before_y.max(0.0).max(after_y);
    across.hypot(down)
}

/// Runs the light once when the pointer comes within reach of the pill, and
/// again only after it went far away.
fn watch_reach(pill: HtmlElement, light: Element, lap: StoredLap) -> WindowListenerHandle {
    let is_armed = Rc::new(Cell::new(true));
    window_event_listener(ev::pointermove, move |event: PointerEvent| {
        let is_touch = event.pointer_type() == TOUCH;
        if is_touch {
            return;
        }
        let bounds = pill.get_bounding_client_rect();
        let client_x = f64::from(event.client_x());
        let client_y = f64::from(event.client_y());
        let gap = gap_to_box(&bounds, client_x, client_y);
        if gap > REARM_PX {
            is_armed.set(true);
            return;
        }
        let is_within_reach = gap <= REACH_PX;
        let armed = is_armed.get();
        if !is_within_reach || !armed {
            return;
        }
        is_armed.set(false);
        let from = PillPoint {
            x: client_x - bounds.left(),
            y: client_y - bounds.top(),
        };
        start_lap(&pill, &light, from, lap);
    })
}

fn stop_watching(watch: StoredWatch, lap: StoredLap) {
    let listener = watch.try_update_value(Option::take).flatten();
    if let Some(listener) = listener {
        listener.remove();
    }
    cancel_lap(lap);
}

fn is_keyboard_focus_of(event: &FocusEvent) -> bool {
    let Some(target) = event.target() else {
        return false;
    };
    let Ok(element) = target.dyn_into::<Element>() else {
        return false;
    };
    let matches = element.matches(FOCUS_VISIBLE);
    matches.unwrap_or(false)
}

/// Runs the light of an `AnnouncementPill` from outside, for a
/// demonstration: make one with `new` and hand it to the pill's `handle`.
#[derive(Clone, Copy)]
struct AnnouncementPillHandle {
    request: RwSignal<Option<Reach>>,
}

impl AnnouncementPillHandle {
    fn new() -> Self {
        let request = RwSignal::new(None);
        Self { request }
    }

    /// Runs the light once round the pill from the side nearest a point
    /// given in shares of the pill.
    fn reach(&self, across: f64, down: f64) {
        let asked = Reach { across, down };
        self.request.set(Some(asked));
    }
}

/// An announcement pill above a headline, whose edge lights up as the
/// pointer comes near.
#[component]
pub fn Effect04() -> impl IntoView {
    let pill = AnnouncementPillHandle::new();
    let is_nudged = RwSignal::new(false);
    let hover = use_hover();
    let is_hovered = hover.is_hovered();
    let steps = vec![
        AutoplayStep::new(1200.0, move || pill.reach(0.14, 2.4)),
        AutoplayStep::new(1000.0, move || is_nudged.set(true)),
        AutoplayStep::new(1600.0, move || is_nudged.set(false)),
    ];
    let options = AutoplayOptions::new()
        .loop_after(2200.0)
        .on_reset(move || is_nudged.set(false))
        .enabled(Signal::derive(move || !is_hovered.get()));
    let autoplay = use_autoplay::<Div>(steps, options);
    let is_autoplaying = autoplay.is_autoplaying;
    // A pointer on the piece only pauses the demonstration; once a person
    // took over, the arrow the demonstration nudged goes back.
    Effect::new(move |_| {
        let autoplaying = is_autoplaying.get();
        let hovered = is_hovered.get();
        let nudged = is_nudged.get();
        let is_demo_stopped = !autoplaying && !hovered;
        if is_demo_stopped && nudged {
            is_nudged.set(false);
        }
    });

    view! {
        <div
            node_ref=autoplay.node_ref
            class="flex w-full max-w-[22rem] flex-col items-center gap-4 text-center"
            on:pointerenter=move |event| hover.starts(&event)
            on:pointerleave=move |_| hover.ends()
        >
            <AnnouncementPill
                handle=pill
                href="#"
                text="Shared inboxes are here"
                action="Read the post"
                is_nudged=is_nudged
            />
            <p class="text-xl leading-tight font-semibold text-balance">
                "Answer every customer from one inbox"
            </p>
        </div>
    }
}

/// The pill above a headline. When the pointer comes within 120px, or the
/// keyboard reaches it, a light runs once round its edge from the side the
/// pointer came from, then rests. It listens only while it is on screen and
/// the tab is shown, and never under reduced motion.
#[component]
fn AnnouncementPill(
    #[prop(into)] href: String,
    /// The news, in a few words.
    #[prop(into)]
    text: String,
    /// What pressing the pill does, said by the tag at its end: "Read the
    /// post".
    #[prop(into)]
    action: String,
    /// Shows the arrow nudged as it is under the pointer, for a
    /// demonstration.
    #[prop(into, optional)]
    is_nudged: Signal<bool>,
    /// Runs the light from outside, for a demonstration.
    #[prop(optional)]
    handle: Option<AnnouncementPillHandle>,
    #[prop(into, optional)] class: MaybeProp<String>,
) -> impl IntoView {
    let pill = NodeRef::<A>::new();
    let light = NodeRef::<Span>::new();
    let lap: StoredLap = StoredValue::new_local(None);
    let watch: StoredWatch = StoredValue::new_local(None);
    let is_in_view = use_in_view(pill, ON_SCREEN_SHARE);
    let is_tab_visible = use_document_visible();
    let is_still = use_prefers_reduced_motion();
    let is_listening = Signal::derive(move || {
        let in_view = is_in_view.get();
        let tab_visible = is_tab_visible.get();
        let still = is_still.get();
        let is_on_screen = in_view && tab_visible;
        is_on_screen && !still
    });
    // Effects run after mount, and never on the server.
    Effect::new(move |_| {
        let listening = is_listening.get();
        stop_watching(watch, lap);
        if !listening {
            return;
        }
        let Some(pill_element) = pill.get() else {
            return;
        };
        let Some(light_element) = light.get() else {
            return;
        };
        let listener = watch_reach(pill_element.into(), light_element.into(), lap);
        watch.set_value(Some(listener));
    });
    on_cleanup(move || stop_watching(watch, lap));
    let lap_from = move |from: PillPoint| {
        let listening = is_listening.get_untracked();
        if !listening {
            return;
        }
        let Some(pill_element) = pill.get_untracked() else {
            return;
        };
        let Some(light_element) = light.get_untracked() else {
            return;
        };
        let pill_element: HtmlElement = pill_element.into();
        start_lap(&pill_element, &light_element, from, lap);
    };
    if let Some(handle) = handle {
        Effect::new(move |_| {
            let Some(reach) = handle.request.get() else {
                return;
            };
            let Some(pill_element) = pill.get_untracked() else {
                return;
            };
            let width = f64::from(pill_element.offset_width());
            let height = f64::from(pill_element.offset_height());
            let from = PillPoint {
                x: reach.across * width,
                y: reach.down * height,
            };
            lap_from(from);
        });
    }
    let lap_on_keyboard_focus = move |event: FocusEvent| {
        let is_keyboard_focus = is_keyboard_focus_of(&event);
        if !is_keyboard_focus {
            return;
        }
        let Some(pill_element) = pill.get_untracked() else {
            return;
        };
        let height = f64::from(pill_element.offset_height());
        let from = PillPoint {
            x: 0.0,
            y: height / 2.0,
        };
        lap_from(from);
    };
    let nudged = move || is_nudged.get().to_string();
    let classes = move || {
        let caller_class = class.get();
        let caller_classes = caller_class.unwrap_or_default();
        cn(&[PILL, &caller_classes])
    };

    view! {
        <a
            node_ref=pill
            href=href
            data-nudged=nudged
            on:focus=lap_on_keyboard_focus
            class=classes
        >
            <span class="min-w-0 truncate">{text}</span>
            <span class="bg-foreground/[0.06] inline-flex h-6 shrink-0 items-center gap-1 rounded-full ps-2.5 pe-2 text-xs font-medium">
                {action}
                <ArrowRightIcon class="text-muted-foreground size-3.5 transition-transform duration-150 ease-(--ease-out-strong) group-hover/pill:translate-x-0.5 group-focus-visible/pill:translate-x-0.5 group-data-[nudged=true]/pill:translate-x-0.5" />
            </span>
            <span
                aria-hidden="true"
                class="pointer-events-none absolute inset-0 overflow-hidden rounded-full p-[1.5px] [mask:linear-gradient(black,black)_content-box_exclude,linear-gradient(black,black)]"
            >
                <span
                    node_ref=light
                    class="absolute -top-6 -left-6 size-12 rounded-full bg-[radial-gradient(closest-side,var(--primary),transparent)] opacity-0"
                ></span>
            </span>
        </a>
    }
}
