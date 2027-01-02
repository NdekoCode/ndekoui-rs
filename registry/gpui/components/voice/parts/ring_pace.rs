use crate::components::lib::speech_envelope::speech_level_at;

pub const POLL_MS: u64 = 125;

pub const POLL_S: f64 = POLL_MS as f64 / 1000.0;

pub const BASE_PACE: i32 = 10;

pub const START_LEVEL: f64 = 0.3;

const TENTHS: f64 = 10.0;

const SLOWEST_PACE: f64 = 6.0;

const FASTEST_PACE: f64 = 22.0;

const HEARD_SEED: f64 = 0.9;

const WINDOW_SAMPLES: u32 = 4;

const SIMULATED_GAIN: f64 = 1.3;

pub fn rate_of(pace: i32) -> f64 {
    f64::from(pace) / TENTHS
}

pub fn pace_of(level: f64) -> i32 {
    let span = FASTEST_PACE - SLOWEST_PACE;
    let climb = span * level;
    let exact = SLOWEST_PACE + climb;
    exact.round() as i32
}

pub fn heard_level_of(elapsed: f64) -> f64 {
    let samples = f64::from(WINDOW_SAMPLES);
    let poll = POLL_MS as f64;
    let mut total = 0.0;
    for sample in 0..WINDOW_SAMPLES {
        let share = f64::from(sample) / samples;
        let age = share * poll;
        let time = elapsed - age;
        total += speech_level_at(time, HEARD_SEED);
    }
    let mean = total / samples;
    let gained = mean * SIMULATED_GAIN;
    gained.min(1.0)
}
