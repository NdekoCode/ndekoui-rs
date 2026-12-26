const STREAM_STEP: u32 = 0x6d2b_79f5;

const UINT32_RANGE: f64 = 4_294_967_296.0;

const FIRST_PRIME: u32 = 73_856_093;

const SECOND_PRIME: u32 = 19_349_663;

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

pub fn random_of(seed: u32) -> impl FnMut() -> f64 {
    let mut state = seed;
    move || drawn_from(&mut state)
}

pub fn seed_of(first: u32, second: u32) -> u32 {
    let first_hash = first.wrapping_mul(FIRST_PRIME);
    let second_hash = second.wrapping_mul(SECOND_PRIME);
    first_hash ^ second_hash
}

pub const SEEDED_JS: &str = r#"
function randomOf(seed) {
  let state = seed >>> 0;
  function next() {
    const stepped = state + 0x6d2b79f5;
    state = stepped >>> 0;
    const shifted = state >>> 15;
    const folded = state ^ shifted;
    const odd = state | 1;
    const first = Math.imul(folded, odd);
    const reshifted = first >>> 7;
    const refolded = first ^ reshifted;
    const salted = first | 61;
    const second = Math.imul(refolded, salted);
    const summed = first + second;
    const mixed = first ^ summed;
    const lastShift = mixed >>> 14;
    const settled = mixed ^ lastShift;
    const positive = settled >>> 0;
    return positive / 4294967296;
  }
  return next;
}
"#;
