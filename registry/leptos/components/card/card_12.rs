use std::f64::consts::PI;

use leptos::ev;
use leptos::html::Div;
use leptos::prelude::*;
use leptos::tachys::html::node_ref::node_ref;
use ndekoui_leptos::effect::start_timeout;
use ndekoui_leptos::visibility::{use_document_visible, use_in_view};
use ndekoui_leptos::{cn, use_id, use_prefers_reduced_motion};

use crate::components::core::globe::{Globe, GlobeArc, GlobeLocation, GlobeMarker};
use crate::components::hooks::use_autoplay::{AutoplayOptions, AutoplayStep};
use crate::components::lib::demonstration::{
    PRESS_LEAD_MS, pressed_quiet_of, spoken_unless, use_press,
};
use crate::components::ui::card::Card;
use crate::components::ui::live_region::LiveRegion;

use super::parts::sample_note::SampleNote;
use super::parts::use_card_demo::use_card_demo;

/// A city a route starts or ends in.
#[derive(Clone, Copy, Debug, PartialEq)]
struct RouteCity {
    id: &'static str,
    name: &'static str,
    country: &'static str,
    location: GlobeLocation,
}

/// A route joins two cities and is drawn from whichever of them is picked.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Route {
    from_id: &'static str,
    to_id: &'static str,
}

/// A point of the sphere of radius one.
type Vector = (f64, f64, f64);

/// How far the routes of a hub have drawn themselves, from 0 to 1.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Drawing {
    hub_id: &'static str,
    progress: f64,
}

const DRAW_MS: f64 = 900.0;

/// The globe turns first: a route starts to draw once its city has come
/// most of the way to the front.
const TURN_LEAD_MS: u64 = 520;

/// Under this share an arc is a needle standing on its city: it is drawn
/// from here on.
const FIRST_STROKE: f64 = 0.04;

/// Two cities this close, or exactly opposite, have no single path between
/// them to follow.
const SAME_PLACE: f64 = 0.0001;

const HUB_MARKER: f64 = 0.075;

const CITY_MARKER: f64 = 0.045;

/// The share of the card on screen that sets the globe up.
const IN_VIEW_AMOUNT: f64 = 0.3;

const HALF_TURN_DEG: f64 = 180.0;

const ARROW_KEYS: [&str; 4] = ["ArrowLeft", "ArrowRight", "ArrowUp", "ArrowDown"];

/// Under 18rem a row puts the country under the city, across the width the
/// route count leaves free.
const ROW: &str = "flex h-10 w-full cursor-pointer items-center gap-2.5 rounded-lg px-2.5 text-start text-[13px] outline-none @max-2xs:grid @max-2xs:grid-cols-[auto_minmax(0,1fr)_auto] @max-2xs:content-center @max-2xs:gap-y-0 transition-[background-color,scale] duration-150 ease-(--ease-out-strong) active:scale-[0.98] hover:bg-foreground/[0.04] focus-visible:ring-ring/25 focus-visible:ring-[3px]";

const PICKED_ROW: &str = "bg-foreground/[0.06] hover:bg-foreground/[0.06]";

const PRESS_LEAD: f64 = PRESS_LEAD_MS as f64;

fn radians_of(degrees: f64) -> f64 {
    let half_turns = degrees / HALF_TURN_DEG;
    half_turns * PI
}

fn degrees_of(radians: f64) -> f64 {
    let half_turns = radians / PI;
    half_turns * HALF_TURN_DEG
}

fn vector_of((latitude, longitude): GlobeLocation) -> Vector {
    let latitude_angle = radians_of(latitude);
    let longitude_angle = radians_of(longitude);
    let ring = latitude_angle.cos();
    let x = ring * longitude_angle.cos();
    let y = ring * longitude_angle.sin();
    let z = latitude_angle.sin();
    (x, y, z)
}

/// Rounding can push a sine or a cosine a hair past 1, where the inverse
/// functions give no answer.
fn within_unit(value: f64) -> f64 {
    value.clamp(-1.0, 1.0)
}

fn location_of((x, y, z): Vector) -> GlobeLocation {
    let height = within_unit(z);
    let latitude_angle = height.asin();
    let longitude_angle = y.atan2(x);
    let latitude = degrees_of(latitude_angle);
    let longitude = degrees_of(longitude_angle);
    (latitude, longitude)
}

fn alignment_of(first: Vector, second: Vector) -> f64 {
    let along_x = first.0 * second.0;
    let along_y = first.1 * second.1;
    let along_z = first.2 * second.2;
    let flat = along_x + along_y;
    flat + along_z
}

fn blend(start: f64, end: f64, start_weight: f64, end_weight: f64) -> f64 {
    let from_start = start * start_weight;
    let from_end = end * end_weight;
    from_start + from_end
}

/// The point a share of the way from one city to another, along the
/// shortest path over the globe.
fn point_along(from: GlobeLocation, to: GlobeLocation, share: f64) -> GlobeLocation {
    let start = vector_of(from);
    let end = vector_of(to);
    let alignment = alignment_of(start, end);
    let bounded = within_unit(alignment);
    let angle = bounded.acos();
    let spread = angle.sin();
    if spread < SAME_PLACE {
        return to;
    }
    let rest = 1.0 - share;
    let start_angle = rest * angle;
    let end_angle = share * angle;
    let start_turn = start_angle.sin();
    let end_turn = end_angle.sin();
    let start_weight = start_turn / spread;
    let end_weight = end_turn / spread;
    let x = blend(start.0, end.0, start_weight, end_weight);
    let y = blend(start.1, end.1, start_weight, end_weight);
    let z = blend(start.2, end.2, start_weight, end_weight);
    location_of((x, y, z))
}

/// Fast at the start and slow at the end, the way a line is drawn by hand.
fn eased_of(progress: f64) -> f64 {
    let left = 1.0 - progress;
    let left_cubed = left.powi(3);
    1.0 - left_cubed
}

fn other_end_of(route: &Route, city_id: &str) -> Option<&'static str> {
    if route.from_id == city_id {
        return Some(route.to_id);
    }
    if route.to_id == city_id {
        return Some(route.from_id);
    }
    None
}

fn city_of(cities: &[RouteCity], city_id: &str) -> Option<RouteCity> {
    let found = cities.iter().find(|city| city.id == city_id);
    found.copied()
}

fn destinations_of(city_id: &str, cities: &[RouteCity], routes: &[Route]) -> Vec<RouteCity> {
    let mut destinations = Vec::new();
    for route in routes {
        let Some(other_id) = other_end_of(route, city_id) else {
            continue;
        };
        let Some(other) = city_of(cities, other_id) else {
            continue;
        };
        destinations.push(other);
    }
    destinations
}

fn arcs_of(hub: Option<RouteCity>, destinations: &[RouteCity], progress: f64) -> Vec<GlobeArc> {
    let Some(hub) = hub else {
        return Vec::new();
    };
    if progress < FIRST_STROKE {
        return Vec::new();
    }
    let share = eased_of(progress);
    let mut arcs = Vec::new();
    for destination in destinations {
        let to = point_along(hub.location, destination.location, share);
        let arc = GlobeArc {
            from: hub.location,
            to,
        };
        arcs.push(arc);
    }
    arcs
}

fn marker_size_of(is_hub: bool) -> f64 {
    if is_hub {
        return HUB_MARKER;
    }
    CITY_MARKER
}

fn markers_of(cities: &[RouteCity], hub_id: &str) -> Vec<GlobeMarker> {
    let mut markers = Vec::new();
    for city in cities {
        let is_hub = city.id == hub_id;
        let size = marker_size_of(is_hub);
        let label = city.name.to_string();
        let marker = GlobeMarker {
            location: city.location,
            size: Some(size),
            label: Some(label),
        };
        markers.push(marker);
    }
    markers
}

fn start_of(should_reduce_motion: bool) -> f64 {
    if should_reduce_motion {
        return 1.0;
    }
    0.0
}

fn lead_of(is_fresh: bool) -> u64 {
    if is_fresh {
        return TURN_LEAD_MS;
    }
    0
}

fn grown(drawing: Drawing, elapsed: f64) -> Drawing {
    let step = elapsed / DRAW_MS;
    let further = drawing.progress + step;
    let progress = further.min(1.0);
    Drawing {
        hub_id: drawing.hub_id,
        progress,
    }
}

/// The drawing of the hub in front: a new hub draws its routes again from
/// the start, as React resets the state while rendering.
fn current_drawing_of(kept: Drawing, hub_id: &'static str, should_reduce_motion: bool) -> Drawing {
    let is_same_hub = kept.hub_id == hub_id;
    if is_same_hub {
        return kept;
    }
    let progress = start_of(should_reduce_motion);
    Drawing { hub_id, progress }
}

fn is_drawing_of(is_active: bool, is_drawn: bool, is_new_hub: bool) -> bool {
    let is_unfinished = !is_drawn;
    let is_on_hub = !is_new_hub;
    let can_draw = is_active && is_unfinished;
    can_draw && is_on_hub
}

fn is_fresh_of(drawing: &Drawing) -> bool {
    drawing.progress == 0.0
}

fn route_count_of(count: usize) -> String {
    if count == 0 {
        return "No route".to_string();
    }
    if count == 1 {
        return "1 route".to_string();
    }
    format!("{count} routes")
}

fn focus_of(is_held: bool, hub: Option<RouteCity>) -> Option<GlobeLocation> {
    if !is_held {
        return None;
    }
    hub.map(|city| city.location)
}

fn dot_of(is_picked: bool) -> &'static str {
    if is_picked {
        return "bg-primary";
    }
    "bg-foreground/20"
}

fn picked_row_of(is_picked: bool) -> &'static str {
    if is_picked {
        return PICKED_ROW;
    }
    ""
}

fn is_arrow(key: &str) -> bool {
    ARROW_KEYS.contains(&key)
}

fn globe_label_of(title: &str, hub: Option<RouteCity>) -> String {
    let Some(hub) = hub else {
        return String::new();
    };
    format!("Globe of {title}, {} in front", hub.name)
}

fn page_time_ms() -> f64 {
    let performance = window().performance();
    performance.map_or(0.0, |clock| clock.now())
}

type FrameSlot = StoredValue<Option<AnimationFrameRequestHandle>>;

/// Grows the drawing on the page's next frame, by the time since
/// `last_time`, and asks for the frame after.
fn request_draw(drawing: RwSignal<Drawing>, frame: FrameSlot, last_time: f64) {
    let requested = request_animation_frame_with_handle(move || draw(drawing, frame, last_time));
    frame.try_set_value(requested.ok());
}

fn draw(drawing: RwSignal<Drawing>, frame: FrameSlot, last_time: f64) {
    let now = page_time_ms();
    let since_last_frame = now - last_time;
    let elapsed = since_last_frame.max(0.0);
    drawing.try_update(|current| *current = grown(*current, elapsed));
    request_draw(drawing, frame, now);
}

fn begin_drawing(drawing: RwSignal<Drawing>, frame: FrameSlot) {
    let started_at = page_time_ms();
    request_draw(drawing, frame, started_at);
}

/// Stops waiting for the frame the drawing asked for.
fn cancel_frame(frame: FrameSlot) {
    let requested = frame.try_update_value(Option::take).flatten();
    let Some(handle) = requested else {
        return;
    };
    handle.cancel();
}

/// The globe takes its arcs as a prop, so the growing end of a route is
/// state. This layer holds it alone: while a route draws, nothing but the
/// globe renders, and once it is drawn nothing runs.
#[component]
fn RouteLayer(
    #[prop(into)] hub_id: Signal<&'static str>,
    cities: Vec<RouteCity>,
    #[prop(into)] destinations: Signal<Vec<RouteCity>>,
    /// False once a person turns the globe by hand: it stays where they
    /// left it until a city is picked.
    #[prop(into)]
    is_held: Signal<bool>,
    /// Nothing is drawn while the card is off screen or the tab is hidden.
    #[prop(into)]
    is_active: Signal<bool>,
    #[prop(into)] label: Signal<String>,
) -> impl IntoView {
    let should_reduce_motion = use_prefers_reduced_motion();
    let cities = StoredValue::new(cities);
    let first_hub_id = hub_id.get_untracked();
    let first_drawing = Drawing {
        hub_id: first_hub_id,
        progress: 1.0,
    };
    let kept = RwSignal::new(first_drawing);
    let frame = StoredValue::new(None::<AnimationFrameRequestHandle>);
    let drawing = Memo::new(move |_| {
        let stored = kept.get();
        let current_hub_id = hub_id.get();
        let reduces_motion = should_reduce_motion.get();
        current_drawing_of(stored, current_hub_id, reduces_motion)
    });
    let kept_hub_id = Memo::new(move |_| kept.with(|stored| stored.hub_id));
    let is_drawing = Memo::new(move |_| {
        let current_hub_id = hub_id.get();
        let is_new_hub = kept_hub_id.get() != current_hub_id;
        let is_drawn = drawing.with(|shown| shown.progress >= 1.0);
        let is_active_now = is_active.get();
        is_drawing_of(is_active_now, is_drawn, is_new_hub)
    });
    // A new hub starts its routes again: the kept drawing catches up with
    // the one shown, as React's state set while rendering does.
    Effect::new(move |_| {
        let shown = drawing.get();
        let is_kept = kept.with_untracked(|stored| *stored == shown);
        if is_kept {
            return;
        }
        kept.set(shown);
    });
    // Effects run after mount, and never on the server.
    Effect::new(move |_| {
        let should_draw = is_drawing.get();
        kept_hub_id.track();
        if !should_draw {
            return;
        }
        let is_fresh = kept.with_untracked(is_fresh_of);
        let lead_ms = lead_of(is_fresh);
        let lead = start_timeout(move || begin_drawing(kept, frame), lead_ms);
        on_cleanup(move || {
            lead.clear();
            cancel_frame(frame);
        });
    });
    let markers = Memo::new(move |_| {
        let current_hub_id = hub_id.get();
        cities.with_value(|all| markers_of(all, current_hub_id))
    });
    let arcs = Memo::new(move |_| {
        let current_hub_id = hub_id.get();
        let hub = cities.with_value(|all| city_of(all, current_hub_id));
        let progress = drawing.with(|shown| shown.progress);
        destinations.with(|all| arcs_of(hub, all, progress))
    });
    let focus = Memo::new(move |_| {
        let held = is_held.get();
        let current_hub_id = hub_id.get();
        let hub = cities.with_value(|all| city_of(all, current_hub_id));
        focus_of(held, hub)
    });
    view! { <Globe markers=markers arcs=arcs focus=focus auto_rotate=false label=label /> }
}

/// One city of the list: picking it turns the globe to it and draws its
/// routes.
fn city_row(
    city: RouteCity,
    route_count: String,
    selected_id: Signal<&'static str>,
    pressed_id: Signal<Option<&'static str>>,
    on_pick: Callback<&'static str>,
) -> impl IntoView {
    let is_picked = move || selected_id.get() == city.id;
    let is_pressed = move || pressed_id.get() == Some(city.id);
    let row_class = move || {
        let picked = picked_row_of(is_picked());
        let pressed = pressed_quiet_of(is_pressed());
        cn(&[ROW, picked, pressed])
    };
    let dot_class = move || {
        let dot = dot_of(is_picked());
        cn(&["size-2 shrink-0 rounded-full", dot])
    };
    let aria_pressed = move || is_picked().to_string();
    view! {
        <li>
            <button
                type="button"
                aria-pressed=aria_pressed
                on:click=move |_| on_pick.run(city.id)
                class=row_class
            >
                <span aria-hidden="true" class=dot_class></span>
                <span class="min-w-0 flex-1 truncate @max-2xs:contents">
                    <span class="font-medium @max-2xs:col-start-2 @max-2xs:row-start-1 @max-2xs:truncate">
                        {city.name}
                    </span>
                    <span class="text-muted-foreground @max-2xs:col-[2/4] @max-2xs:row-start-2 @max-2xs:truncate @max-2xs:text-xs">
                        <span class="@max-2xs:hidden">", "</span>
                        {city.country}
                    </span>
                </span>
                <span class="text-muted-foreground text-xs tabular-nums @max-2xs:col-start-3 @max-2xs:row-start-1">
                    {route_count}
                </span>
            </button>
        </li>
    }
}

/// A card with a globe and the list of its cities: picking a city turns
/// the globe to it and draws its routes outwards. A person who turns the
/// globe by hand keeps it where they leave it until a city is picked
/// again.
#[component]
fn RouteGlobe(
    #[prop(into)] title: String,
    cities: Vec<RouteCity>,
    routes: Vec<Route>,
    #[prop(into)] selected_id: Signal<&'static str>,
    on_select: Callback<&'static str>,
    /// Says the routes are made up. Leave it out for real ones.
    #[prop(into, optional)]
    note: Option<String>,
    /// The city a demonstration picks, shown held down.
    #[prop(into)]
    pressed_id: Signal<Option<&'static str>>,
) -> impl IntoView {
    let card_ref = NodeRef::<Div>::new();
    let title_id = StoredValue::new(use_id());
    let title = StoredValue::new(title);
    let note = StoredValue::new(note);
    let is_in_view = use_in_view(card_ref, IN_VIEW_AMOUNT);
    let is_visible = use_document_visible();
    let has_appeared = RwSignal::new(false);
    let released_id = RwSignal::new(None::<&'static str>);
    let cities = StoredValue::new(cities);
    let routes = StoredValue::new(routes);
    // The globe is set up the first time the card shows.
    Effect::new(move |_| {
        let is_seen = is_in_view.get();
        let has_shown = has_appeared.get_untracked();
        let is_first_sight = is_seen && !has_shown;
        if is_first_sight {
            has_appeared.set(true);
        }
    });
    let is_on_screen = Signal::derive(move || {
        let is_seen = is_in_view.get();
        let is_tab_shown = is_visible.get();
        is_seen && is_tab_shown
    });
    let is_held = Signal::derive(move || {
        let released = released_id.get();
        let selected = selected_id.get();
        released != Some(selected)
    });
    let hub = Memo::new(move |_| {
        let current = selected_id.get();
        cities.with_value(|all| city_of(all, current))
    });
    let has_hub = Memo::new(move |_| hub.with(Option::is_some));
    let destinations = Memo::new(move |_| {
        let current = selected_id.get();
        cities.with_value(|all| routes.with_value(|links| destinations_of(current, all, links)))
    });
    let globe_label = Signal::derive(move || {
        let current = hub.get();
        title.with_value(|text| globe_label_of(text, current))
    });
    let pick = Callback::new(move |city_id: &'static str| {
        released_id.set(None);
        on_select.run(city_id);
    });
    // A person who turns the globe by hand keeps it where they leave it,
    // until a city is picked again.
    let let_go = move || {
        let selected = selected_id.get_untracked();
        released_id.set(Some(selected));
    };
    // The globe turns on this same key press; letting go only clears its
    // focus, which leaves that turn going.
    let let_go_on_arrow_turn = move |event: ev::KeyboardEvent| {
        let key = event.key();
        let is_arrow_key = is_arrow(&key);
        let is_first_turn = is_arrow_key && is_held.get_untracked();
        if is_first_turn {
            let_go();
        }
    };
    let body = move || {
        let labelled_by = title_id.get_value();
        let rows = cities.with_value(|all| {
            all.iter()
                .map(|city| {
                    let destinations =
                        routes.with_value(|links| destinations_of(city.id, all, links));
                    let count = destinations.len();
                    let route_count = route_count_of(count);
                    city_row(*city, route_count, selected_id, pressed_id, pick)
                })
                .collect_view()
        });
        let card = view! {
            <Card
                attr:role="group"
                attr:aria-labelledby=labelled_by
                class="@container w-full gap-4 p-5"
            >
                <div class="flex items-baseline justify-between gap-3">
                    <h3 id=title_id.get_value() class="text-sm font-medium">
                        {title.get_value()}
                    </h3>
                    {note.get_value().map(|text| view! { <SampleNote text=text /> })}
                </div>
                <div class="flex flex-col gap-4 @sm:flex-row @sm:items-center">
                    <div
                        on:pointerdown=move |_| let_go()
                        on:keydown=let_go_on_arrow_turn
                        class="relative mx-auto aspect-square w-full max-w-[15rem] shrink-0 @sm:mx-0 @sm:w-44 @lg:w-56"
                    >
                        <div
                            aria-hidden="true"
                            class="bg-foreground/[0.04] absolute inset-[10%] rounded-full"
                        ></div>
                        <Show when=move || has_appeared.get()>
                            <RouteLayer
                                hub_id=selected_id
                                cities=cities.get_value()
                                destinations=destinations
                                is_held=is_held
                                is_active=is_on_screen
                                label=globe_label
                            />
                        </Show>
                    </div>
                    <ul class="flex min-w-0 flex-1 flex-col gap-0.5">{rows}</ul>
                </div>
            </Card>
        };
        card.add_any_attr(node_ref(card_ref))
    };
    view! { <Show when=move || has_hub.get()>{body()}</Show> }
}

const CITIES: [RouteCity; 6] = [
    RouteCity {
        id: "kinshasa",
        name: "Kinshasa",
        country: "DR Congo",
        location: (-4.44, 15.27),
    },
    RouteCity {
        id: "lisbon",
        name: "Lisbon",
        country: "Portugal",
        location: (38.72, -9.14),
    },
    RouteCity {
        id: "lagos",
        name: "Lagos",
        country: "Nigeria",
        location: (6.52, 3.38),
    },
    RouteCity {
        id: "new-york",
        name: "New York",
        country: "United States",
        location: (40.71, -74.01),
    },
    RouteCity {
        id: "sao-paulo",
        name: "São Paulo",
        country: "Brazil",
        location: (-23.55, -46.63),
    },
    RouteCity {
        id: "dubai",
        name: "Dubai",
        country: "United Arab Emirates",
        location: (25.2, 55.27),
    },
];

const ROUTES: [Route; 10] = [
    Route {
        from_id: "kinshasa",
        to_id: "lagos",
    },
    Route {
        from_id: "kinshasa",
        to_id: "lisbon",
    },
    Route {
        from_id: "kinshasa",
        to_id: "dubai",
    },
    Route {
        from_id: "kinshasa",
        to_id: "sao-paulo",
    },
    Route {
        from_id: "lisbon",
        to_id: "new-york",
    },
    Route {
        from_id: "lisbon",
        to_id: "lagos",
    },
    Route {
        from_id: "lisbon",
        to_id: "dubai",
    },
    Route {
        from_id: "lagos",
        to_id: "sao-paulo",
    },
    Route {
        from_id: "lagos",
        to_id: "dubai",
    },
    Route {
        from_id: "new-york",
        to_id: "sao-paulo",
    },
];

const FIRST_CITY_ID: &str = "kinshasa";

fn announcement_of(city_id: &str) -> String {
    let Some(city) = city_of(&CITIES, city_id) else {
        return String::new();
    };
    let destinations = destinations_of(city_id, &CITIES, &ROUTES);
    let names: Vec<&str> = destinations
        .iter()
        .map(|destination| destination.name)
        .collect();
    let destination_count = destinations.len();
    let count = route_count_of(destination_count);
    let list = names.join(", ");
    format!("{} in front, {count}: {list}", city.name)
}

/// A globe of freight routes beside its cities: picking a city turns the
/// globe to it and draws its routes outwards. The demonstration picks
/// Lagos, Dubai and New York, then comes back to Kinshasa.
#[component]
pub fn Card12() -> impl IntoView {
    let selected_id = RwSignal::new(FIRST_CITY_ID);
    let (pressed, press) = use_press::<&'static str>();
    let steps = vec![
        AutoplayStep::new(2600.0, move || press.run("lagos")),
        AutoplayStep::new(PRESS_LEAD, move || selected_id.set("lagos")),
        AutoplayStep::new(3400.0, move || press.run("dubai")),
        AutoplayStep::new(PRESS_LEAD, move || selected_id.set("dubai")),
        AutoplayStep::new(3400.0, move || press.run("new-york")),
        AutoplayStep::new(PRESS_LEAD, move || selected_id.set("new-york")),
        AutoplayStep::new(3400.0, move || press.run(FIRST_CITY_ID)),
        AutoplayStep::new(PRESS_LEAD, move || selected_id.set(FIRST_CITY_ID)),
    ];
    let options = AutoplayOptions::new().loop_after(800.0);
    let demo = use_card_demo(steps, options);
    let select = Callback::new(move |city_id: &'static str| selected_id.set(city_id));
    let announcement = Signal::derive(move || {
        let current = selected_id.get();
        let message = announcement_of(current);
        let is_silent = demo.is_autoplaying.get();
        spoken_unless(is_silent, &message).to_string()
    });
    view! {
        <div node_ref=demo.node_ref class="min-h-[18.75rem] w-full max-w-[36rem]">
            <RouteGlobe
                title="Freight routes"
                cities=CITIES.to_vec()
                routes=ROUTES.to_vec()
                selected_id=selected_id
                on_select=select
                note="Illustrative"
                pressed_id=pressed
            />
            <LiveRegion message=announcement />
        </div>
    }
}
