use gpui::{Point, Size, point, size};
use ndekoui_gpui::prelude::*;
use ndekoui_gpui::stage::{Pace, Pen, Scene, Stage};
use ndekoui_gpui::time::now_ms;

use super::parts::aim::{Aim, AimOptions, AimWalk};
use super::parts::demo_band::DemoBand;
use super::parts::hue::{hue_look, use_hue_cycle};
use super::parts::math::towards;
use crate::components::ui::button::Button;

const DEFAULT_PITCH: f64 = 20.0;

const DEFAULT_RADIUS: f64 = 180.0;

const QUIET_RADIUS: f64 = 1.25;

const QUIET_ALPHA: f32 = 0.22;

const LIT_RADIUS: f64 = 2.0;

/// How strong the light is, at each share of its radius.
const LIGHT_STOPS: [(f64, f64); 4] = [(0.0, 1.0), (0.3, 0.85), (0.62, 0.4), (1.0, 0.0)];

const WALK: AimOptions = AimOptions {
    waypoints: &[
        Aim { x: 0.5, y: 0.4 },
        Aim { x: 0.72, y: 0.32 },
        Aim { x: 0.64, y: 0.66 },
        Aim { x: 0.34, y: 0.62 },
        Aim { x: 0.26, y: 0.34 },
    ],
    step_ms: 3200.0,
    glide_ms: 3200.0,
    follow_ms: 220.0,
};

fn light_at(share: f64) -> f64 {
    for pair in LIGHT_STOPS.windows(2) {
        let (start, from) = pair[0];
        let (end, to) = pair[1];
        let is_inside = share <= end;
        if is_inside {
            let along = (share - start) / (end - start);
            return towards(from, to, along);
        }
    }
    0.0
}

struct DotSpotlight {
    pitch: f64,
    radius: f64,
    walk: AimWalk,
    room: Size<f64>,
    is_still: bool,
}

impl DotSpotlight {
    fn new(pitch: f64, radius: f64) -> Self {
        Self {
            pitch,
            radius,
            walk: AimWalk::new(WALK),
            room: Size::default(),
            is_still: false,
        }
    }

    fn dots(&self) -> impl Iterator<Item = Point<f64>> + use<> {
        let pitch = self.pitch;
        let half = pitch / 2.0;
        let columns = (self.room.width / pitch).ceil() as usize;
        let rows = (self.room.height / pitch).ceil() as usize;
        (0..rows).flat_map(move |row| {
            let y = row as f64 * pitch + half;
            (0..columns).map(move |column| point(column as f64 * pitch + half, y))
        })
    }
}

fn paint_dot(pen: &mut Pen<'_>, center: Point<f64>, radius: f64, color: Hsla) {
    let corner = point(center.x - radius, center.y - radius);
    let side = radius * 2.0;
    pen.rect(corner, size(side, side), radius, color);
}

impl Scene for DotSpotlight {
    fn fit(&mut self, room: Size<f64>, is_still: bool) {
        self.room = room;
        self.is_still = is_still;
        if is_still {
            self.walk = AimWalk::new(WALK);
        }
    }

    fn step(&mut self, _seconds: f64, now: f64) -> Pace {
        if self.is_still {
            return Pace::Rest;
        }
        self.walk.step(now)
    }

    fn paint(&mut self, pen: &mut Pen<'_>) {
        let place = self.walk.place(now_ms());
        let light_x = place.x * self.room.width;
        let light_y = place.y * self.room.height;
        let quiet = theme().foreground.opacity(QUIET_ALPHA);
        pen.together(|pen| {
            for dot in self.dots() {
                paint_dot(pen, dot, QUIET_RADIUS, quiet);
            }
        });
        pen.together(|pen| {
            for dot in self.dots() {
                let distance = (dot.x - light_x).hypot(dot.y - light_y);
                let strength = light_at(distance / self.radius);
                if strength > 0.0 {
                    let color = pen.ink.opacity(strength as f32);
                    paint_dot(pen, dot, LIT_RADIUS, color);
                }
            }
        });
    }

    fn pointer_moved(&mut self, at: Point<f64>) {
        self.walk.follow(at, self.room, now_ms());
    }

    fn pointer_left(&mut self) {
        self.walk.release(now_ms());
    }
}

pub struct Background04 {
    key: Key,
}

component!(Background04);
ndekoui_gpui::default_new!(Background04);

impl Background04 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Background04 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let cycle = use_hue_cycle(window, cx);
        let scene = use_hook(window, cx, || {
            CopyValue::new(DotSpotlight::new(DEFAULT_PITCH, DEFAULT_RADIUS))
        });
        let stage = Stage::new(scene)
            .is_interactive(true)
            .look(hue_look(cycle.hue()));
        DemoBand::new()
            .title("Dots that light up under the pointer")
            .background(stage)
            .child(
                Button::new()
                    .on_click(move |_| cycle.next_hue())
                    .child("Change hue"),
            )
    }
}
