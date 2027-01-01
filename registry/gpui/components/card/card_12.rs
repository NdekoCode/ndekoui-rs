use std::f64::consts::PI;

use gpui::{Empty, KeyDownEvent, Role};
use ndekoui_gpui::html;
use ndekoui_gpui::html::WebKey;
use ndekoui_gpui::motion::{InViewOptions, use_in_view_within};
use ndekoui_gpui::prelude::*;
use ndekoui_gpui::time::{Frames, wait_ms};
use ndekoui_gpui::visibility::use_document_visible;

use crate::components::core::globe::{Globe, GlobeArc, GlobeLocation, GlobeMarker};
use crate::components::hooks::use_autoplay::{AutoplayOptions, AutoplayStep};
use crate::components::lib::demonstration::{
    PRESS_LEAD_MS, pressed_quiet_of, spoken_unless, use_press,
};
use crate::components::ui::card::Card;
use crate::components::ui::live_region::LiveRegion;

use super::parts::sample_note::SampleNote;
use super::parts::use_card_demo::use_card_demo;

#[derive(Clone, Copy, Debug, PartialEq)]
struct RouteCity {
    id: &'static str,
    name: &'static str,
    country: &'static str,
    location: GlobeLocation,
}

#[derive(Clone, Copy, Debug, PartialEq)]
struct Route {
    from_id: &'static str,
    to_id: &'static str,
}

type Vector = (f64, f64, f64);

#[derive(Clone, Copy, Debug, PartialEq)]
struct Drawing {
    hub_id: &'static str,
    progress: f64,
}

const DRAW_MS: f64 = 900.0;

const TURN_LEAD_MS: u64 = 520;

const FIRST_STROKE: f64 = 0.04;

const SAME_PLACE: f64 = 0.0001;

const HUB_MARKER: f64 = 0.075;

const CITY_MARKER: f64 = 0.045;

const IN_VIEW_AMOUNT: f64 = 0.3;

const HALF_TURN_DEG: f64 = 180.0;

fn row_look() -> Look {
    Look::new()
        .flex()
        .h_10()
        .w_full()
        .cursor_pointer()
        .items_center()
        .gap_2p5()
        .rounded(theme().radius_lg)
        .px_2p5()
        .text_left()
        .text_size(px(13.0))
        .transition(Moves::COLORS | Moves::MOVE, 150, Curve::OutStrong)
        .hover(|look| look.bg(theme().foreground.opacity(0.04)))
        .focus_visible(|look| look.ring(px(3.0), theme().ring.opacity(0.25)))
        .active(|look| look.scale(0.98))
        .below_container(px(288.0), |look| look.items_start().py(px(2.0)))
}

fn picked_row_look() -> Look {
    Look::new()
        .bg(theme().foreground.opacity(0.06))
        .hover(|look| look.bg(theme().foreground.opacity(0.06)))
}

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

fn arcs_of(hub: RouteCity, destinations: &[RouteCity], progress: f64) -> Vec<GlobeArc> {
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

fn route_count_of(count: usize) -> String {
    if count == 0 {
        return "No route".to_string();
    }
    if count == 1 {
        return "1 route".to_string();
    }
    format!("{count} routes")
}

fn route_count_for(city_id: &str, cities: &[RouteCity], routes: &[Route]) -> String {
    let destinations = destinations_of(city_id, cities, routes);
    let count = destinations.len();
    route_count_of(count)
}

fn focus_of(is_held: bool, hub: RouteCity) -> Option<GlobeLocation> {
    if is_held {
        return Some(hub.location);
    }
    None
}

fn dot_of(is_picked: bool) -> Look {
    if is_picked {
        return Look::new().bg(theme().primary);
    }
    Look::new().bg(theme().foreground.opacity(0.2))
}

fn picked_row_of(is_picked: bool) -> Look {
    if is_picked {
        return picked_row_look();
    }
    Look::new()
}

fn is_arrow(key: &WebKey) -> bool {
    matches!(
        key,
        WebKey::ArrowLeft | WebKey::ArrowRight | WebKey::ArrowUp | WebKey::ArrowDown
    )
}

async fn draw_routes(kept: Signal<Drawing>, lead_ms: u64) {
    wait_ms(lead_ms).await;
    let mut frames = Frames::start();
    let mut last_time = 0.0;
    while let Some(time) = frames.next().await {
        let since_last_frame = time - last_time;
        let elapsed = since_last_frame.max(0.0);
        last_time = time;
        let current = *kept.peek();
        let next = grown(current, elapsed);
        kept.set(next);
        let is_drawn = next.progress >= 1.0;
        if is_drawn {
            break;
        }
    }
}

struct RouteLayer {
    key: Key,
    hub: RouteCity,
    cities: Vec<RouteCity>,
    destinations: Vec<RouteCity>,
    is_held: bool,
    is_active: bool,
    label: String,
}

component!(RouteLayer);

impl RouteLayer {
    #[track_caller]
    pub fn new(hub: RouteCity, cities: Vec<RouteCity>, destinations: Vec<RouteCity>) -> Self {
        Self {
            key: Key::here(),
            hub,
            cities,
            destinations,
            is_held: false,
            is_active: false,
            label: String::new(),
        }
    }

    pub fn is_held(mut self, is_held: bool) -> Self {
        self.is_held = is_held;
        self
    }

    pub fn is_active(mut self, is_active: bool) -> Self {
        self.is_active = is_active;
        self
    }

    pub fn label(mut self, label: impl Into<String>) -> Self {
        self.label = label.into();
        self
    }
}

impl RenderOnce for RouteLayer {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            hub,
            cities,
            destinations,
            is_held,
            is_active,
            label,
            ..
        } = self;

        let should_reduce_motion = use_prefers_reduced_motion(window, cx);
        let first_hub_id = hub.id;
        let kept = use_signal(window, cx, move || Drawing {
            hub_id: first_hub_id,
            progress: 1.0,
        });
        let running = use_signal(window, cx, || None::<Task>);
        let reduces_motion = should_reduce_motion();
        let stored = kept();
        let drawing = current_drawing_of(stored, hub.id, reduces_motion);
        let kept_hub_id = stored.hub_id;
        let is_new_hub = kept_hub_id != hub.id;
        let is_drawn = drawing.progress >= 1.0;
        let is_drawing = is_drawing_of(is_active, is_drawn, is_new_hub);
        use_reactive_effect(window, cx, (drawing,), {
            let kept = kept.clone();
            move |(drawing,)| {
                let is_kept = *kept.peek() == drawing;
                if is_kept {
                    return;
                }
                kept.set(drawing);
            }
        });
        use_reactive_effect(
            window,
            cx,
            (is_drawing, kept_hub_id),
            move |(is_drawing, _)| {
                let earlier = std::mem::take(&mut *running.write());
                if let Some(earlier) = earlier {
                    earlier.cancel();
                }
                if !is_drawing {
                    return;
                }
                let kept_progress = kept.peek().progress;
                let is_fresh = kept_progress == 0.0;
                let lead_ms = lead_of(is_fresh);
                let task = spawn(draw_routes(kept, lead_ms));
                running.set(Some(task));
            },
        );
        let markers = markers_of(&cities, hub.id);
        let arcs = arcs_of(hub, &destinations, drawing.progress);
        let focus = focus_of(is_held, hub);
        Globe::new()
            .markers(markers)
            .arcs(arcs)
            .focus(focus)
            .auto_rotate(false)
            .label(label)
    }
}

struct CityRow {
    key: Key,
    city: RouteCity,
    route_count: String,
    is_picked: bool,
    is_pressed: bool,
    on_pick: EventHandler<&'static str>,
}

component!(CityRow);

impl CityRow {
    #[track_caller]
    pub fn new(city: RouteCity) -> Self {
        Self {
            key: Key::here(),
            city,
            route_count: String::new(),
            is_picked: false,
            is_pressed: false,
            on_pick: Callback::new(|_| {}),
        }
    }

    pub fn route_count(mut self, route_count: impl Into<String>) -> Self {
        self.route_count = route_count.into();
        self
    }

    pub fn is_picked(mut self, is_picked: bool) -> Self {
        self.is_picked = is_picked;
        self
    }

    pub fn is_pressed(mut self, is_pressed: bool) -> Self {
        self.is_pressed = is_pressed;
        self
    }

    pub fn on_pick(mut self, on_pick: impl Fn(&'static str) + 'static) -> Self {
        self.on_pick = Callback::new(on_pick);
        self
    }
}

impl RenderOnce for CityRow {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self {
            city,
            route_count,
            is_picked,
            is_pressed,
            on_pick,
            ..
        } = self;

        let picked = picked_row_of(is_picked);
        let pressed = pressed_quiet_of(is_pressed);
        let own_row_look = cn([row_look(), picked, pressed]);
        let dot = dot_of(is_picked);
        let dot_look = cn([
            Look::new()
                .size_2()
                .flex_shrink_0()
                .rounded_full()
                .below_container(px(288.0), |look| look.mt_1p5()),
            dot,
        ]);
        div().child(
            html::button()
                .look(own_row_look)
                .aria_pressed(is_picked)
                .on_click({
                    let city = city.clone();
                    move |_| on_pick.call(city.id)
                })
                .child(div().look(dot_look).data("aria-hidden", true))
                .child(
                    div()
                        .look(
                            Look::new()
                                .flex()
                                .min_w_0()
                                .flex_1()
                                .below_container(px(288.0), |look| look.flex_col()),
                        )
                        .child(
                            div()
                                .look(
                                    Look::new()
                                        .font_weight(FontWeight::MEDIUM)
                                        .below_container(px(288.0), |look| look.truncate()),
                                )
                                .child(city.name),
                        )
                        .child(
                            div()
                                .look(
                                    Look::new()
                                        .text_color(theme().muted_foreground)
                                        .flex()
                                        .min_w_0()
                                        .below_container(px(288.0), |look| {
                                            look.text_xs().line_height(rems(1.0))
                                        }),
                                )
                                .child(
                                    div()
                                        .look(
                                            Look::new()
                                                .below_container(px(288.0), |look| look.hidden()),
                                        )
                                        .child(", "),
                                )
                                .child(
                                    div()
                                        .look(Look::new().min_w_0().truncate())
                                        .child(city.country),
                                ),
                        ),
                )
                .child(
                    div()
                        .look(
                            Look::new()
                                .text_color(theme().muted_foreground)
                                .text_xs()
                                .line_height(rems(1.0))
                                .tabular()
                                .below_container(px(288.0), |look| look.mt_0p5()),
                        )
                        .child(route_count),
                ),
        )
    }
}

fn let_go(released_id: Signal<Option<&'static str>>, selected_id: &'static str) {
    released_id.set(Some(selected_id));
}

fn pick_city(
    released_id: Signal<Option<&'static str>>,
    on_select: EventHandler<&'static str>,
    city_id: &'static str,
) {
    released_id.set(None);
    on_select.call(city_id);
}

struct RouteGlobe {
    key: Key,
    title: String,
    cities: Vec<RouteCity>,
    routes: Vec<Route>,
    selected_id: &'static str,
    on_select: EventHandler<&'static str>,
    note: Option<String>,
    pressed_id: Option<&'static str>,
}

component!(RouteGlobe);

impl RouteGlobe {
    #[track_caller]
    pub fn new(cities: Vec<RouteCity>, routes: Vec<Route>) -> Self {
        Self {
            key: Key::here(),
            title: String::new(),
            cities,
            routes,
            selected_id: "",
            on_select: Callback::new(|_| {}),
            note: None,
            pressed_id: None,
        }
    }

    pub fn title(mut self, title: impl Into<String>) -> Self {
        self.title = title.into();
        self
    }

    pub fn selected_id(mut self, selected_id: &'static str) -> Self {
        self.selected_id = selected_id;
        self
    }

    pub fn on_select(mut self, on_select: impl Fn(&'static str) + 'static) -> Self {
        self.on_select = Callback::new(on_select);
        self
    }

    pub fn note(mut self, note: impl Into<String>) -> Self {
        self.note = Some(note.into());
        self
    }

    pub fn pressed_id(mut self, pressed_id: &'static str) -> Self {
        self.pressed_id = Some(pressed_id);
        self
    }
}

impl RenderOnce for RouteGlobe {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            title,
            cities,
            routes,
            selected_id,
            on_select,
            note,
            pressed_id,
            ..
        } = self;

        let view_options = InViewOptions {
            amount: IN_VIEW_AMOUNT,
            ..InViewOptions::default()
        };
        let view = use_in_view_within(window, cx, view_options);
        let is_visible = use_document_visible(window, cx);
        let has_appeared = use_hook(window, cx, || CopyValue::new(false));
        let released_id = use_signal(window, cx, || None::<&'static str>);
        let is_seen = view.is_in_view();
        let has_shown = *has_appeared.peek();
        let is_first_sight = is_seen && !has_shown;
        if is_first_sight {
            has_appeared.set(true);
        }
        let shows_globe = *has_appeared.peek();
        let is_tab_shown = is_visible();
        let is_on_screen = is_seen && is_tab_shown;
        let is_held = released_id() != Some(selected_id);
        let Some(hub) = city_of(&cities, selected_id) else {
            return Empty.into_any_element();
        };
        let destinations = destinations_of(selected_id, &cities, &routes);
        let globe_label = format!("Globe of {title}, {} in front", hub.name);
        let let_go_on_arrow_turn = {
            let is_held = is_held.clone();
            let released_id = released_id.clone();
            let selected_id = selected_id;
            move |event: KeyDownEvent| {
                let key = html::key_of(&event);
                let is_arrow_key = is_arrow(&key);
                let is_first_turn = is_arrow_key && is_held;
                if is_first_turn {
                    let_go(released_id, selected_id);
                }
            }
        };
        let pick = {
            let released_id = released_id.clone();
            move |city_id: &'static str| pick_city(released_id, on_select.clone(), city_id)
        };
        Card::new()
            .look(Look::new().container().w_full().gap_4().p_5())
            .role(Role::Group)
            .aria_label(title.clone())
            .child(view.probe())
            .child(
                div()
                    .look(
                        Look::new()
                            .flex()
                            .items_baseline()
                            .justify_between()
                            .gap_3(),
                    )
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .text_sm()
                                    .line_height(rems(1.25))
                                    .font_weight(FontWeight::MEDIUM),
                            )
                            .child(title),
                    )
                    .when_some(note, |parent, text| {
                        parent.child(SampleNote::new().text(text))
                    }),
            )
            .child(
                div()
                    .look(
                        Look::new()
                            .flex()
                            .flex_col()
                            .gap_4()
                            .at_container(px(384.0), |look| look.flex_row().items_center()),
                    )
                    .child(
                        html::tag()
                            .look(
                                Look::new()
                                    .relative()
                                    .mx_auto()
                                    .aspect_square()
                                    .w_full()
                                    .max_w(rems(15.0))
                                    .flex_shrink_0()
                                    .at_container(px(384.0), |look| look.mx_0().w(rems(11.0)))
                                    .at_container(px(512.0), |look| look.w_56()),
                            )
                            .on_pointer_down(move |_| let_go(released_id, selected_id))
                            .on_key_down(let_go_on_arrow_turn)
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .bg(theme().foreground.opacity(0.04))
                                            .absolute()
                                            .inset(relative(0.1))
                                            .rounded_full(),
                                    )
                                    .data("aria-hidden", true),
                            )
                            .when(shows_globe, |parent| {
                                parent.child(
                                    RouteLayer::new(hub, cities.clone(), destinations)
                                        .is_held(is_held)
                                        .is_active(is_on_screen)
                                        .label(globe_label),
                                )
                            }),
                    )
                    .child(
                        div()
                            .look(Look::new().flex().min_w_0().flex_1().flex_col().gap_0p5())
                            .role(Role::List)
                            .children(cities.iter().copied().map(|city| {
                                CityRow::new(city)
                                    .key(city.id)
                                    .route_count(route_count_for(city.id, &cities, &routes))
                                    .is_picked(city.id == hub.id)
                                    .is_pressed(pressed_id == Some(city.id))
                                    .on_pick(pick.clone())
                            })),
                    ),
            )
            .into_any_element()
    }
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

pub struct Card12 {
    key: Key,
}

component!(Card12);
ndekoui_gpui::default_new!(Card12);

#[allow(dead_code)]
impl Card12 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Card12 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let selected_id = use_signal(window, cx, || FIRST_CITY_ID);
        let (pressed, press) = use_press::<&'static str>(window, cx);
        let demo = use_card_demo(
            window,
            cx,
            vec![
                AutoplayStep::new(2600.0, {
                    let press = press.clone();
                    move || press.call("lagos")
                }),
                AutoplayStep::new(PRESS_LEAD, {
                    let selected_id = selected_id.clone();
                    move || selected_id.set("lagos")
                }),
                AutoplayStep::new(3400.0, {
                    let press = press.clone();
                    move || press.call("dubai")
                }),
                AutoplayStep::new(PRESS_LEAD, {
                    let selected_id = selected_id.clone();
                    move || selected_id.set("dubai")
                }),
                AutoplayStep::new(3400.0, {
                    let press = press.clone();
                    move || press.call("new-york")
                }),
                AutoplayStep::new(PRESS_LEAD, {
                    let selected_id = selected_id.clone();
                    move || selected_id.set("new-york")
                }),
                AutoplayStep::new(3400.0, move || press.call(FIRST_CITY_ID)),
                AutoplayStep::new(PRESS_LEAD, {
                    let selected_id = selected_id.clone();
                    move || selected_id.set(FIRST_CITY_ID)
                }),
            ],
            AutoplayOptions::new().loop_after(800.0),
        );
        let current = selected_id();
        let message = announcement_of(current);
        let is_silent = demo.is_autoplaying();
        let announcement = spoken_unless(is_silent, &message).to_string();
        div()
            .look(cn([
                Look::new().min_h(rems(18.75)).w_full().max_w(rems(36.0)),
                Look::new().min_h(demo.kept.min_height()),
            ]))
            .child(
                RouteGlobe::new(CITIES.to_vec(), ROUTES.to_vec())
                    .title("Freight routes")
                    .selected_id(current)
                    .on_select(move |city_id: &'static str| selected_id.set(city_id))
                    .note("Illustrative")
                    .when_some(pressed(), |parent, pressed_id| {
                        parent.pressed_id(pressed_id)
                    }),
            )
            .child(LiveRegion::new().message(announcement))
            .child(demo.autoplay.probe())
            .child(demo.kept.probe())
    }
}
