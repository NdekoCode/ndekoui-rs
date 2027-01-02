use gpui::KeyDownEvent;
use ndekoui_gpui::css::css_length;
use ndekoui_gpui::frames::use_running_time;
use ndekoui_gpui::html::WebKey;
use ndekoui_gpui::prelude::*;
use ndekoui_gpui::{html, paint};

use crate::components::core::dotted_map::DottedMap;
use crate::components::core::motion_number::MotionNumber;
use crate::components::lib::agent_run::series_color_of;
use crate::components::lib::demonstration::pressed_quiet_of;

use super::data::{
    REGION_COUNT, REGIONS, ROUTES, Region, RegionId, Route, agent_of, index_of, region_of,
    route_between, touches_region,
};
use super::projection::{MapPoint, Share, arc_path_of, bend_of, point_of, share_of, view_box};
use super::session::{FLIGHT_MS, Flight, marker_press_of, pinned_line_of};

const RISE: Curve = Curve::Bezier(0.3333, 0.6667, 0.6667, 1.0);

const FALL: Curve = Curve::Bezier(0.3333, 0.0, 0.6667, 0.3333);

/// The light is whole between these shares of its flight.
const LIGHT_ARRIVES: f64 = 0.12;

const LIGHT_LEAVES: f64 = 0.86;

const NEAR_TOP: f64 = 0.35;

const DOT_SCALE_MIN: f64 = 0.75;

const DOT_SCALE_MAX: f64 = 1.35;

const DOT_SCALE_PER_RUN: f64 = 0.035;

fn route_line_look() -> Look {
    Look::new()
        .fill_none()
        .stroke_width(px(1.25))
        .transition(Moves::COLORS, 200, Curve::Default)
}

fn marker_look() -> Look {
    Look::new()
        .group("marker")
        .absolute()
        .size_6()
        .translate(relative(-0.5), relative(-0.5))
        .cursor_pointer()
        .rounded_full()
        .transition(Moves::MOVE | Moves::COLORS, 150, Curve::OutStrong)
        .hover(|look| look.z(10))
        .focus_visible(|look| {
            look.z(10)
                .ring(px(2.0), theme().ring)
                .ring_offset(px(2.0), theme().background)
        })
        .active(|look| look.scale(0.97))
        .when_data("pinned=true", |look| look.z(10))
}

fn dot_look() -> Look {
    Look::new()
        .bg(theme().primary)
        .size_3()
        .rounded_full()
        .transition(Moves::MOVE | Moves::SHADOW, 300, Curve::OutStrong)
}

fn landing_ring_look() -> Look {
    Look::new()
        .ring(px(1.0), theme().primary.opacity(0.6))
        .absolute()
        .size_3()
        .scale(2.6)
        .rounded_full()
        .opacity(0.0)
        .transition(Moves::MOVE | Moves::OPACITY, 700, Curve::OutStrong)
        .starting(|look| look.scale(1.0).opacity(1.0))
}

fn bubble_look() -> Look {
    Look::new()
        .surface_raised()
        .pointer_events_none()
        .absolute()
        .left_1_2()
        .z(10)
        .w_fit()
        .max_w_48()
        .rounded(theme().radius_lg)
        .px_2()
        .py_1()
        .text_left()
        .text_xs()
        .line_height(rems(1.0))
        .opacity(0.0)
        .transition(Moves::OPACITY, 100, Curve::Default)
        .group_hover("marker", |look| look.opacity(1.0))
        .group_focus_visible("marker", |look| look.opacity(1.0))
        .group_data("marker", "pinned=true", |look| look.opacity(1.0))
}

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

fn anchor_style_of(share: Share) -> Look {
    let left = percent_of(share.left);
    let top = percent_of(share.top);
    Look::new().left(css_length(&left)).top(css_length(&top))
}

fn clamp(value: f64, min: f64, max: f64) -> f64 {
    let at_least = value.max(min);
    at_least.min(max)
}

fn dot_style_of(runs: i32) -> Look {
    let grown = f64::from(runs) * DOT_SCALE_PER_RUN;
    let raw = DOT_SCALE_MIN + grown;
    let scale = clamp(raw, DOT_SCALE_MIN, DOT_SCALE_MAX);
    Look::new().scale(scale as f32)
}

fn dot_ring_of(is_pinned: bool) -> Look {
    if is_pinned {
        return Look::new().ring(px(4.0), theme().primary.opacity(0.25));
    }
    Look::new().ring(px(2.0), theme().card)
}

fn route_tone_of(is_lit: bool) -> Look {
    if is_lit {
        return Look::new().stroke(theme().primary.opacity(0.7));
    }
    Look::new().stroke(theme().foreground.opacity(0.2))
}

fn bubble_place_of(is_near_top: bool) -> Look {
    if is_near_top {
        return Look::new().top_full().mt_1();
    }
    Look::new().bottom_full().mb_1()
}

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

/// How much of the bend the light has taken: all of it halfway, none at both ends.
fn lift_at(progress: f64) -> f64 {
    let way = progress * 2.0;
    if way < 1.0 {
        return f64::from(RISE.ease(way as f32));
    }
    1.0 - f64::from(FALL.ease((way - 1.0) as f32))
}

fn light_place_at(flight: &Flight, progress: f64) -> Share {
    let from = place_of(flight.from);
    let to = place_of(flight.to);
    let bend = route_bend_of(flight);
    let lift = lift_at(progress);
    let along_x = (to.x - from.x) * progress;
    let along_y = (to.y - from.y) * progress;
    share_of(MapPoint {
        x: from.x + along_x + bend.x * lift,
        y: from.y + along_y + bend.y * lift,
    })
}

fn light_opacity_at(progress: f64) -> f32 {
    let arrival = progress / LIGHT_ARRIVES;
    let departure = (1.0 - progress) / (1.0 - LIGHT_LEAVES);
    let shown = arrival.min(departure);
    shown.clamp(0.0, 1.0) as f32
}

fn bubble_shift_of(share: Share) -> Look {
    let percent = share.left * 100.0;
    Look::new().translate_x(relative(-(percent as f32 / 100.0)))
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

fn route_look_of(route: &Route, selected_id: Option<RegionId>) -> Look {
    let is_lit = touches_region(route, selected_id);
    cn([route_line_look(), route_tone_of(is_lit)])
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

struct RouteLayer {
    key: Key,
    selected_id: Option<RegionId>,
}

component!(RouteLayer);

impl RouteLayer {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            selected_id: None,
        }
    }

    pub fn selected_id(mut self, selected_id: RegionId) -> Self {
        self.selected_id = Some(selected_id);
        self
    }
}

impl RenderOnce for RouteLayer {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { selected_id, .. } = self;

        paint::vector_in(&view_box())
            .look(
                Look::new()
                    .pointer_events_none()
                    .absolute()
                    .inset_0()
                    .size_full()
                    .overflow_visible(),
            )
            .shapes(ROUTES.iter().map(|route| {
                paint::path(&route_path_of(route))
                    .attribute("vector-effect", "non-scaling-stroke")
                    .look(route_look_of(route, selected_id))
            }))
    }
}

struct FlightLight {
    key: Key,
    flight: Flight,
    is_active: bool,
}

component!(FlightLight);

impl FlightLight {
    #[track_caller]
    pub fn new(flight: Flight) -> Self {
        Self {
            key: Key::here(),
            flight,
            is_active: false,
        }
    }

    pub fn is_active(mut self, is_active: bool) -> Self {
        self.is_active = is_active;
        self
    }
}

impl RenderOnce for FlightLight {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            flight, is_active, ..
        } = self;

        let time = use_running_time(window, cx, is_active);

        let progress = (time / FLIGHT_MS).min(1.0);
        let place = light_place_at(&flight, progress);
        let opacity = light_opacity_at(progress);
        let agent = agent_of(flight.agent_id);
        let color = series_color_of(agent.series);

        div()
            .look(cn([
                anchor_style_of(place),
                Look::new().pointer_events_none().absolute().size_0(),
            ]))
            .child(
                div().look(
                    Look::new()
                        .bg(color)
                        .ring(px(2.0), theme().card)
                        .absolute()
                        .top_neg_1()
                        .left_neg_1()
                        .size_2()
                        .rounded_full()
                        .opacity(opacity),
                ),
            )
    }
}

struct RegionMarker {
    key: Key,
    region: Region,
    runs: i32,
    is_pinned: bool,
    is_pressed: bool,
    landing_id: Option<&'static str>,
    on_toggle: EventHandler<RegionId>,
}

component!(RegionMarker);

impl RegionMarker {
    #[track_caller]
    pub fn new(region: Region) -> Self {
        Self {
            key: Key::here(),
            region,
            runs: 0,
            is_pinned: false,
            is_pressed: false,
            landing_id: None,
            on_toggle: Callback::new(|_| {}),
        }
    }

    pub fn runs(mut self, runs: i32) -> Self {
        self.runs = runs;
        self
    }

    pub fn is_pinned(mut self, is_pinned: bool) -> Self {
        self.is_pinned = is_pinned;
        self
    }

    pub fn is_pressed(mut self, is_pressed: bool) -> Self {
        self.is_pressed = is_pressed;
        self
    }

    pub fn landing_id(mut self, landing_id: &'static str) -> Self {
        self.landing_id = Some(landing_id);
        self
    }

    pub fn on_toggle(mut self, on_toggle: impl Fn(RegionId) + 'static) -> Self {
        self.on_toggle = Callback::new(on_toggle);
        self
    }
}

impl RenderOnce for RegionMarker {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            region,
            runs,
            is_pinned,
            is_pressed,
            landing_id,
            on_toggle,
            ..
        } = self;

        let should_reduce_motion = use_prefers_reduced_motion(window, cx);
        let share = share_of_region(region.id);
        let is_near_top = share.top < NEAR_TOP;
        let shows_ring = !should_reduce_motion();
        let ring = landing_id.filter(|_| shows_ring);
        let label = pinned_line_of(region.id, runs);
        let own_marker_look = cn([marker_look(), pressed_quiet_of(is_pressed)]);
        let own_dot_look = cn([dot_look(), dot_ring_of(is_pinned)]);
        let own_bubble_look = cn([bubble_look(), bubble_place_of(is_near_top)]);
        let count = f64::from(runs);
        div()
            .look(cn([
                anchor_style_of(share),
                Look::new().absolute().size_0(),
            ]))
            .child(
                html::button()
                    .look(own_marker_look)
                    .aria_pressed(is_pinned)
                    .aria_label(label)
                    .data("pinned=true", is_pinned)
                    .on_click({
                        let region = region.clone();
                        move |_| on_toggle.call(region.id)
                    })
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .absolute()
                                    .inset_0()
                                    .flex()
                                    .items_center()
                                    .justify_center(),
                            )
                            .children(
                                ring.into_iter()
                                    .map(|id| div().id(id).look(landing_ring_look())),
                            )
                            .child(div().look(cn([dot_style_of(runs), own_dot_look]))),
                    )
                    .child(
                        div()
                            .look(cn([bubble_shift_of(share), own_bubble_look]))
                            .child(
                                div()
                                    .look(Look::new().block().font_weight(FontWeight::MEDIUM))
                                    .child(format!("{}, {}", region.name, region.place)),
                            )
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .text_color(theme().muted_foreground)
                                            .flex()
                                            .items_baseline()
                                            .gap_1(),
                                    )
                                    .child(MotionNumber::new().value(count))
                                    .child(runs_now_word_of(runs)),
                            ),
                    ),
            )
    }
}

pub struct MapStage {
    key: Key,
    runs: [i32; REGION_COUNT],
    flights: Vec<Flight>,
    landings: [Option<&'static str>; REGION_COUNT],
    selected_id: Option<RegionId>,
    pressed: Option<&'static str>,
    is_active: bool,
    on_toggle: EventHandler<RegionId>,
    on_clear: EventHandler<()>,
}

component!(MapStage);

#[allow(dead_code)]
impl MapStage {
    #[track_caller]
    pub fn new(
        runs: [i32; REGION_COUNT],
        flights: Vec<Flight>,
        landings: [Option<&'static str>; REGION_COUNT],
    ) -> Self {
        Self {
            key: Key::here(),
            runs,
            flights,
            landings,
            selected_id: None,
            pressed: None,
            is_active: false,
            on_toggle: Callback::new(|_| {}),
            on_clear: Callback::new(|_| {}),
        }
    }

    pub fn selected_id(mut self, selected_id: RegionId) -> Self {
        self.selected_id = Some(selected_id);
        self
    }

    pub fn pressed(mut self, pressed: &'static str) -> Self {
        self.pressed = Some(pressed);
        self
    }

    pub fn is_active(mut self, is_active: bool) -> Self {
        self.is_active = is_active;
        self
    }

    pub fn on_toggle(mut self, on_toggle: impl Fn(RegionId) + 'static) -> Self {
        self.on_toggle = Callback::new(on_toggle);
        self
    }

    pub fn on_clear(mut self, on_clear: impl Fn(()) + 'static) -> Self {
        self.on_clear = Callback::new(on_clear);
        self
    }
}

impl RenderOnce for MapStage {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            runs,
            flights,
            landings,
            selected_id,
            pressed,
            is_active,
            on_toggle,
            on_clear,
            ..
        } = self;

        let should_reduce_motion = use_prefers_reduced_motion(window, cx);
        let shows_flights = !should_reduce_motion();
        let clear_on_escape = {
            let selected_id = selected_id.clone();
            move |event: KeyDownEvent| {
                let is_escape = html::key_of(&event) == WebKey::Escape;
                let has_pinned = selected_id.is_some();
                let should_clear = is_escape && has_pinned;
                if should_clear {
                    on_clear.call(());
                }
            }
        };
        div()
            .look(Look::new().relative())
            .child(
                DottedMap::new()
                    .label("World map of live runs")
                    .dot_look(Look::new().text_color(theme().foreground.opacity(0.15))),
            )
            .child(
                html::tag()
                    .look(Look::new().absolute().inset_0())
                    .on_key_down(clear_on_escape)
                    .child(
                        RouteLayer::new().when_some(selected_id, |parent, selected_id| {
                            parent.selected_id(selected_id)
                        }),
                    )
                    .when(shows_flights, |parent| {
                        parent.children(flights.into_iter().map(|flight| {
                            FlightLight::new(flight).key(flight.id).is_active(is_active)
                        }))
                    })
                    .children(REGIONS.into_iter().map(|region| {
                        RegionMarker::new(region)
                            .key(region.name)
                            .runs(runs_in(&runs, region.id))
                            .is_pinned(selected_id == Some(region.id))
                            .is_pressed(is_marker_pressed(pressed, region.id))
                            .when_some(landing_in(&landings, region.id), |parent, landing_id| {
                                parent.landing_id(landing_id)
                            })
                            .on_toggle({
                                let on_toggle = on_toggle.clone();
                                move |event| on_toggle.call(event)
                            })
                    })),
            )
    }
}
