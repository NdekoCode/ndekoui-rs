//! Numbers drawn from a seed, the same on the server and in the browser.

const STREAM_STEP: u32 = 0x6d2b_79f5;

const UINT32_RANGE: f64 = 4_294_967_296.0;

const FIRST_PRIME: u32 = 73_856_093;

const SECOND_PRIME: u32 = 19_349_663;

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

/// A stream of numbers from 0 to 1, the same for the same seed on the
/// server and in the browser, so a generated picture never changes between
/// two renders.
pub fn random_of(seed: u32) -> impl FnMut() -> f64 {
    let mut state = seed;
    move || drawn_from(&mut state)
}

/// One seed out of two numbers, so each part of a picture draws from a
/// stream of its own.
pub fn seed_of(first: u32, second: u32) -> u32 {
    let first_hash = first.wrapping_mul(FIRST_PRIME);
    let second_hash = second.wrapping_mul(SECOND_PRIME);
    first_hash ^ second_hash
}

/// `randomOf`, as page JavaScript a scene body declares before it uses
/// it: the same stream as `random_of` for the same seed.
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
