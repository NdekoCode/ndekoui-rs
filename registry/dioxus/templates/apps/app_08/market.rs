const HISTORY_MINUTES: u32 = 360;

const STEPS_PER_MINUTE: u32 = 6;

const SPREAD_SHARE: f64 = 0.000_35;

pub const BOOK_DEPTH: u32 = 8;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Noise {
    state: u32,
}

impl Noise {
    pub fn new(seed: u32) -> Self {
        let state = seed.wrapping_mul(2_654_435_761).wrapping_add(12_345);
        Self { state }
    }

    pub fn share(&mut self) -> f64 {
        let grown = self.state.wrapping_mul(1_664_525);
        self.state = grown.wrapping_add(1_013_904_223);
        let high_bits = self.state >> 8;
        f64::from(high_bits) / 16_777_216.0
    }

    pub fn swing(&mut self) -> f64 {
        self.share() * 2.0 - 1.0
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Candle {
    pub minute: u32,
    pub open: i64,
    pub high: i64,
    pub low: i64,
    pub close: i64,
    pub volume: u32,
}

impl Candle {
    fn starting_at(minute: u32, price: i64) -> Self {
        Self {
            minute,
            open: price,
            high: price,
            low: price,
            close: price,
            volume: 0,
        }
    }

    fn take(&mut self, price: i64, volume: u32) {
        self.high = self.high.max(price);
        self.low = self.low.min(price);
        self.close = price;
        self.volume += volume;
    }

    fn absorb(&mut self, later: &Self) {
        self.high = self.high.max(later.high);
        self.low = self.low.min(later.low);
        self.close = later.close;
        self.volume += later.volume;
    }

    pub fn is_up(&self) -> bool {
        self.close >= self.open
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Level {
    pub price: i64,
    pub size: u32,
    pub total: u32,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Market {
    pub price: i64,
    pub last_step: i64,
    pub candles: Vec<Candle>,
    anchor: f64,
    noise: Noise,
    steps: u32,
    seed: u32,
}

impl Market {
    pub fn new(seed: u32, close: i64) -> Self {
        let mut noise = Noise::new(seed);
        let drift = 1.0 + noise.swing() * 0.02;
        let mut market = Self {
            price: close,
            last_step: 0,
            candles: vec![Candle::starting_at(0, close)],
            anchor: close as f64 * drift,
            noise,
            steps: 0,
            seed,
        };
        let steps = HISTORY_MINUTES * STEPS_PER_MINUTE;
        for _ in 1..steps {
            market.step();
        }
        market
    }

    pub fn step(&mut self) {
        let price = self.price as f64;
        let push = self.noise.swing() * price * 0.0011;
        let pull = (self.anchor - price) * 0.004;
        let next = (price + push + pull).round() as i64;
        let volume = (self.noise.share() * 900.0) as u32 + 40;
        self.last_step = next - self.price;
        self.price = next.max(1);
        self.steps += 1;
        let minute = self.steps / STEPS_PER_MINUTE;
        let last_minute = self.candles.last().map_or(0, |candle| candle.minute);
        if minute > last_minute {
            self.candles.push(Candle::starting_at(minute, self.price));
        }
        if let Some(candle) = self.candles.last_mut() {
            candle.take(self.price, volume);
        }
    }

    fn half_spread(&self) -> i64 {
        let wide = self.price as f64 * SPREAD_SHARE;
        (wide.round() as i64).max(1)
    }

    pub fn ask(&self) -> i64 {
        self.price + self.half_spread()
    }

    pub fn bid(&self) -> i64 {
        self.price - self.half_spread()
    }

    pub fn levels(&self, is_ask: bool) -> Vec<Level> {
        let gap = self.half_spread();
        let mut total = 0;
        let mut levels = Vec::new();
        for place in 0..BOOK_DEPTH {
            let away = i64::from(place) * gap;
            let price = self.level_price(is_ask, away);
            let mut noise = Noise::new(self.level_seed(is_ask, place));
            let depth = f64::from(place + 2) * 60.0;
            let size = (noise.share() * depth) as u32 + 12;
            total += size;
            levels.push(Level { price, size, total });
        }
        levels
    }

    fn level_price(&self, is_ask: bool, away: i64) -> i64 {
        if is_ask {
            return self.ask() + away;
        }
        self.bid() - away
    }

    fn level_seed(&self, is_ask: bool, place: u32) -> u32 {
        let beat = (self.steps + place) / 3;
        let side = u32::from(is_ask);
        beat * 97 + place * 13 + side * 7 + self.seed
    }

    pub fn grouped(&self, minutes: u32) -> Vec<Candle> {
        let mut groups: Vec<Candle> = Vec::new();
        for candle in &self.candles {
            let start = candle.minute / minutes * minutes;
            match groups.last_mut() {
                Some(group) if group.minute == start => group.absorb(candle),
                _ => {
                    let first = Candle {
                        minute: start,
                        ..*candle
                    };
                    groups.push(first);
                }
            }
        }
        groups
    }
}
