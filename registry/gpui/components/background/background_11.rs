use gpui::{Point, Size, point, size};
use ndekoui_gpui::paint::mix;
use ndekoui_gpui::prelude::*;
use ndekoui_gpui::stage::{Pace, Pen, Scene, Stage};
use ndekoui_gpui::time::now_ms;

use super::parts::aim::{Aim, AimOptions, AimWalk};
use super::parts::demo_band::DemoBand;
use super::parts::hue::{hue_look, use_hue_cycle};
use super::parts::math::{clamp, towards};
use crate::components::ui::button::Button;

const DEFAULT_BANDS: f64 = 6.0;

const MIN_BANDS: f64 = 5.0;

const MAX_BANDS: f64 = 7.0;

const INNER_SCALE: f64 = 0.3;

const OUTER_SCALE: f64 = 1.45;

const HEIGHT_SHARE: f64 = 1.7;

const FIRST_RAMP_START: f64 = 0.45;

const FOLLOW_ACROSS: f64 = 0.12;

const FOLLOW_DOWN: f64 = 0.2;

const OUTER_FOLLOW: f64 = 0.45;

/// The reach of a light that stops at the sides of its box.
const TO_THE_SIDES: f32 = 0.5;

const WALK: AimOptions = AimOptions {
    waypoints: &[
        Aim { x: 0.5, y: 0.5 },
        Aim { x: 0.7, y: 0.36 },
        Aim { x: 0.4, y: 0.66 },
        Aim { x: 0.62, y: 0.62 },
        Aim { x: 0.3, y: 0.42 },
    ],
    step_ms: 4400.0,
    glide_ms: 2600.0,
    follow_ms: 700.0,
};

/// How much of the hue the glass takes, on its face and at its edge.
struct Glass {
    tint: f32,
    depth: f32,
}

fn glass() -> Glass {
    if theme().is_dark {
        return Glass {
            tint: 0.06,
            depth: 0.2,
        };
    }
    Glass {
        tint: 0.04,
        depth: 0.13,
    }
}

/// Sizes in shares of the room.
struct Band {
    width: f64,
    height: f64,
    follow: f64,
    ramp_start: f64,
}

fn count_of(bands: f64) -> usize {
    clamp(bands.round(), MIN_BANDS, MAX_BANDS) as usize
}

fn band_of(index: usize, count: usize) -> Band {
    let last = (count - 1) as f64;
    let share = index as f64 / last;
    let step = (OUTER_SCALE - INNER_SCALE) / last;
    let scale = towards(INNER_SCALE, OUTER_SCALE, share);
    let is_innermost = index == 0;
    let mut ramp_start = (scale - step) / scale;
    if is_innermost {
        ramp_start = FIRST_RAMP_START;
    }
    Band {
        width: scale,
        height: scale * HEIGHT_SHARE,
        follow: towards(1.0, OUTER_FOLLOW, share),
        ramp_start,
    }
}

struct GlassBands {
    bands: Vec<Band>,
    walk: AimWalk,
    room: Size<f64>,
    is_still: bool,
}

impl GlassBands {
    fn new(bands: f64) -> Self {
        let count = count_of(bands);
        Self {
            bands: (0..count).map(|index| band_of(index, count)).collect(),
            walk: AimWalk::new(WALK),
            room: Size::default(),
            is_still: false,
        }
    }

    fn paint_band(&self, pen: &mut Pen<'_>, band: &Band, aim: Point<f64>) {
        let glass = glass();
        let width = self.room.width * band.width;
        let height = self.room.height * band.height;
        let shift_x = (aim.x - 0.5) * self.room.width * band.follow * FOLLOW_ACROSS;
        let shift_y = (aim.y - 0.5) * self.room.height * band.follow * FOLLOW_DOWN;
        let spare_x = (self.room.width - width) / 2.0;
        let left = spare_x.max(0.0) + shift_x;
        let top = (self.room.height - height) / 2.0 + shift_y;
        let corner = point(left, top);
        let room = size(width, height);
        let radius = width.min(height) / 2.0;
        let face = mix(pen.ink, theme().background, glass.tint);
        let edge = pen.ink.opacity(glass.depth);
        let clear = pen.ink.opacity(0.0);
        let ramp = vec![(clear, band.ramp_start as f32), (edge, 1.0)];
        let ramp = RadialGradient::new(ramp).radius(TO_THE_SIDES, TO_THE_SIDES);
        pen.rect(corner, room, radius, face);
        pen.light(&ramp, corner, room, radius);
    }
}

impl Scene for GlassBands {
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
        let aim = self.walk.place(now_ms());
        for band in self.bands.iter().rev() {
            self.paint_band(pen, band, aim);
        }
    }

    fn pointer_moved(&mut self, at: Point<f64>) {
        self.walk.follow(at, self.room, now_ms());
    }

    fn pointer_left(&mut self) {
        self.walk.release(now_ms());
    }
}

pub struct Background11 {
    key: Key,
}

component!(Background11);
ndekoui_gpui::default_new!(Background11);

impl Background11 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Background11 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let cycle = use_hue_cycle(window, cx);
        let scene = use_hook(window, cx, || {
            CopyValue::new(GlassBands::new(DEFAULT_BANDS))
        });
        let stage = Stage::new(scene)
            .is_interactive(true)
            .look(hue_look(cycle.hue()));
        DemoBand::new()
            .title("One hue that starts again at every edge")
            .background(stage)
            .child(
                Button::new()
                    .on_click(move |_| cycle.next_hue())
                    .child("Change hue"),
            )
    }
}
