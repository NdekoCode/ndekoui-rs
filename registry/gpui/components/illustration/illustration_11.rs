use gpui::{
    Bounds, Hitbox, HitboxBehavior, KeyDownEvent, MouseButton, MouseDownEvent, MouseMoveEvent,
    MouseUpEvent, Role, canvas,
};
use ndekoui_gpui::control::prevent_default;
use ndekoui_gpui::html::{self, WebKey};
use ndekoui_gpui::prelude::*;
use ndekoui_gpui::time::now_ms;

use crate::components::core::globe::{Globe, GlobeArc, GlobeLocation, GlobeMarker};
use crate::components::core::motion_number::MotionNumber;
use crate::components::core::word_roll::WordRoll;
use crate::components::hooks::use_autoplay::{AutoplayOptions, AutoplayStep, use_autoplay};
use crate::components::lib::demonstration::spoken_unless;
use crate::components::ui::live_region::LiveRegion;

use super::parts::geometry::{degrees_of, radians_of, rounded};

struct WheelPlace {
    id: &'static str,
    name: &'static str,
    location: GlobeLocation,
}

type Direction = [f64; 3];

const ITEM_PX: f64 = 36.0;

const STEP_DEG: f64 = 22.0;

const QUARTER_TURN_DEG: f64 = 90.0;

const SMALLEST_SCALE: f64 = 0.72;

const EARTH_RADIUS_KM: f64 = 6371.0;

const FIXED_LATENCY_MS: f64 = 8.0;

const KM_PER_ROUND_TRIP_MS: f64 = 50.0;

const VIEW_ASIDE_DEG: f64 = 20.0;

const DRAG_AFTER_PX: f64 = 4.0;

const GIVE_PAST_END: f64 = 0.35;

const MOMENTUM_MS: f64 = 260.0;

const HELD_STILL_MS: f64 = 80.0;

const GLIDE_EASE_MS: f64 = 130.0;

const MAX_STEP_MS: f64 = 50.0;

const SETTLED_WITHIN: f64 = 0.002;

const MAX_ECHOES: usize = 16;

fn wheel_look() -> Look {
    Look::new()
        .bg(theme().foreground.opacity(0.03))
        .relative()
        .h(rems(11.0))
        .w_full()
        .max_w_56()
        .flex_shrink_0()
        .cursor_grab()
        .overflow_hidden()
        .rounded(theme().radius_xl)
        .focus_visible(|look| {
            look.ring(px(2.0), theme().ring)
                .ring_offset(px(2.0), theme().background)
        })
        .active(|look| look.cursor_grabbing())
        .at_container(px(448.0), |look| look.w(rems(11.0)))
}

fn band_look() -> Look {
    Look::new()
        .bg(theme().foreground.opacity(0.06))
        .absolute()
        .left_2()
        .right_2()
        .top(relative(0.5))
        .h_9()
        .mt(px(-18.0))
        .rounded(theme().radius_lg)
}

fn option_look() -> Look {
    Look::new()
        .text_color(theme().muted_foreground)
        .absolute()
        .left_0()
        .right_0()
        .top(relative(0.5))
        .mt(px(-18.0))
        .flex()
        .h_9()
        .items_center()
        .justify_center()
        .text_size(px(15.0))
        .font_weight(FontWeight::MEDIUM)
        .transition(Moves::COLORS, 150, Curve::Default)
        .when_data("selected", |look| look.text_color(theme().foreground))
}

fn js_round(value: f64) -> f64 {
    let lifted = value + 0.5;
    lifted.floor()
}

fn drum_radius_px() -> f64 {
    let step = radians_of(STEP_DEG);
    let reach = step.sin();
    ITEM_PX / reach
}

/// Where an option stands on the drum, `offset` steps away from the front.
fn pose_of(offset: f64) -> Look {
    let angle = offset * STEP_DEG;
    let is_behind = angle.abs() >= QUARTER_TURN_DEG;
    if is_behind {
        return Look::new().scale(0.0).opacity(0.0);
    }
    let radians = radians_of(angle);
    let facing = radians.cos();
    let down = radians.sin() * drum_radius_px();
    let grown = (1.0 - SMALLEST_SCALE) * facing;
    let scale = SMALLEST_SCALE + grown;
    let presence = facing * facing;
    Look::new()
        .translate_y(px(down as f32))
        .scale(scale as f32)
        .opacity(presence as f32)
}

fn last_index() -> usize {
    REGIONS.len() - 1
}

fn bounded_index_of(position: f64) -> usize {
    let last = last_index() as f64;
    js_round(position).clamp(0.0, last) as usize
}

/// Past the ends, the wheel follows the hand with resistance.
fn with_give_of(raw: f64) -> f64 {
    let last = last_index() as f64;
    if raw < 0.0 {
        return raw * GIVE_PAST_END;
    }
    if raw > last {
        let past = raw - last;
        return last + past * GIVE_PAST_END;
    }
    raw
}

fn share_of(elapsed_ms: f64, ease_ms: f64) -> f64 {
    1.0 - (-elapsed_ms / ease_ms).exp()
}

/// The part of a press that has not moved yet, then the drag it becomes.
#[derive(Clone, Copy)]
enum Hold {
    Free,
    Pressed { y: f64 },
    Dragging { y: f64, position: f64 },
}

struct Wheel {
    position: f64,
    target: f64,
    reported: usize,
    /// The index the app gave last.
    told: usize,
    /// What was reported and may still come back from the app.
    echoes: Vec<usize>,
    velocity: f64,
    hold: Hold,
    last_move_at: f64,
    last_tick: Option<f64>,
    is_still: bool,
}

impl Wheel {
    fn new(index: usize) -> Self {
        Self {
            position: index as f64,
            target: index as f64,
            reported: index,
            told: index,
            echoes: Vec::new(),
            velocity: 0.0,
            hold: Hold::Free,
            last_move_at: 0.0,
            last_tick: None,
            is_still: false,
        }
    }

    /// The option at the front, the first time it gets there.
    fn report(&mut self) -> Option<usize> {
        let nearest = bounded_index_of(self.position);
        if nearest == self.reported {
            return None;
        }
        self.reported = nearest;
        self.echoes.push(nearest);
        if self.echoes.len() > MAX_ECHOES {
            self.echoes.remove(0);
        }
        Some(nearest)
    }

    fn is_dragging(&self) -> bool {
        matches!(self.hold, Hold::Dragging { .. })
    }

    /// Glides towards its target, and says whether it has further to go.
    fn advance(&mut self, now: f64) -> bool {
        let is_settled = self.is_dragging() || self.position == self.target;
        if is_settled {
            self.last_tick = None;
            return false;
        }
        let last_tick = self.last_tick.unwrap_or(now);
        let elapsed = (now - last_tick).min(MAX_STEP_MS);
        self.last_tick = Some(now);
        let gap = self.target - self.position;
        self.position += gap * share_of(elapsed, GLIDE_EASE_MS);
        let left = (self.target - self.position).abs();
        if left < SETTLED_WITHIN {
            self.position = self.target;
        }
        true
    }

    fn aim_at(&mut self, position: f64) {
        self.target = bounded_index_of(position) as f64;
        if self.is_still {
            self.position = self.target;
        }
    }

    fn glide_to(&mut self, index: usize) {
        self.echoes.clear();
        self.aim_at(index as f64);
    }

    /// The app says which option it shows: an answer to a report changes nothing.
    fn tell(&mut self, index: usize) {
        if index == self.told {
            return;
        }
        self.told = index;
        let echo = self.echoes.iter().position(|echo| *echo == index);
        if let Some(echo) = echo {
            self.echoes.drain(..=echo);
            return;
        }
        self.glide_to(index);
    }

    fn step(&mut self, by: f64) {
        self.aim_at(self.target + by);
    }

    fn press(&mut self, y: f64) {
        self.hold = Hold::Pressed { y };
    }

    fn drag(&mut self, y: f64, now: f64) -> bool {
        match self.hold {
            Hold::Free => false,
            Hold::Pressed { y: press_y } => {
                let has_left = (y - press_y).abs() >= DRAG_AFTER_PX;
                if has_left {
                    self.last_move_at = now;
                    self.velocity = 0.0;
                    self.hold = Hold::Dragging {
                        y,
                        position: self.position,
                    };
                }
                has_left
            }
            Hold::Dragging {
                y: grab_y,
                position,
            } => {
                let pulled = (grab_y - y) / ITEM_PX;
                let next = with_give_of(position + pulled);
                let elapsed = (now - self.last_move_at).max(1.0);
                let speed = (next - self.position) / elapsed;
                self.velocity = self.velocity * 0.6 + speed * 0.4;
                self.position = next;
                self.last_move_at = now;
                true
            }
        }
    }

    /// `from_middle` is how far under the middle of the wheel the pointer is.
    fn release(&mut self, from_middle: f64, now: f64) -> bool {
        let hold = self.hold;
        self.hold = Hold::Free;
        match hold {
            Hold::Free => false,
            Hold::Pressed { .. } => {
                let reach = (from_middle / drum_radius_px()).clamp(-1.0, 1.0);
                let steps_away = degrees_of(reach.asin()) / STEP_DEG;
                self.aim_at(self.position + steps_away);
                true
            }
            Hold::Dragging { .. } => {
                let still_for = now - self.last_move_at;
                if still_for > HELD_STILL_MS {
                    self.velocity = 0.0;
                }
                self.aim_at(self.position + self.velocity * MOMENTUM_MS);
                true
            }
        }
    }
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

fn south_side_of(start: Direction, end: Direction) -> Direction {
    let across = cross_of(start, end);
    let pole = unit_of(across);
    let is_northern = pole[2] > 0.0;
    if is_northern {
        return scaled_of(pole, -1.0);
    }
    pole
}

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

fn markers_of(region: &WheelPlace) -> Vec<GlobeMarker> {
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
    vec![visitor_marker, region_marker]
}

fn region_at(index: usize) -> &'static WheelPlace {
    let last = REGIONS.len() - 1;
    let bounded = index.min(last);
    &REGIONS[bounded]
}

fn region_names() -> Vec<String> {
    REGIONS.iter().map(|place| place.name.to_string()).collect()
}

fn follow_pointer(
    wheel: CopyValue<Wheel>,
    hitbox: Hitbox,
    bounds: Bounds<Pixels>,
    window: &mut Window,
) {
    window.on_mouse_event(move |event: &MouseDownEvent, phase, window, _| {
        let is_left = event.button == MouseButton::Left;
        let is_here = phase.bubble() && hitbox.is_hovered(window);
        if is_left && is_here {
            let y = f64::from(event.position.y);
            wheel.with_mut(|wheel| wheel.press(y));
        }
    });
    window.on_mouse_event(move |event: &MouseMoveEvent, phase, window, _| {
        if !phase.bubble() {
            return;
        }
        let y = f64::from(event.position.y);
        let has_moved = wheel.with_mut(|wheel| wheel.drag(y, now_ms()));
        if has_moved {
            window.refresh();
        }
    });
    window.on_mouse_event(move |event: &MouseUpEvent, phase, window, _| {
        if !phase.bubble() {
            return;
        }
        let from_middle = f64::from(event.position.y - bounds.center().y);
        let has_let_go = wheel.with_mut(|wheel| wheel.release(from_middle, now_ms()));
        if has_let_go {
            window.refresh();
        }
    });
}

fn turn_with_keys(wheel: &mut Wheel, key: &WebKey) -> bool {
    match key {
        WebKey::ArrowUp => wheel.step(-1.0),
        WebKey::ArrowDown => wheel.step(1.0),
        WebKey::Home => wheel.glide_to(0),
        WebKey::End => wheel.glide_to(last_index()),
        _ => return false,
    }
    true
}

struct RegionWheel {
    key: Key,
    index: usize,
    on_index_change: Callback<usize>,
}

component!(RegionWheel);

impl RegionWheel {
    #[track_caller]
    fn new(index: usize) -> Self {
        Self {
            key: Key::here(),
            index,
            on_index_change: Callback::new(|_| {}),
        }
    }

    fn on_index_change(mut self, on_index_change: impl Fn(usize) + 'static) -> Self {
        self.on_index_change = Callback::new(on_index_change);
        self
    }
}

impl RenderOnce for RegionWheel {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            index,
            on_index_change,
            ..
        } = self;

        let is_still = use_prefers_reduced_motion(window, cx)();
        let wheel = use_hook(window, cx, || CopyValue::new(Wheel::new(index)));
        let turns = use_signal(window, cx, || 0_u32);
        let _ = turns();
        let (position, reported, is_moving) = wheel.with_mut(|wheel| {
            wheel.is_still = is_still;
            wheel.tell(index);
            let is_moving = wheel.advance(now_ms());
            (wheel.position, wheel.report(), is_moving)
        });
        if is_moving {
            window.request_animation_frame();
        }
        if let Some(nearest) = reported {
            spawn(async move { on_index_change.call(nearest) });
        }
        let hand = canvas(
            |bounds, window, _| window.insert_hitbox(bounds, HitboxBehavior::Normal),
            move |bounds, hitbox, window, _| follow_pointer(wheel, hitbox, bounds, window),
        );
        html::tag()
            .look(wheel_look())
            .role(Role::ListBox)
            .aria_label("Server region")
            .tabindex(0)
            .on_key_down(move |event: KeyDownEvent| {
                let key = html::key_of(&event);
                let has_turned = wheel.with_mut(|wheel| turn_with_keys(wheel, &key));
                if has_turned {
                    prevent_default();
                    let turn = turns.peek().wrapping_add(1);
                    turns.set(turn);
                }
            })
            .child(div().look(band_look()))
            .children(REGIONS.iter().enumerate().map(|(place_index, place)| {
                let is_selected = place_index == index;
                let pose = pose_of(place_index as f64 - position);
                html::tag()
                    .key(place.id)
                    .look(cn([option_look(), pose]))
                    .role(Role::ListBoxOption)
                    .aria_selected(is_selected)
                    .data("selected", is_selected)
                    .when(is_selected, |option| option.aria_active_descendant())
                    .child(place.name)
            }))
            .child(hand.absolute().inset_0().size_full())
    }
}

struct RegionPicker {
    key: Key,
    index: usize,
    on_index_change: Callback<usize>,
}

component!(RegionPicker);

impl RegionPicker {
    #[track_caller]
    pub fn new(index: usize) -> Self {
        Self {
            key: Key::here(),
            index,
            on_index_change: Callback::new(|_| {}),
        }
    }

    pub fn on_index_change(mut self, on_index_change: impl Fn(usize) + 'static) -> Self {
        self.on_index_change = Callback::new(on_index_change);
        self
    }
}

impl RenderOnce for RegionPicker {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self {
            index,
            on_index_change,
            ..
        } = self;

        let region = region_at(index);
        let focus = view_of(VISITOR.location, region.location);
        let arc = GlobeArc {
            from: VISITOR.location,
            to: region.location,
        };
        let latency_ms = latency_ms_of(VISITOR.location, region.location);
        let globe_label = format!("Route from {} to {}", VISITOR.name, region.name);
        let quiet = Look::new()
            .text_color(theme().muted_foreground)
            .text_xs()
            .line_height(rems(1.0));
        let wheel = RegionWheel::new(index).on_index_change(move |next| on_index_change.call(next));
        let globe = Globe::new()
            .look(Look::new().max_w_56())
            .focus(focus)
            .markers(markers_of(region))
            .arcs(vec![arc])
            .auto_rotate(false)
            .label(globe_label);
        let route = div()
            .look(cn([
                quiet.clone(),
                Look::new().flex().items_baseline().gap_1(),
            ]))
            .child(format!("{} to", VISITOR.name))
            .child(WordRoll::new().text(region.name).labels(region_names()));
        let latency = div()
            .look(
                Look::new()
                    .flex()
                    .items_baseline()
                    .text_2xl()
                    .line_height(rems(2.0))
                    .font_weight(FontWeight::SEMIBOLD)
                    .tabular(),
            )
            .child(MotionNumber::new().value(latency_ms))
            .child(
                div()
                    .look(
                        Look::new()
                            .text_color(theme().muted_foreground)
                            .ml_1()
                            .text_sm()
                            .font_weight(FontWeight::NORMAL),
                    )
                    .child("ms"),
            );
        div()
            .look(Look::new().container().w_full().max_w(rems(34.0)))
            .child(
                div()
                    .look(
                        Look::new()
                            .flex()
                            .flex_col()
                            .items_center()
                            .gap_4()
                            .at_container(px(448.0), |look| look.flex_row().gap_6()),
                    )
                    .child(wheel)
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .flex()
                                    .w_full()
                                    .min_w_0()
                                    .flex_1()
                                    .flex_col()
                                    .items_center()
                                    .gap_2(),
                            )
                            .child(globe)
                            .child(
                                div()
                                    .look(Look::new().flex().flex_col().items_center())
                                    .child(route)
                                    .child(latency)
                                    .child(div().look(quiet).child("Estimate for this demo")),
                            ),
                    ),
            )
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

fn tour_step_of(index: Signal<usize>, stop: usize) -> AutoplayStep {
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

pub struct Illustration11 {
    key: Key,
}

component!(Illustration11);
ndekoui_gpui::default_new!(Illustration11);

#[allow(dead_code)]
impl Illustration11 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Illustration11 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let index = use_signal(window, cx, || START_INDEX);
        let steps: Vec<AutoplayStep> = TOUR.iter().map(|stop| tour_step_of(index, *stop)).collect();
        let options = AutoplayOptions::new()
            .loop_after(TOUR_HOLD_MS)
            .on_reset(move || index.set(START_INDEX));
        let autoplay = use_autoplay(window, cx, steps, options);
        let current = index();
        let announcement = announcement_of(current);
        let message = spoken_unless(autoplay.is_autoplaying(), &announcement).to_string();
        div()
            .look(Look::new().relative().flex().w_full().justify_center())
            .child(RegionPicker::new(current).on_index_change(move |next| index.set(next)))
            .child(LiveRegion::new().message(message))
            .child(autoplay.probe())
    }
}
