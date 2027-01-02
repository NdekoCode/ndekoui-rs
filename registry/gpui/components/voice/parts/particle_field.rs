use std::f64::consts::{PI, TAU};
use std::sync::LazyLock;

use gpui::{Bounds, Pixels, fill, point, size};
use ndekoui_gpui::prelude::*;

use crate::components::lib::speech_envelope::{noise_at, speech_level_at};

use super::voice_state::{StateWeights, VoiceState};

const PARTICLE_COUNT: usize = 340;

const RADIUS_SHARE: f64 = 0.26;

const MIN_DOT: f64 = 0.0036;

const DOT_RANGE: f64 = 0.0062;

const MIN_SPIN: f64 = 0.6;

const SPIN_RANGE: f64 = 0.8;

const MIN_STIFFNESS: f64 = 260.0;

const STIFFNESS_RANGE: f64 = 440.0;

const DAMPING: f64 = 17.0;

const MIN_REACH: f64 = 0.3;

const REACH_RANGE: f64 = 0.7;

const MIN_PUSH: f64 = -0.2;

const MAX_PUSH: f64 = 0.6;

const DEPTH: f64 = 0.3;

const TILT: f64 = 0.42;

const ALPHA_BUCKETS: usize = 6;

const MIN_ALPHA: f64 = 0.16;

const MAX_ALPHA: f64 = 0.8;

const FAINTEST: f64 = 0.01;

const SPIN_SPEED: StateWeights = StateWeights {
    idle: 0.14,
    listening: 0.24,
    thinking: 1.3,
    speaking: 0.32,
};

const REACH: StateWeights = StateWeights {
    idle: 0.0,
    listening: 0.8,
    thinking: 0.0,
    speaking: 0.5,
};

const BRIGHTNESS: StateWeights = StateWeights {
    idle: 0.55,
    listening: 0.8,
    thinking: 0.9,
    speaking: 1.0,
};

const TIGHTEN: f64 = 0.18;

const PULSE: f64 = 0.07;

const BREATH_HERTZ: f64 = 0.2;

const BREATH_DEPTH: f64 = 0.035;

const THINKING_INK: f64 = 0.35;

const LISTEN_SEED: f64 = 0.4;

const SPEAK_SEED: f64 = 2.2;

const STILL_LEVEL: f64 = 0.6;

const STILL_SECONDS: f64 = 0.4;

const STILL_TURN: f64 = 0.5;

/// A dot of the sphere: its place at rest, and how it answers to the sound.
struct Particle {
    x: f64,
    y: f64,
    z: f64,
    dot: f64,
    spin: f64,
    reach: f64,
    stiffness: f64,
}

fn particle_at(index: usize) -> Particle {
    let golden_angle = PI * (3.0 - 5.0_f64.sqrt());
    let share = (index as f64 + 0.5) / PARTICLE_COUNT as f64;
    let y = 1.0 - 2.0 * share;
    let ring = (1.0 - y * y).sqrt();
    let angle = index as f64 * golden_angle;
    Particle {
        x: angle.cos() * ring,
        y,
        z: angle.sin() * ring,
        dot: MIN_DOT + noise_at(index as f64, 1.7) * DOT_RANGE,
        spin: MIN_SPIN + noise_at(index as f64, 5.1) * SPIN_RANGE,
        reach: MIN_REACH + noise_at(index as f64, 9.3) * REACH_RANGE,
        stiffness: MIN_STIFFNESS + noise_at(index as f64, 2.9) * STIFFNESS_RANGE,
    }
}

static PARTICLES: LazyLock<Vec<Particle>> =
    LazyLock::new(|| (0..PARTICLE_COUNT).map(particle_at).collect());

/// What the sphere shows at one moment.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct FieldFrame {
    pub weights: StateWeights,
    pub level: f64,
    pub seconds: f64,
}

impl FieldFrame {
    pub fn still_of(state: VoiceState) -> Self {
        Self {
            weights: StateWeights::only(state),
            level: STILL_LEVEL,
            seconds: STILL_SECONDS,
        }
    }

    fn reach(&self) -> f64 {
        self.weights.blend(REACH) * self.level
    }

    fn scale(&self) -> f64 {
        let breath_angle = self.seconds * TAU * BREATH_HERTZ;
        let breath = breath_angle.sin() * BREATH_DEPTH;
        let tightened = self.weights.thinking * TIGHTEN;
        let calm_breath = self.weights.idle * breath;
        let pulse = self.weights.speaking * self.level * PULSE;
        1.0 - tightened + calm_breath + pulse
    }

    /// The share of the primary colour, the rest is the colour of the text.
    fn ink(&self) -> f64 {
        let thinking = self.weights.thinking * THINKING_INK;
        let ink = self.weights.speaking + thinking;
        ink.min(1.0)
    }
}

pub fn sound_level_of(weights: &StateWeights, elapsed: f64) -> f64 {
    let heard = weights.listening * speech_level_at(elapsed, LISTEN_SEED);
    let spoken = weights.speaking * speech_level_at(elapsed, SPEAK_SEED);
    heard + spoken
}

#[derive(Clone, Copy, Default)]
struct Motion {
    turn: f64,
    push: f64,
    speed: f64,
}

#[derive(Clone, Copy)]
struct Dot {
    x: f64,
    y: f64,
    radius: f64,
    bucket: usize,
}

fn bucket_of(depth: f64) -> usize {
    let share = (depth + 1.0) / 2.0;
    let bucket = share * ALPHA_BUCKETS as f64;
    let last = ALPHA_BUCKETS - 1;
    last.min(bucket as usize)
}

fn alpha_of_bucket(bucket: usize) -> f64 {
    let share = (bucket as f64 + 0.5) / ALPHA_BUCKETS as f64;
    let range = MAX_ALPHA - MIN_ALPHA;
    MIN_ALPHA + share * range
}

/// The dots of one frame, measured from the middle of the drawing.
pub struct FieldDrawing {
    dots: Vec<Dot>,
    brightness: f64,
    ink: f64,
}

pub struct ParticleField {
    motions: Vec<Motion>,
}

impl ParticleField {
    pub fn new() -> Self {
        Self {
            motions: vec![Motion::default(); PARTICLE_COUNT],
        }
    }

    pub fn step(&mut self, frame: &FieldFrame, step: f64) {
        let spin = frame.weights.blend(SPIN_SPEED);
        let reach = frame.reach();
        for (motion, particle) in self.motions.iter_mut().zip(PARTICLES.iter()) {
            motion.turn += spin * particle.spin * step;
            let target = reach * particle.reach;
            let pull = particle.stiffness * (target - motion.push);
            let drag = DAMPING * motion.speed;
            motion.speed += (pull - drag) * step;
            motion.push += motion.speed * step;
        }
    }

    pub fn settle(&mut self, frame: &FieldFrame) {
        let reach = frame.reach();
        for (motion, particle) in self.motions.iter_mut().zip(PARTICLES.iter()) {
            motion.turn = STILL_TURN * particle.spin;
            motion.push = reach * particle.reach;
            motion.speed = 0.0;
        }
    }

    pub fn drawing(&self, frame: &FieldFrame, side: f64) -> FieldDrawing {
        let base = side * RADIUS_SHARE * frame.scale();
        let (tilt_sin, tilt_cos) = TILT.sin_cos();
        let mut dots = Vec::with_capacity(PARTICLE_COUNT);
        for (motion, particle) in self.motions.iter().zip(PARTICLES.iter()) {
            let (sin, cos) = motion.turn.sin_cos();
            let turned_x = particle.x * cos + particle.z * sin;
            let turned_z = particle.z * cos - particle.x * sin;
            let tilted_y = particle.y * tilt_cos - turned_z * tilt_sin;
            let tilted_z = particle.y * tilt_sin + turned_z * tilt_cos;
            let push = motion.push.clamp(MIN_PUSH, MAX_PUSH);
            let lens = 1.0 / (1.0 - tilted_z * DEPTH);
            let reach = base * (1.0 + push) * lens;
            dots.push(Dot {
                x: turned_x * reach,
                y: tilted_y * reach,
                radius: particle.dot * side * lens,
                bucket: bucket_of(tilted_z),
            });
        }
        FieldDrawing {
            dots,
            brightness: frame.weights.blend(BRIGHTNESS),
            ink: frame.ink(),
        }
    }
}

impl FieldDrawing {
    fn paint_bucket(
        &self,
        window: &mut Window,
        bounds: Bounds<Pixels>,
        bucket: usize,
        color: Hsla,
    ) {
        let is_unseen = f64::from(color.a) < FAINTEST;
        if is_unseen {
            return;
        }
        let centre = bounds.center();
        let dots = self.dots.iter().filter(|dot| dot.bucket == bucket);
        for dot in dots {
            let left = centre.x + px((dot.x - dot.radius) as f32);
            let top = centre.y + px((dot.y - dot.radius) as f32);
            let side = px((dot.radius * 2.0) as f32);
            let place = Bounds::new(point(left, top), size(side, side));
            let round = px(dot.radius as f32);
            window.paint_quad(fill(place, color).corner_radii(round));
        }
    }

    pub fn paint(&self, window: &mut Window, bounds: Bounds<Pixels>) {
        for bucket in 0..ALPHA_BUCKETS {
            let alpha = alpha_of_bucket(bucket) * self.brightness;
            let quiet = alpha * (1.0 - self.ink);
            let inked = alpha * self.ink;
            let foreground = theme().foreground.opacity(quiet as f32);
            let primary = theme().primary.opacity(inked as f32);
            self.paint_bucket(window, bounds, bucket, foreground);
            self.paint_bucket(window, bounds, bucket, primary);
        }
    }
}
