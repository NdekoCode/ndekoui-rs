use crate::components::lib::speech_envelope::noise_at;

const SHORTEST_STRETCH: f64 = 0.55;

const STRETCH_SPAN: f64 = 0.95;

pub fn key_hold_of(index: usize, character_ms: f64, seed: f64) -> u64 {
    let noise = noise_at(index as f64, seed);
    let stretch = SHORTEST_STRETCH + noise * STRETCH_SPAN;
    let hold = character_ms * stretch;
    hold as u64
}
