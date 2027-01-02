use std::f64::consts::{PI, TAU};

const GOLDEN_SHARE: f64 = 0.618_033_988_7;

const SPHERE_SPIN: f64 = 0.1;

const SPHERE_TILT: f64 = 0.38;

const RING_SPIN: f64 = 0.16;

const RING_TILT: f64 = -0.2;

const RING_BANDS: usize = 3;

const WAVE_ROWS: usize = 18;

const WAVE_SPEED: f64 = 0.55;

/// The same numbers on each draw, from a seed.
pub struct Chance {
    state: u32,
}

impl Chance {
    pub fn new(seed: u32) -> Self {
        Self { state: seed }
    }

    /// From 0 to 1.
    pub fn next(&mut self) -> f64 {
        self.state = self.state.wrapping_add(0x6d2b_79f5);
        let state = self.state;
        let folded = state ^ (state >> 15);
        let first = folded.wrapping_mul(state | 1);
        let refolded = first ^ (first >> 7);
        let second = refolded.wrapping_mul(first | 61);
        let mixed = first ^ first.wrapping_add(second);
        let settled = mixed ^ (mixed >> 14);
        f64::from(settled) / 4_294_967_296.0
    }
}

/// A point of a shape, from the middle of the shape.
#[derive(Clone, Copy, Default)]
pub struct Spark {
    pub x: f64,
    pub y: f64,
    pub light: f64,
}

struct SpherePoint {
    x: f64,
    y: f64,
    z: f64,
}

struct RingPoint {
    turn: f64,
    reach: f64,
    lift: f64,
}

struct WavePoint {
    x: f64,
    depth: f64,
}

enum Form {
    Sphere {
        points: Vec<SpherePoint>,
        radius: f64,
    },
    Ring {
        points: Vec<RingPoint>,
        radius_x: f64,
        radius_y: f64,
    },
    Wave {
        points: Vec<WavePoint>,
        wavelength: f64,
        band: f64,
        amplitude: f64,
    },
}

/// The points of a shape at a moment.
pub struct Cloud {
    form: Form,
    pub sparks: Vec<Spark>,
}

fn light_of_depth(depth: f64) -> f64 {
    let front = depth * 0.5 + 0.5;
    front.powf(1.6)
}

fn sphere_point_of(index: usize, count: usize) -> SpherePoint {
    let golden_angle = PI * (3.0 - 5.0_f64.sqrt());
    let share = (index as f64 + 0.5) / count as f64;
    let height = 1.0 - 2.0 * share;
    let ring_radius = (1.0 - height * height).sqrt();
    let turn = index as f64 * golden_angle;
    SpherePoint {
        x: turn.cos() * ring_radius,
        y: height,
        z: turn.sin() * ring_radius,
    }
}

fn ring_point_of(index: usize, radius_y: f64, chance: &mut Chance) -> RingPoint {
    let share = (index as f64 * GOLDEN_SHARE).fract();
    let band = index % RING_BANDS;
    let band_reach = 0.93 + band as f64 * 0.07;
    let wobble = (chance.next() - 0.5) * 0.03;
    RingPoint {
        turn: share * TAU,
        reach: band_reach + wobble,
        lift: (chance.next() - 0.5) * radius_y * 0.08,
    }
}

fn wave_point_of(index: usize, columns: usize, width: f64) -> WavePoint {
    let column = index / WAVE_ROWS;
    let row = index % WAVE_ROWS;
    let across = column as f64 / (columns - 1) as f64;
    WavePoint {
        x: (across - 0.5) * width * 1.08,
        depth: row as f64 / (WAVE_ROWS - 1) as f64,
    }
}

impl Cloud {
    fn new(form: Form, count: usize) -> Self {
        let mut cloud = Self {
            form,
            sparks: vec![Spark::default(); count],
        };
        cloud.advance(0.0);
        cloud
    }

    pub fn sphere(count: usize, radius: f64) -> Self {
        let points = (0..count).map(|index| sphere_point_of(index, count));
        let points = points.collect();
        Self::new(Form::Sphere { points, radius }, count)
    }

    pub fn ring(count: usize, radius_x: f64, radius_y: f64, chance: &mut Chance) -> Self {
        let points = (0..count).map(|index| ring_point_of(index, radius_y, chance));
        let form = Form::Ring {
            points: points.collect(),
            radius_x,
            radius_y,
        };
        Self::new(form, count)
    }

    pub fn wave(count: usize, width: f64, height: f64) -> Self {
        let columns = count.div_ceil(WAVE_ROWS).max(2);
        let points = (0..count).map(|index| wave_point_of(index, columns, width));
        let form = Form::Wave {
            points: points.collect(),
            wavelength: width * 0.5,
            band: height * 0.36,
            amplitude: height * 0.11,
        };
        Self::new(form, count)
    }

    pub fn advance(&mut self, time: f64) {
        let sparks = self.sparks.iter_mut();
        match &self.form {
            Form::Sphere { points, radius } => {
                let (sin_yaw, cos_yaw) = (time * SPHERE_SPIN).sin_cos();
                let (sin_tilt, cos_tilt) = SPHERE_TILT.sin_cos();
                for (spark, base) in sparks.zip(points) {
                    let turned_x = base.x * cos_yaw + base.z * sin_yaw;
                    let turned_z = base.z * cos_yaw - base.x * sin_yaw;
                    let tilted_y = base.y * cos_tilt - turned_z * sin_tilt;
                    let tilted_z = base.y * sin_tilt + turned_z * cos_tilt;
                    *spark = Spark {
                        x: turned_x * radius,
                        y: tilted_y * radius,
                        light: light_of_depth(tilted_z),
                    };
                }
            }
            Form::Ring {
                points,
                radius_x,
                radius_y,
            } => {
                let drift = time * RING_SPIN;
                let (sin_tilt, cos_tilt) = RING_TILT.sin_cos();
                for (spark, base) in sparks.zip(points) {
                    let (sin_angle, cos_angle) = (base.turn + drift).sin_cos();
                    let ellipse_x = cos_angle * radius_x * base.reach;
                    let ellipse_y = sin_angle * radius_y * base.reach + base.lift;
                    *spark = Spark {
                        x: ellipse_x * cos_tilt - ellipse_y * sin_tilt,
                        y: ellipse_x * sin_tilt + ellipse_y * cos_tilt,
                        light: light_of_depth(sin_angle),
                    };
                }
            }
            Form::Wave {
                points,
                wavelength,
                band,
                amplitude,
            } => {
                let phase = time * WAVE_SPEED;
                for (spark, base) in sparks.zip(points) {
                    let depth = base.depth;
                    let angle = base.x / wavelength * TAU + phase + depth * 2.4;
                    let swell = angle.sin();
                    let baseline = (depth - 0.5) * band;
                    let reach_of_row = 0.45 + depth * 0.75;
                    let crest = swell * 0.5 + 0.5;
                    *spark = Spark {
                        x: base.x,
                        y: baseline + swell * amplitude * reach_of_row,
                        light: 0.1 + depth * 0.62 + crest * 0.28,
                    };
                }
            }
        }
    }
}
