#![allow(dead_code, reason = "a screen uses only some of the figures")]

use crate::components::ui::candle_chart::Candle;
use crate::components::ui::order_book::BookLevel;

const YEAR_DAYS: usize = 365;

const LAST_DAY: usize = 351;

const MONTHS: [(&str, usize); 12] = [
    ("Jan", 31),
    ("Feb", 28),
    ("Mar", 31),
    ("Apr", 30),
    ("May", 31),
    ("Jun", 30),
    ("Jul", 31),
    ("Aug", 31),
    ("Sep", 30),
    ("Oct", 31),
    ("Nov", 30),
    ("Dec", 31),
];

const SESSION_START: usize = 570;

const SESSION_MINUTES: usize = 390;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Listing {
    pub symbol: &'static str,
    pub name: &'static str,
    pub sector: &'static str,
    pub price: f64,
    pub previous: f64,
    pub volume: f64,
    pub seed: u32,
}

impl Listing {
    pub fn change(&self) -> f64 {
        let moved = self.price - self.previous;
        moved / self.previous * 100.0
    }
}

pub static LISTINGS: [Listing; 10] = [
    Listing {
        symbol: "HLDN",
        name: "Halden Works",
        sector: "Industrials",
        price: 184.32,
        previous: 181.05,
        volume: 4_820_000.0,
        seed: 11,
    },
    Listing {
        symbol: "KAIO",
        name: "Kaio Robotics",
        sector: "Technology",
        price: 92.48,
        previous: 88.1,
        volume: 12_640_000.0,
        seed: 23,
    },
    Listing {
        symbol: "LMRA",
        name: "Lumera Optics",
        sector: "Technology",
        price: 241.1,
        previous: 244.92,
        volume: 3_110_000.0,
        seed: 37,
    },
    Listing {
        symbol: "NVRA",
        name: "Novera Grid",
        sector: "Energy",
        price: 57.26,
        previous: 56.41,
        volume: 7_350_000.0,
        seed: 41,
    },
    Listing {
        symbol: "FRNW",
        name: "Fernway Foods",
        sector: "Consumer",
        price: 38.94,
        previous: 39.62,
        volume: 2_280_000.0,
        seed: 53,
    },
    Listing {
        symbol: "SLTA",
        name: "Solenta Health",
        sector: "Health",
        price: 129.77,
        previous: 126.3,
        volume: 5_930_000.0,
        seed: 67,
    },
    Listing {
        symbol: "ORTL",
        name: "Orbitel Networks",
        sector: "Technology",
        price: 73.05,
        previous: 76.88,
        volume: 9_470_000.0,
        seed: 71,
    },
    Listing {
        symbol: "QLLN",
        name: "Quillon Paper",
        sector: "Materials",
        price: 21.63,
        previous: 21.6,
        volume: 1_140_000.0,
        seed: 83,
    },
    Listing {
        symbol: "TDWL",
        name: "Tidewell Shipping",
        sector: "Industrials",
        price: 64.18,
        previous: 66.02,
        volume: 2_760_000.0,
        seed: 97,
    },
    Listing {
        symbol: "BRKN",
        name: "Brackenridge Homes",
        sector: "Consumer",
        price: 112.4,
        previous: 110.86,
        volume: 1_890_000.0,
        seed: 101,
    },
];

pub fn listing_of(symbol: &str) -> &'static Listing {
    let listing = LISTINGS.iter().find(|listing| listing.symbol == symbol);
    listing.unwrap_or(&LISTINGS[0])
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Noise {
    state: u32,
}

impl Noise {
    pub fn new(seed: u32) -> Self {
        Self {
            state: seed.wrapping_mul(2_654_435_761).wrapping_add(12_345),
        }
    }

    pub fn share(&mut self) -> f64 {
        let multiplied = self.state.wrapping_mul(1_664_525);
        self.state = multiplied.wrapping_add(1_013_904_223);
        let high = self.state >> 8;
        f64::from(high) / f64::from(1_u32 << 24)
    }

    pub fn swing(&mut self) -> f64 {
        self.share() * 2.0 - 1.0
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Interval {
    FiveMinutes,
    Hour,
    Day,
    Week,
}

pub const INTERVALS: [Interval; 4] = [
    Interval::FiveMinutes,
    Interval::Hour,
    Interval::Day,
    Interval::Week,
];

impl Interval {
    pub fn id(self) -> &'static str {
        match self {
            Self::FiveMinutes => "5m",
            Self::Hour => "1h",
            Self::Day => "1D",
            Self::Week => "1W",
        }
    }

    pub fn from_id(id: &str) -> Self {
        let found = INTERVALS.into_iter().find(|interval| interval.id() == id);
        found.unwrap_or(Self::Day)
    }

    pub fn words(self) -> &'static str {
        match self {
            Self::FiveMinutes => "5 minute",
            Self::Hour => "hourly",
            Self::Day => "daily",
            Self::Week => "weekly",
        }
    }

    fn swing(self) -> f64 {
        match self {
            Self::FiveMinutes => 0.0022,
            Self::Hour => 0.006,
            Self::Day => 0.016,
            Self::Week => 0.034,
        }
    }

    fn salt(self) -> u32 {
        match self {
            Self::FiveMinutes => 1,
            Self::Hour => 2,
            Self::Day => 3,
            Self::Week => 4,
        }
    }

    fn label(self, bars_back: usize) -> String {
        match self {
            Self::FiveMinutes => time_label_of(bars_back, 5),
            Self::Hour => time_label_of(bars_back, 60),
            Self::Day => date_label_of(calendar_days_of(bars_back)),
            Self::Week => date_label_of(bars_back * 7),
        }
    }
}

fn calendar_days_of(trading_days: usize) -> usize {
    let weekends = trading_days / 5;
    trading_days + weekends * 2
}

pub fn date_label_of(days_back: usize) -> String {
    let wrapped = days_back % YEAR_DAYS;
    let mut day = (LAST_DAY + YEAR_DAYS - wrapped) % YEAR_DAYS;
    for (month, length) in MONTHS {
        if day < length {
            let date = day + 1;
            return format!("{month} {date}");
        }
        day -= length;
    }
    String::new()
}

fn time_label_of(bars_back: usize, minutes: usize) -> String {
    let bars_per_day = SESSION_MINUTES.div_ceil(minutes);
    let days_back = bars_back / bars_per_day;
    let bar = bars_per_day - 1 - bars_back % bars_per_day;
    let at = SESSION_START + bar * minutes;
    let hours = at / 60;
    let rest = at % 60;
    let date = date_label_of(calendar_days_of(days_back));
    format!("{date}, {hours:02}:{rest:02}")
}

pub fn candles_of(listing: &Listing, interval: Interval, count: usize) -> Vec<Candle> {
    let salt = interval.salt();
    let mut noise = Noise::new(listing.seed * 7 + salt);
    let swing = interval.swing();
    let mut close = listing.price;
    let mut candles = Vec::with_capacity(count);
    for bars_back in 0..count {
        let pull = noise.swing() * 0.85 + 0.06;
        let open = close / (1.0 + pull * swing);
        let top = open.max(close);
        let bottom = open.min(close);
        let high = top * (1.0 + noise.share() * swing * 0.5);
        let low = bottom * (1.0 - noise.share() * swing * 0.5);
        let bustle = 0.45 + noise.share() * 0.7 + pull.abs() * 0.5;
        candles.push(Candle {
            label: interval.label(bars_back),
            open,
            high,
            low,
            close,
            volume: (listing.volume * bustle).round(),
        });
        close = open * (1.0 + noise.swing() * swing * 0.12);
    }
    candles.reverse();
    candles
}

pub fn with_last_price(candles: &[Candle], price: f64) -> Vec<Candle> {
    let mut next = candles.to_vec();
    let Some(last) = next.last_mut() else {
        return next;
    };
    last.close = price;
    last.high = last.high.max(price);
    last.low = last.low.min(price);
    next
}

pub fn day_values_of(listing: &Listing, count: usize) -> Vec<f64> {
    let mut noise = Noise::new(listing.seed * 13);
    let last_index = count.saturating_sub(1).max(1) as f64;
    let mut drift = 0.0;
    let mut values = Vec::with_capacity(count);
    for index in 0..count {
        let progress = index as f64 / last_index;
        let base = listing.previous + (listing.price - listing.previous) * progress;
        let slack = (progress * (1.0 - progress)).sqrt();
        drift = drift * 0.8 + noise.swing() * 0.01;
        values.push(base * (1.0 + drift * slack));
    }
    values
}

pub fn cents_of(price: f64) -> f64 {
    (price * 100.0).round() / 100.0
}

pub fn ticked_price_of(price: f64, swing: f64) -> f64 {
    let moved = price * (1.0 + swing * 0.0016);
    cents_of(moved)
}

#[derive(Clone, Debug, PartialEq)]
pub struct Book {
    pub bids: Vec<BookLevel>,
    pub asks: Vec<BookLevel>,
}

pub fn book_of(middle: f64, seed: u32, depth: usize) -> Book {
    let mut noise = Noise::new(seed);
    let step = 0.02;
    let mut bids = Vec::with_capacity(depth);
    let mut asks = Vec::with_capacity(depth);
    for place in 0..depth {
        let distance = step * (place as f64 + 0.5);
        let growth = 1.0 + place as f64 * 0.12;
        let bid_size = (120.0 + noise.share() * 900.0) * growth;
        let ask_size = (120.0 + noise.share() * 900.0) * growth;
        bids.push(BookLevel {
            price: cents_of(middle - distance - 0.005),
            size: bid_size.round(),
        });
        asks.push(BookLevel {
            price: cents_of(middle + distance + 0.005),
            size: ask_size.round(),
        });
    }
    Book { bids, asks }
}
