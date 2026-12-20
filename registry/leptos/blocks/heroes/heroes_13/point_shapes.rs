//! The shapes the points of the backdrop gather into, each turning on its
//! own, and the seeded numbers that place them.

use std::f64::consts::PI;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ShapeId {
    Sphere,
    Ring,
    Wave,
}

const FULL_TURN: f64 = PI * 2.0;

/// `Math.PI * (3 - Math.sqrt(5))`.
const GOLDEN_ANGLE: f64 = 2.399_963_229_728_653;

const GOLDEN_SHARE: f64 = 0.618_033_988_7;

const SPHERE_SPIN: f64 = 0.1;

const SPHERE_TILT: f64 = 0.38;

const RING_SPIN: f64 = 0.16;

const RING_TILT: f64 = -0.2;

const RING_BANDS: usize = 3;

const WAVE_ROWS: usize = 18;

const WAVE_SPEED: f64 = 0.55;

const STREAM_STEP: u32 = 0x6d2b_79f5;

const UINT32_RANGE: f64 = 4_294_967_296.0;

/// The next number of a stream, from 0 to 1. The arithmetic wraps on 32
/// bits, as JavaScript's `Math.imul` and `>>>` do.
fn drawn_from(state: &mut u32) -> f64 {
    *state = state.wrapping_add(STREAM_STEP);
    let shifted = *state >> 15;
    let folded = *state ^ shifted;
    let odd = *state | 1;
    let first = folded.wrapping_mul(odd);
    let reshifted = first >> 7;
    let refolded = first ^ reshifted;
    let salted = first | 61;
    let second = refolded.wrapping_mul(salted);
    let summed = first.wrapping_add(second);
    let mixed = first ^ summed;
    let last_shift = mixed >> 14;
    let settled = mixed ^ last_shift;
    f64::from(settled) / UINT32_RANGE
}

/// The same stream of numbers from 0 to 1 for the same seed, so a shape
/// never changes between two renders.
pub fn random_of(seed: u32) -> impl FnMut() -> f64 {
    let mut state = seed;
    move || drawn_from(&mut state)
}

fn light_of_depth(depth: f64) -> f64 {
    let front = depth * 0.5 + 0.5;
    front.powf(1.6)
}

/// What a shape keeps to turn its points: their places at rest.
enum Form {
    Sphere {
        base_x: Vec<f64>,
        base_y: Vec<f64>,
        base_z: Vec<f64>,
        radius: f64,
    },
    Ring {
        turns: Vec<f64>,
        reach: Vec<f64>,
        lift: Vec<f64>,
        radius_x: f64,
        radius_y: f64,
    },
    Wave {
        row_of: Vec<f64>,
        wavelength: f64,
        band: f64,
        amplitude: f64,
    },
}

/// The points of a shape around its centre, with how lit each one is.
pub struct Cloud {
    pub x: Vec<f64>,
    pub y: Vec<f64>,
    pub light: Vec<f64>,
    form: Form,
}

impl Cloud {
    fn of(count: usize, form: Form) -> Self {
        Self {
            x: vec![0.0; count],
            y: vec![0.0; count],
            light: vec![0.0; count],
            form,
        }
    }

    /// Turns the shape to where it stands `time` seconds in.
    pub fn advance(&mut self, time: f64) {
        let Self { x, y, light, form } = self;
        match form {
            Form::Sphere {
                base_x,
                base_y,
                base_z,
                radius,
            } => {
                let base = [base_x.as_slice(), base_y.as_slice(), base_z.as_slice()];
                turn_sphere(base, *radius, time, x, y, light);
            }
            Form::Ring {
                turns,
                reach,
                lift,
                radius_x,
                radius_y,
            } => {
                let base = [turns.as_slice(), reach.as_slice(), lift.as_slice()];
                turn_ring(base, *radius_x, *radius_y, time, x, y, light);
            }
            Form::Wave {
                row_of,
                wavelength,
                band,
                amplitude,
            } => {
                let swell = [*wavelength, *band, *amplitude];
                roll_wave(row_of, swell, time, x, y, light);
            }
        }
    }
}

fn turn_sphere(
    [base_x, base_y, base_z]: [&[f64]; 3],
    radius: f64,
    time: f64,
    x: &mut [f64],
    y: &mut [f64],
    light: &mut [f64],
) {
    let cos_tilt = SPHERE_TILT.cos();
    let sin_tilt = SPHERE_TILT.sin();
    let yaw = time * SPHERE_SPIN;
    let cos_yaw = yaw.cos();
    let sin_yaw = yaw.sin();
    for index in 0..x.len() {
        let turned_x = base_x[index] * cos_yaw + base_z[index] * sin_yaw;
        let turned_z = base_z[index] * cos_yaw - base_x[index] * sin_yaw;
        let tilted_y = base_y[index] * cos_tilt - turned_z * sin_tilt;
        let tilted_z = base_y[index] * sin_tilt + turned_z * cos_tilt;
        x[index] = turned_x * radius;
        y[index] = tilted_y * radius;
        light[index] = light_of_depth(tilted_z);
    }
}

fn turn_ring(
    [turns, reach, lift]: [&[f64]; 3],
    radius_x: f64,
    radius_y: f64,
    time: f64,
    x: &mut [f64],
    y: &mut [f64],
    light: &mut [f64],
) {
    let cos_tilt = RING_TILT.cos();
    let sin_tilt = RING_TILT.sin();
    let drift = time * RING_SPIN;
    for index in 0..x.len() {
        let angle = turns[index] + drift;
        let cos_angle = angle.cos();
        let sin_angle = angle.sin();
        let ellipse_x = cos_angle * radius_x * reach[index];
        let ellipse_y = sin_angle * radius_y * reach[index] + lift[index];
        x[index] = ellipse_x * cos_tilt - ellipse_y * sin_tilt;
        y[index] = ellipse_x * sin_tilt + ellipse_y * cos_tilt;
        light[index] = light_of_depth(sin_angle);
    }
}

fn roll_wave(
    row_of: &[f64],
    [wavelength, band, amplitude]: [f64; 3],
    time: f64,
    x: &[f64],
    y: &mut [f64],
    light: &mut [f64],
) {
    let phase = time * WAVE_SPEED;
    for index in 0..x.len() {
        let depth = row_of[index];
        let along = x[index] / wavelength * FULL_TURN;
        let swell = (along + phase + depth * 2.4).sin();
        let baseline = (depth - 0.5) * band;
        let reach_of_row = 0.45 + depth * 0.75;
        y[index] = baseline + swell * amplitude * reach_of_row;
        let crest = swell * 0.5 + 0.5;
        light[index] = 0.1 + depth * 0.62 + crest * 0.28;
    }
}

pub fn sphere_cloud(count: usize, radius: f64) -> Cloud {
    let mut base_x = vec![0.0; count];
    let mut base_y = vec![0.0; count];
    let mut base_z = vec![0.0; count];
    let total = count as f64;
    for index in 0..count {
        let place = index as f64;
        let share = (place + 0.5) / total;
        let height = 1.0 - 2.0 * share;
        let ring_radius = (1.0 - height * height).sqrt();
        let turn = place * GOLDEN_ANGLE;
        base_x[index] = turn.cos() * ring_radius;
        base_y[index] = height;
        base_z[index] = turn.sin() * ring_radius;
    }
    let form = Form::Sphere {
        base_x,
        base_y,
        base_z,
        radius,
    };
    let mut cloud = Cloud::of(count, form);
    cloud.advance(0.0);
    cloud
}

pub fn ring_cloud(
    count: usize,
    radius_x: f64,
    radius_y: f64,
    random: &mut impl FnMut() -> f64,
) -> Cloud {
    let mut turns = vec![0.0; count];
    let mut reach = vec![0.0; count];
    let mut lift = vec![0.0; count];
    for index in 0..count {
        let place = index as f64;
        let share = (place * GOLDEN_SHARE) % 1.0;
        let band = index % RING_BANDS;
        let band_reach = 0.93 + band as f64 * 0.07;
        let wobble = (random() - 0.5) * 0.03;
        turns[index] = share * FULL_TURN;
        reach[index] = band_reach + wobble;
        lift[index] = (random() - 0.5) * radius_y * 0.08;
    }
    let form = Form::Ring {
        turns,
        reach,
        lift,
        radius_x,
        radius_y,
    };
    let mut cloud = Cloud::of(count, form);
    cloud.advance(0.0);
    cloud
}

pub fn wave_cloud(count: usize, width: f64, height: f64) -> Cloud {
    let mut x = vec![0.0; count];
    let mut row_of = vec![0.0; count];
    let columns = count.div_ceil(WAVE_ROWS);
    let last_column = columns as f64 - 1.0;
    let last_row = (WAVE_ROWS - 1) as f64;
    for index in 0..count {
        let column = (index / WAVE_ROWS) as f64;
        let row = (index % WAVE_ROWS) as f64;
        let across = column / last_column;
        x[index] = (across - 0.5) * width * 1.08;
        row_of[index] = row / last_row;
    }
    let form = Form::Wave {
        row_of,
        wavelength: width * 0.5,
        band: height * 0.36,
        amplitude: height * 0.11,
    };
    let mut cloud = Cloud::of(count, form);
    cloud.x = x;
    cloud.advance(0.0);
    cloud
}
