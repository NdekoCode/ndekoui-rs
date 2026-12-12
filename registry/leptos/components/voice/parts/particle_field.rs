use std::f64::consts::{PI, TAU};
use std::sync::LazyLock;

use crate::components::lib::speech_envelope::{noise_at, speech_level_at};

use super::canvas::Pen;
use super::voice_state::{StateTable, VoiceState, blend_of, one_hot_of};

pub const PARTICLE_COUNT: usize = 340;

/// Radius of the sphere, as a share of the canvas: the voice pushes
/// particles out to 1.6 times that, and the pulse of speech adds 7% more,
/// so the edge of the canvas is never reached.
const RADIUS_SHARE: f64 = 0.26;

const MIN_DOT: f64 = 0.0036;

const DOT_RANGE: f64 = 0.0062;

const MIN_SPIN: f64 = 0.6;

const SPIN_RANGE: f64 = 0.8;

/// Each particle falls back on its own spring, so a surge does not return
/// as one block.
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

const SPIN_SPEED: StateTable = StateTable {
    idle: 0.14,
    listening: 0.24,
    thinking: 1.3,
    speaking: 0.32,
};

const REACH: StateTable = StateTable {
    idle: 0.0,
    listening: 0.8,
    thinking: 0.0,
    speaking: 0.5,
};

const BRIGHTNESS: StateTable = StateTable {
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

/// A point of the sphere and how it moves.
struct Particle {
    x: f64,
    y: f64,
    z: f64,
    dot: f64,
    spin: f64,
    reach: f64,
    stiffness: f64,
}

fn golden_angle() -> f64 {
    let root = 5_f64.sqrt();
    PI * (3.0 - root)
}

fn particle_at(index: usize) -> Particle {
    let place = index as f64;
    let share = (place + 0.5) / PARTICLE_COUNT as f64;
    let y = 1.0 - 2.0 * share;
    let ring = (1.0 - y * y).sqrt();
    let angle = place * golden_angle();
    Particle {
        x: angle.cos() * ring,
        y,
        z: angle.sin() * ring,
        dot: MIN_DOT + noise_at(place, 1.7) * DOT_RANGE,
        spin: MIN_SPIN + noise_at(place, 5.1) * SPIN_RANGE,
        reach: MIN_REACH + noise_at(place, 9.3) * REACH_RANGE,
        stiffness: MIN_STIFFNESS + noise_at(place, 2.9) * STIFFNESS_RANGE,
    }
}

static PARTICLES: LazyLock<Vec<Particle>> =
    LazyLock::new(|| (0..PARTICLE_COUNT).map(particle_at).collect());

/// Where each particle has turned and been pushed, and where it was last
/// drawn.
pub struct ParticleField {
    turns: Vec<f64>,
    pushes: Vec<f64>,
    speeds: Vec<f64>,
    xs: Vec<f64>,
    ys: Vec<f64>,
    radii: Vec<f64>,
    buckets: Vec<usize>,
}

pub fn create_field() -> ParticleField {
    ParticleField {
        turns: vec![0.0; PARTICLE_COUNT],
        pushes: vec![0.0; PARTICLE_COUNT],
        speeds: vec![0.0; PARTICLE_COUNT],
        xs: vec![0.0; PARTICLE_COUNT],
        ys: vec![0.0; PARTICLE_COUNT],
        radii: vec![0.0; PARTICLE_COUNT],
        buckets: vec![0; PARTICLE_COUNT],
    }
}

/// The blend of states, the level and the time a frame is drawn at.
#[derive(Clone, Copy)]
pub struct FieldFrame {
    pub weights: StateTable,
    pub level: f64,
    pub seconds: f64,
}

#[derive(Clone, Copy)]
pub struct FieldGeometry {
    size: f64,
    centre: f64,
    radius: f64,
}

/// The colours the dots are drawn in.
pub struct FieldPalette {
    pub primary: String,
    pub foreground: String,
}

pub fn geometry_of(size: f64) -> FieldGeometry {
    FieldGeometry {
        size,
        centre: size / 2.0,
        radius: size * RADIUS_SHARE,
    }
}

pub fn still_frame_of(state: VoiceState) -> FieldFrame {
    FieldFrame {
        weights: one_hot_of(state),
        level: STILL_LEVEL,
        seconds: STILL_SECONDS,
    }
}

/// The level a simulated voice reaches `elapsed` milliseconds in: heard
/// while the sphere listens, spoken while it speaks.
pub fn level_of(weights: &StateTable, elapsed: f64) -> f64 {
    let heard = speech_level_at(elapsed, LISTEN_SEED);
    let spoken = speech_level_at(elapsed, SPEAK_SEED);
    let listening = weights.listening * heard;
    let speaking = weights.speaking * spoken;
    listening + speaking
}

fn reach_of(frame: &FieldFrame) -> f64 {
    let share = blend_of(&REACH, &frame.weights);
    share * frame.level
}

fn scale_of(frame: &FieldFrame) -> f64 {
    let breath_angle = frame.seconds * TAU * BREATH_HERTZ;
    let breath = breath_angle.sin() * BREATH_DEPTH;
    let tightened = frame.weights.thinking * TIGHTEN;
    let calm_breath = frame.weights.idle * breath;
    let pulse = frame.weights.speaking * frame.level * PULSE;
    1.0 - tightened + calm_breath + pulse
}

fn ink_of(weights: &StateTable) -> f64 {
    let thinking = weights.thinking * THINKING_INK;
    let ink = weights.speaking + thinking;
    ink.min(1.0)
}

pub fn step_field(field: &mut ParticleField, frame: &FieldFrame, step: f64) {
    let spin = blend_of(&SPIN_SPEED, &frame.weights);
    let reach = reach_of(frame);
    for (index, particle) in PARTICLES.iter().enumerate() {
        field.turns[index] += spin * particle.spin * step;
        let target = reach * particle.reach;
        let pull = particle.stiffness * (target - field.pushes[index]);
        let drag = DAMPING * field.speeds[index];
        field.speeds[index] += (pull - drag) * step;
        field.pushes[index] += field.speeds[index] * step;
    }
}

pub fn settle_field(field: &mut ParticleField, frame: &FieldFrame) {
    let reach = reach_of(frame);
    for (index, particle) in PARTICLES.iter().enumerate() {
        field.turns[index] = STILL_TURN * particle.spin;
        field.pushes[index] = reach * particle.reach;
        field.speeds[index] = 0.0;
    }
}

fn bounded_push(push: f64) -> f64 {
    push.clamp(MIN_PUSH, MAX_PUSH)
}

fn bucket_of(depth: f64) -> usize {
    let share = (depth + 1.0) / 2.0;
    let scaled = share * ALPHA_BUCKETS as f64;
    let bucket = scaled.floor().max(0.0) as usize;
    bucket.min(ALPHA_BUCKETS - 1)
}

fn project_field(field: &mut ParticleField, geometry: FieldGeometry, frame: &FieldFrame) {
    let base = geometry.radius * scale_of(frame);
    let cos_tilt = TILT.cos();
    let sin_tilt = TILT.sin();
    for (index, particle) in PARTICLES.iter().enumerate() {
        let cos = field.turns[index].cos();
        let sin = field.turns[index].sin();
        let turned_x = particle.x * cos + particle.z * sin;
        let turned_z = particle.z * cos - particle.x * sin;
        let tilted_y = particle.y * cos_tilt - turned_z * sin_tilt;
        let tilted_z = particle.y * sin_tilt + turned_z * cos_tilt;
        let push = bounded_push(field.pushes[index]);
        let reach = base * (1.0 + push);
        let lens = 1.0 / (1.0 - tilted_z * DEPTH);
        field.xs[index] = geometry.centre + turned_x * reach * lens;
        field.ys[index] = geometry.centre + tilted_y * reach * lens;
        field.radii[index] = particle.dot * geometry.size * lens;
        field.buckets[index] = bucket_of(tilted_z);
    }
}

fn alpha_of_bucket(bucket: usize) -> f64 {
    let share = (bucket as f64 + 0.5) / ALPHA_BUCKETS as f64;
    MIN_ALPHA + share * (MAX_ALPHA - MIN_ALPHA)
}

/// Every dot of one depth in one path, so a few hundred dots cost a few
/// fills.
fn fill_bucket(pen: &Pen, field: &ParticleField, bucket: usize, alpha: f64, color: &str) {
    if alpha < 0.01 {
        return;
    }
    pen.set_alpha(alpha);
    pen.set_fill(color);
    pen.begin_path();
    for (index, dot_bucket) in field.buckets.iter().enumerate() {
        if *dot_bucket != bucket {
            continue;
        }
        let radius = field.radii[index];
        let x = field.xs[index];
        let y = field.ys[index];
        pen.move_to(x + radius, y);
        pen.arc(x, y, radius, 0.0, TAU);
    }
    pen.fill();
}

/// Neutral while the sphere listens, in the brand colour while the agent
/// speaks; nearer dots are stronger.
pub fn draw_field(
    pen: &Pen,
    geometry: FieldGeometry,
    field: &mut ParticleField,
    frame: &FieldFrame,
    palette: &FieldPalette,
) {
    pen.clear(geometry.size);
    project_field(field, geometry, frame);
    let brightness = blend_of(&BRIGHTNESS, &frame.weights);
    let ink = ink_of(&frame.weights);
    for bucket in 0..ALPHA_BUCKETS {
        let alpha = alpha_of_bucket(bucket) * brightness;
        let neutral = alpha * (1.0 - ink);
        let branded = alpha * ink;
        fill_bucket(pen, field, bucket, neutral, &palette.foreground);
        fill_bucket(pen, field, bucket, branded, &palette.primary);
    }
}
