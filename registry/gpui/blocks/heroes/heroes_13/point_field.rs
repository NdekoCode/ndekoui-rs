use std::f64::consts::{PI, TAU};

use gpui::{Bounds, Pixels, Size, point, size};
use ndekoui_gpui::prelude::*;
use ndekoui_gpui::stage::{Pace, Pen, Scene};

use super::point_shapes::{Chance, Cloud, Spark};
use super::point_stops::{PointShape, PointStop};

const SEED: u32 = 8;

const AREA_PER_POINT: f64 = 300.0;

const MIN_POINTS: f64 = 700.0;

const MAX_POINTS: f64 = 2600.0;

const LIGHT_LEVELS: usize = 4;

const LEVEL_ALPHA: [f32; LIGHT_LEVELS] = [0.1, 0.2, 0.34, 0.55];

const HUE_SHARE: f64 = 0.1;

const STAGGER_SPAN: f64 = 0.55;

const HOLD_SHARE: f64 = 0.12;

const MID_EASE_S: f64 = 0.16;

const BURST_SHARE: f64 = 0.14;

const EDGE_PX: f64 = 6.0;

const RING_GAP_SHARE: f64 = 0.04;

const RING_REACH_X: f64 = 1.22;

const RING_REACH_Y: f64 = 1.2;

const RING_MAX_SHARE_X: f64 = 0.58;

const RING_MAX_SHARE_Y: f64 = 0.46;

fn smoothstep(low: f64, high: f64, value: f64) -> f64 {
    let raw = (value - low) / (high - low);
    let share = raw.clamp(0.0, 1.0);
    share * share * (3.0 - 2.0 * share)
}

fn share_of(seconds: f64, ease_seconds: f64) -> f64 {
    let ratio = seconds / ease_seconds;
    1.0 - (-ratio).exp()
}

fn count_of(width: f64, height: f64) -> usize {
    let roomy = (width * height / AREA_PER_POINT).round();
    roomy.clamp(MIN_POINTS, MAX_POINTS) as usize
}

fn level_of(light: f64) -> usize {
    let scaled = (light * LIGHT_LEVELS as f64).floor();
    let last = (LIGHT_LEVELS - 1) as f64;
    scaled.clamp(0.0, last) as usize
}

struct Particle {
    delay: f64,
    burst_x: f64,
    burst_y: f64,
    side: f64,
    has_hue: bool,
}

fn particle_of(chance: &mut Chance) -> Particle {
    let angle = chance.next() * TAU;
    let reach = chance.next().sqrt();
    let size_step = (chance.next() * 3.0).floor();
    let delay = chance.next() * (1.0 - STAGGER_SPAN);
    Particle {
        delay,
        burst_x: angle.cos() * reach,
        burst_y: angle.sin() * reach,
        side: 1.2 + size_step * 0.5,
        has_hue: chance.next() < HUE_SHARE,
    }
}

/// A shape laid in the window. `slots` says which point of the shape each particle takes.
struct LaidStop {
    spec: PointStop,
    base_x: f64,
    base_y: f64,
    anchor_y: f64,
    hold_y: f64,
    cloud: Cloud,
    slots: Vec<usize>,
}

impl LaidStop {
    /// The points of the shape from the top left to the bottom right.
    fn ranked(&self) -> Vec<usize> {
        let key_of = |spark: &Spark| {
            let across = self.base_x + spark.x;
            let down = self.base_y + spark.y;
            across + down * 0.35
        };
        let keys: Vec<f64> = self.cloud.sparks.iter().map(key_of).collect();
        let mut order: Vec<usize> = (0..keys.len()).collect();
        order.sort_by(|first, second| keys[*first].total_cmp(&keys[*second]));
        order
    }

    fn centre_y(&self, middle: f64) -> f64 {
        self.base_y + self.spec.follow * (self.anchor_y - middle)
    }
}

/// Each particle goes to the point that has the same rank, so that few of them cross.
fn slots_after(previous: &LaidStop, next: &LaidStop) -> Vec<usize> {
    let from_order = previous.ranked();
    let to_order = next.ranked();
    let mut pairing = vec![0; from_order.len()];
    for (from, to) in from_order.into_iter().zip(to_order) {
        pairing[from] = to;
    }
    let slots = previous.slots.iter();
    slots.map(|slot| pairing[*slot]).collect()
}

#[derive(Clone, Copy, Default)]
struct Segment {
    index: usize,
    mix: f64,
}

#[derive(Clone, Copy)]
struct Dot {
    x: f64,
    y: f64,
    side: f64,
    level: usize,
    has_hue: bool,
}

/// Points behind a page that change shape as the page scrolls. The page is the scene, and the part
/// that can be seen of it is the window the points are laid in.
pub struct PointField {
    specs: Vec<PointStop>,
    view: Bounds<f64>,
    is_still: bool,
    laid_for: Option<Size<f64>>,
    laid_middle: f64,
    particles: Vec<Particle>,
    stops: Vec<LaidStop>,
    time: f64,
    pending: f64,
    smooth_middle: f64,
}

impl PointField {
    pub fn new(specs: impl Into<Vec<PointStop>>) -> Self {
        Self {
            specs: specs.into(),
            view: Bounds::default(),
            is_still: false,
            laid_for: None,
            laid_middle: 0.0,
            particles: Vec::new(),
            stops: Vec::new(),
            time: 0.0,
            pending: 0.0,
            smooth_middle: 0.0,
        }
    }

    fn middle(&self) -> f64 {
        self.view.origin.y + self.view.size.height / 2.0
    }

    /// Without motion the shape stays where it was laid, whatever the page does.
    fn followed_middle(&self) -> f64 {
        if self.is_still {
            return self.laid_middle;
        }
        self.middle()
    }

    fn cloud_of(&self, spec: PointStop, chance: &mut Chance) -> Cloud {
        let count = self.particles.len();
        let width = self.view.size.width;
        let height = self.view.size.height;
        let side = width.min(height);
        match spec.shape {
            PointShape::Sphere => Cloud::sphere(count, spec.size * side),
            PointShape::Wave => Cloud::wave(count, width, height),
            PointShape::Ring => {
                let wrapped = spec.wraps.unwrap_or(spec.anchor).get();
                let room = wrapped.map_or(size(side, side), |bounds| {
                    let width = f64::from(bounds.size.width);
                    let height = f64::from(bounds.size.height);
                    size(width, height)
                });
                let gap = side * RING_GAP_SHARE;
                let reach_x = room.width / 2.0 * RING_REACH_X + gap;
                let reach_y = room.height / 2.0 * RING_REACH_Y + gap;
                let radius_x = reach_x.min(width * RING_MAX_SHARE_X);
                let radius_y = reach_y.min(height * RING_MAX_SHARE_Y);
                Cloud::ring(count, radius_x, radius_y, chance)
            }
        }
    }

    fn centre_x_of(&self, spec: PointStop, page: Bounds<Pixels>) -> f64 {
        let wrapped = spec.wraps.and_then(|wraps| wraps.get());
        let Some(wrapped) = wrapped else {
            return self.view.origin.x + spec.centre_x * self.view.size.width;
        };
        f64::from(wrapped.center().x - page.left())
    }

    fn lay(&mut self, page: Bounds<Pixels>) {
        let room = self.view.size;
        let mut chance = Chance::new(SEED);
        let count = count_of(room.width, room.height);
        let particles = (0..count).map(|_| particle_of(&mut chance));
        self.particles = particles.collect();
        let mut chance = Chance::new(SEED + 1);
        let mut stops: Vec<LaidStop> = Vec::new();
        for spec in self.specs.clone() {
            if spec.anchor.get().is_none() {
                continue;
            }
            let mut stop = LaidStop {
                spec,
                base_x: self.centre_x_of(spec, page),
                base_y: spec.centre_y * room.height,
                anchor_y: 0.0,
                hold_y: 0.0,
                cloud: self.cloud_of(spec, &mut chance),
                slots: (0..count).collect(),
            };
            if let Some(previous) = stops.last() {
                stop.slots = slots_after(previous, &stop);
            }
            stops.push(stop);
        }
        self.stops = stops;
        self.time = 0.0;
        self.laid_middle = self.middle();
        self.smooth_middle = self.laid_middle;
        self.laid_for = Some(room);
    }

    fn measure_anchors(&mut self, page: Bounds<Pixels>) {
        for stop in &mut self.stops {
            let Some(anchor) = stop.spec.anchor.get() else {
                continue;
            };
            let top = f64::from(anchor.top() - page.top());
            let height = f64::from(anchor.size.height);
            stop.anchor_y = top + height * stop.spec.at;
            stop.hold_y = top + height * stop.spec.until;
        }
    }

    fn segment(&self) -> Segment {
        if self.is_still {
            return Segment::default();
        }
        let last = self.stops.len() - 1;
        for index in 0..last {
            let start = self.stops[index].hold_y;
            let end = self.stops[index + 1].anchor_y;
            if self.smooth_middle < end {
                let span = (end - start).max(1.0);
                let share = ((self.smooth_middle - start) / span).clamp(0.0, 1.0);
                let mix = smoothstep(HOLD_SHARE, 1.0 - HOLD_SHARE, share);
                return Segment { index, mix };
            }
        }
        Segment {
            index: last,
            mix: 0.0,
        }
    }

    fn dots(&mut self, segment: Segment) -> Vec<Dot> {
        let view = self.view;
        let Segment { index, mix } = segment;
        let has_next = index + 1 < self.stops.len();
        let is_blending = mix > 0.0 && has_next;
        self.stops[index].cloud.advance(self.time);
        if is_blending {
            self.stops[index + 1].cloud.advance(self.time);
        }
        let from = &self.stops[index];
        let to = self.stops.get(index + 1).filter(|_| is_blending);
        let burst = view.size.width.min(view.size.height) * BURST_SHARE;
        let middle = self.followed_middle();
        let from_y = from.centre_y(middle);
        let mut dots = Vec::with_capacity(self.particles.len());
        for (index, particle) in self.particles.iter().enumerate() {
            let spark = from.cloud.sparks[from.slots[index]];
            let mut x = from.base_x + spark.x;
            let mut y = from_y + spark.y;
            let mut light = spark.light;
            if let Some(to) = to {
                let target = to.cloud.sparks[to.slots[index]];
                let leaves_at = particle.delay;
                let local = smoothstep(leaves_at, leaves_at + STAGGER_SPAN, mix);
                let arc = (local * PI).sin();
                let bump = arc * arc * burst;
                let target_x = to.base_x + target.x;
                let target_y = to.centre_y(middle) + target.y;
                x += (target_x - x) * local + particle.burst_x * bump;
                y += (target_y - y) * local + particle.burst_y * bump;
                light += (target.light - light) * local;
            }
            let is_within_height = y >= -EDGE_PX && y <= view.size.height + EDGE_PX;
            if is_within_height {
                dots.push(Dot {
                    x,
                    y: view.origin.y + y,
                    side: particle.side,
                    level: level_of(light),
                    has_hue: particle.has_hue,
                });
            }
        }
        dots
    }
}

impl Scene for PointField {
    fn fit(&mut self, _: Size<f64>, is_still: bool) {
        let has_new_wish = self.is_still != is_still;
        self.is_still = is_still;
        if has_new_wish {
            self.laid_for = None;
        }
    }

    fn seen_through(&mut self, view: Bounds<f64>) {
        self.view = view;
    }

    fn step(&mut self, seconds: f64, _: f64) -> Pace {
        if self.is_still {
            return Pace::Rest;
        }
        self.time += seconds;
        self.pending += seconds;
        Pace::Frame
    }

    /// The boxes of the page are all known by the time it is painted.
    fn paint(&mut self, pen: &mut Pen<'_>) {
        let is_laid = self.laid_for == Some(self.view.size);
        if !is_laid {
            self.lay(pen.bounds);
        }
        if self.stops.is_empty() {
            return;
        }
        self.measure_anchors(pen.bounds);
        let share = share_of(self.pending, MID_EASE_S);
        self.smooth_middle += (self.middle() - self.smooth_middle) * share;
        self.pending = 0.0;
        let segment = self.segment();
        let dots = self.dots(segment);
        let hue = theme().primary;
        let neutral = theme().foreground;
        pen.together(|pen| {
            for dot in dots {
                let mut ink = neutral;
                if dot.has_hue {
                    ink = hue;
                }
                let color = ink.opacity(LEVEL_ALPHA[dot.level]);
                let half = dot.side / 2.0;
                let corner = point(dot.x - half, dot.y - half);
                pen.rect(corner, size(dot.side, dot.side), 0.0, color);
            }
        });
    }
}
