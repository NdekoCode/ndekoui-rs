//! A voice's loudness drawn from a few waves: syllables, words and phrases
//! rise and fall at their own pace over a fine grain, so bars that follow
//! it look like someone speaking. It also gives a steady number for an
//! index, so drawn shapes never flicker between renders.

use std::f64::consts::TAU;

const SYLLABLE_HERTZ: f64 = 4.7;
const WORD_HERTZ: f64 = 1.4;
const PHRASE_HERTZ: f64 = 0.31;
const GRAIN_HERTZ: f64 = 11.3;

/// A sine wave of `hertz` at `seconds`, moved by `offset`, between 0 and 1.
fn wave_at(seconds: f64, hertz: f64, offset: f64) -> f64 {
    let turns = seconds * hertz;
    let angle = turns * TAU + offset;
    let sine = angle.sin();
    (sine + 1.0) / 2.0
}

/// 0 below `edge_start`, 1 above `edge_end`, and a smooth rise between.
fn smooth_step(edge_start: f64, edge_end: f64, value: f64) -> f64 {
    let span = edge_end - edge_start;
    let progress = (value - edge_start) / span;
    let at_least_zero = progress.max(0.0);
    let bounded = at_least_zero.min(1.0);
    let easing = 3.0 - 2.0 * bounded;
    bounded * bounded * easing
}

/// `speechLevelAt`: the voice's level at `time`, in milliseconds, between 0
/// and 1. The same time and seed always give the same level.
pub fn speech_level_at(time: f64, seed: f64) -> f64 {
    let seconds = time / 1000.0;
    let syllables = wave_at(seconds, SYLLABLE_HERTZ, seed);
    let words = wave_at(seconds, WORD_HERTZ, seed * 1.9);
    let phrases = wave_at(seconds, PHRASE_HERTZ, seed * 0.7);
    let grain = wave_at(seconds, GRAIN_HERTZ, seed * 3.1);
    let voiced = smooth_step(0.2, 0.45, phrases);
    let word_shape = 0.35 + words * 0.65;
    let syllable_shape = syllables * syllables;
    let texture = 0.85 + grain * 0.15;
    let level = syllable_shape * word_shape * voiced * texture;
    let lifted = level * 1.25;
    lifted.min(1.0)
}

/// `noiseAt`: a steady number between 0 and 1 for `index`, so drawn shapes
/// never flicker between renders.
pub fn noise_at(index: f64, seed: f64) -> f64 {
    let angle = index * 12.9898 + seed * 78.233;
    let sine = angle.sin() * 43758.5453;
    sine - sine.floor()
}
