const UINT_RANGE: f64 = 4_294_967_296.0;

const MULTIPLIER: u32 = 1_664_525;

const INCREMENT: u32 = 1_013_904_223;

/// Numbers between 0 and 1 drawn from a seed, the same on the server and in the browser, so sample
/// data never changes between two renders.
pub struct SeededRandom {
    state: u32,
}

impl SeededRandom {
    /// The next number between 0 and 1.
    pub fn draw(&mut self) -> f64 {
        let multiplied = self.state.wrapping_mul(MULTIPLIER);
        self.state = multiplied.wrapping_add(INCREMENT);
        f64::from(self.state) / UINT_RANGE
    }
}

pub fn seeded_random(seed: u32) -> SeededRandom {
    SeededRandom { state: seed }
}

/// A draw between -1 and 1 that favours small steps, from two flat draws.
#[allow(dead_code)]
pub fn spread_of(random: &mut SeededRandom) -> f64 {
    let first = random.draw();
    let second = random.draw();
    first + second - 1.0
}
