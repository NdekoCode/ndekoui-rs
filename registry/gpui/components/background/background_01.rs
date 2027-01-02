use gpui::{Point, Size, point, size};
use ndekoui_gpui::prelude::*;
use ndekoui_gpui::stage::{Pace, Pen, Scene, Stage};

use super::parts::demo_band::DemoBand;
use super::parts::hue::{hue_look, use_hue_cycle};
use super::parts::math::towards;
use super::parts::soft_field::soft_field_of;
use crate::components::ui::button::Button;

const EASE_IN_OUT: Curve = Curve::Bezier(0.42, 0.0, 0.58, 1.0);

const MS_PER_SECOND: f64 = 1000.0;

const REM: f64 = 16.0;

const HEIGHT_SHARE: f64 = 4.0 / 5.0;

/// The reach of a light that stops at the sides of its box.
const TO_THE_SIDES: f32 = 0.5;

/// A move in shares of the field, and a size.
#[derive(Clone, Copy)]
struct Pose {
    x: f64,
    y: f64,
    scale: f64,
}

const fn pose(x: f64, y: f64, scale: f64) -> Pose {
    Pose { x, y, scale }
}

struct Field {
    left: f64,
    top: f64,
    width: f64,
    max_width: f64,
    strength: f32,
    period_ms: f64,
    path: [Pose; 4],
}

const FIELDS: [Field; 3] = [
    Field {
        left: 0.26,
        top: 0.34,
        width: 0.64,
        max_width: 46.0 * REM,
        strength: 0.24,
        period_ms: 47000.0,
        path: [
            pose(0.0, 0.0, 1.0),
            pose(0.14, 0.08, 1.08),
            pose(0.05, -0.1, 0.94),
            pose(0.0, 0.0, 1.0),
        ],
    },
    Field {
        left: 0.74,
        top: 0.7,
        width: 0.56,
        max_width: 40.0 * REM,
        strength: 0.17,
        period_ms: 61000.0,
        path: [
            pose(0.0, 0.0, 1.0),
            pose(-0.12, -0.09, 0.93),
            pose(-0.04, 0.1, 1.07),
            pose(0.0, 0.0, 1.0),
        ],
    },
    Field {
        left: 0.54,
        top: 0.16,
        width: 0.42,
        max_width: 30.0 * REM,
        strength: 0.13,
        period_ms: 79000.0,
        path: [
            pose(0.0, 0.0, 1.0),
            pose(0.1, 0.12, 1.1),
            pose(-0.13, 0.05, 0.96),
            pose(0.0, 0.0, 1.0),
        ],
    },
];

fn pose_at(field: &Field, elapsed_ms: f64) -> Pose {
    let turns = elapsed_ms / field.period_ms;
    let legs = field.path.len() - 1;
    let along = turns.fract() * legs as f64;
    let leg = along.floor() as usize;
    let share = EASE_IN_OUT.ease(along.fract() as f32);
    let share = f64::from(share);
    let from = field.path[leg];
    let to = field.path[leg + 1];
    Pose {
        x: towards(from.x, to.x, share),
        y: towards(from.y, to.y, share),
        scale: towards(from.scale, to.scale, share),
    }
}

struct DriftingFields {
    count: usize,
    room: Size<f64>,
    is_still: bool,
    elapsed_ms: f64,
}

impl DriftingFields {
    fn new(count: usize) -> Self {
        Self {
            count,
            room: Size::default(),
            is_still: false,
            elapsed_ms: 0.0,
        }
    }

    fn corner_and_size(&self, field: &Field) -> (Point<f64>, Size<f64>) {
        let pose = pose_at(field, self.elapsed_ms);
        let wanted = self.room.width * field.width;
        let width = wanted.min(field.max_width);
        let height = width * HEIGHT_SHARE;
        let center_x = self.room.width * field.left + width * pose.x;
        let center_y = self.room.height * field.top + height * pose.y;
        let drawn = size(width * pose.scale, height * pose.scale);
        let corner = point(center_x - drawn.width / 2.0, center_y - drawn.height / 2.0);
        (corner, drawn)
    }
}

impl Scene for DriftingFields {
    fn fit(&mut self, room: Size<f64>, is_still: bool) {
        self.room = room;
        self.is_still = is_still;
        if is_still {
            self.elapsed_ms = 0.0;
        }
    }

    fn step(&mut self, seconds: f64, _now: f64) -> Pace {
        if self.is_still {
            return Pace::Rest;
        }
        self.elapsed_ms += seconds * MS_PER_SECOND;
        Pace::Frame
    }

    fn paint(&mut self, pen: &mut Pen<'_>) {
        for field in FIELDS.iter().take(self.count) {
            let light = soft_field_of(pen.ink, field.strength);
            let light = light.radius(TO_THE_SIDES, TO_THE_SIDES);
            let (corner, drawn) = self.corner_and_size(field);
            pen.light(&light, corner, drawn, 0.0);
        }
    }
}

pub struct Background01 {
    key: Key,
}

component!(Background01);
ndekoui_gpui::default_new!(Background01);

impl Background01 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Background01 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let cycle = use_hue_cycle(window, cx);
        let scene = use_hook(window, cx, || {
            CopyValue::new(DriftingFields::new(FIELDS.len()))
        });
        DemoBand::new()
            .title("Three fields of one hue, drifting")
            .background(Stage::new(scene).look(hue_look(cycle.hue())))
            .child(
                Button::new()
                    .on_click(move |_| cycle.next_hue())
                    .child("Change hue"),
            )
    }
}
