const STREAM_STEP: u32 = 0x6d2b_79f5;

const UINT32_RANGE: f64 = 4_294_967_296.0;

const FIRST_PRIME: u32 = 73_856_093;

const SECOND_PRIME: u32 = 19_349_663;

/// Numbers from 0 to 1 that are the same on each run.
#[derive(Clone, Copy, Debug)]
pub struct Seeded {
    state: u32,
}

impl Seeded {
    pub fn new(seed: u32) -> Self {
        Self { state: seed }
    }

    pub fn next(&mut self) -> f64 {
        self.state = self.state.wrapping_add(STREAM_STEP);
        let shifted = self.state >> 15;
        let folded = self.state ^ shifted;
        let odd = self.state | 1;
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
}

pub fn seed_of(first: u32, second: u32) -> u32 {
    let first_hash = first.wrapping_mul(FIRST_PRIME);
    let second_hash = second.wrapping_mul(SECOND_PRIME);
    first_hash ^ second_hash
}
