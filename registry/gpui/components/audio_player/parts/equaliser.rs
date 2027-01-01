use crate::components::lib::speech_envelope::speech_level_at;

const TRACK_SEED: f64 = 0.0;

const BAND_SEED_STEP: f64 = 1.9;

const LEAST_SHARE: f64 = 0.35;

const DECIBELS_PER_TENFOLD: f64 = 20.0;

fn loudness_of(gain: f64) -> f64 {
    let exponent = gain / DECIBELS_PER_TENFOLD;
    10_f64.powf(exponent)
}

fn share_of_band(index: usize, time: f64) -> f64 {
    let seed = (index + 1) as f64 * BAND_SEED_STEP;
    LEAST_SHARE + speech_level_at(time, seed)
}

/// The level of a simulated track after the bands. The loudest band sets how much the whole is lowered first,
/// as a real board does so that nothing clips.
pub fn equalised_level_of(time: f64, gains: &[f64]) -> f64 {
    let highest = gains.iter().copied().fold(0.0, f64::max);
    let lowered = loudness_of(-highest);
    let mut whole = 0.0;
    let mut kept = 0.0;
    for (index, gain) in gains.iter().enumerate() {
        let share = share_of_band(index, time);
        whole += share;
        kept += share * loudness_of(*gain);
    }
    let level = speech_level_at(time, TRACK_SEED) * lowered;
    let has_bands = whole > 0.0;
    if has_bands {
        return level * kept / whole;
    }
    level
}
