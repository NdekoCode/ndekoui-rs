use std::f64::consts::TAU;

use gpui::Pixels;
use ndekoui_gpui::frames::use_running_time;
use ndekoui_gpui::prelude::*;

const FULL_TURN: f64 = 360.0;

const MS_PER_SECOND: f64 = 1000.0;

const MIN_SPEED: f64 = 0.01;

/// The part of a turn done at this moment, backwards when it is reversed.
fn turned(elapsed_ms: f64, seconds: f64, is_reversed: bool) -> f64 {
    let turns = elapsed_ms / (seconds * MS_PER_SECOND);
    let share = turns.fract();
    if is_reversed {
        return -share;
    }
    share
}

/// The middle of a slot, from the top left corner of the ring.
fn slot_place_of(
    index: usize,
    count: usize,
    start_angle: f64,
    turned: f64,
    radius: f64,
) -> (Pixels, Pixels) {
    let own_share = index as f64 / count as f64;
    let share = start_angle / FULL_TURN + own_share + turned;
    let angle = share * TAU;
    let x = radius + angle.cos() * radius;
    let y = radius + angle.sin() * radius;
    (px(x as f32), px(y as f32))
}

fn ring_look(diameter: Pixels, path: bool) -> Look {
    let look = Look::new()
        .absolute()
        .top(relative(0.5))
        .left(relative(0.5))
        .translate(relative(-0.5), relative(-0.5))
        .size(diameter)
        .rounded_full();
    if path {
        return look.hairline_ring().ring_color(theme().border);
    }
    look
}

/// The items keep upright while the ring turns.
pub struct OrbitingCircles {
    key: Key,
    items: Vec<AnyElement>,
    radius: f64,
    duration: f64,
    speed: f64,
    reverse: bool,
    start_angle: f64,
    icon_size: f64,
    path: bool,
    paused: bool,
    look: Look,
}

component!(OrbitingCircles);
ndekoui_gpui::default_new!(OrbitingCircles);

impl OrbitingCircles {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            items: Vec::new(),
            radius: 120.0,
            duration: 24.0,
            speed: 1.0,
            reverse: false,
            start_angle: -90.0,
            icon_size: 40.0,
            path: true,
            paused: false,
            look: Look::new(),
        }
    }

    pub fn items(mut self, items: Vec<AnyElement>) -> Self {
        self.items = items;
        self
    }

    pub fn radius(mut self, radius: f64) -> Self {
        self.radius = radius;
        self
    }

    pub fn duration(mut self, duration: f64) -> Self {
        self.duration = duration;
        self
    }

    pub fn speed(mut self, speed: f64) -> Self {
        self.speed = speed;
        self
    }

    pub fn reverse(mut self, reverse: bool) -> Self {
        self.reverse = reverse;
        self
    }

    pub fn start_angle(mut self, start_angle: f64) -> Self {
        self.start_angle = start_angle;
        self
    }

    pub fn icon_size(mut self, icon_size: f64) -> Self {
        self.icon_size = icon_size;
        self
    }

    pub fn path(mut self, path: bool) -> Self {
        self.path = path;
        self
    }

    pub fn paused(mut self, paused: bool) -> Self {
        self.paused = paused;
        self
    }

    pub fn look(mut self, look: Look) -> Self {
        self.look = look;
        self
    }
}

impl RenderOnce for OrbitingCircles {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let is_still = use_prefers_reduced_motion(cx);
        let is_turning = !self.paused && !is_still;
        let elapsed = use_running_time(window, cx, is_turning);
        let seconds = self.duration / self.speed.max(MIN_SPEED);
        let mut turned = turned(elapsed, seconds, self.reverse);
        if is_still {
            turned = 0.0;
        }
        let radius = self.radius;
        let start_angle = self.start_angle;
        let count = self.items.len();
        let icon_size = px(self.icon_size as f32);
        let slots = self.items.into_iter().enumerate();
        let slots = slots.map(move |(index, item)| {
            let (x, y) = slot_place_of(index, count, start_angle, turned, radius);
            div()
                .absolute()
                .left(x - icon_size / 2.0)
                .top(y - icon_size / 2.0)
                .size(icon_size)
                .flex()
                .items_center()
                .justify_center()
                .child(item)
        });
        let diameter = px(radius as f32 * 2.0);
        div()
            .look(cn([ring_look(diameter, self.path), self.look]))
            .children(slots)
    }
}
