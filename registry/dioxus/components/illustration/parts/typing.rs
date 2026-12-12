use crate::components::lib::speech_envelope::noise_at;

const SHORTEST_STRETCH: f64 = 0.55;

const STRETCH_SPAN: f64 = 0.95;

/// A person does not type at a steady pace: the wait after each key
/// stretches or shrinks around `character_ms`, the same way on every
/// round. A scene picks its own `seed` so two scenes do not type in step.
/// The wait is in whole milliseconds, as a timer counts them.
pub fn key_hold_of(index: usize, character_ms: f64, seed: f64) -> u64 {
    let noise = noise_at(index as f64, seed);
    let stretch = SHORTEST_STRETCH + noise * STRETCH_SPAN;
    let hold = character_ms * stretch;
    hold as u64
}
