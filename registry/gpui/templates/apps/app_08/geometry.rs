use ndekoui_gpui::prelude::*;

use super::format::{clock_of, price_of};
use super::market::Candle;

const MARK_COUNT: i64 = 5;

#[derive(Clone)]
pub struct Cell {
    pub index: usize,
    pub wick: Look,
    pub body: Look,
    pub volume: Look,
    pub is_up: bool,
}

#[derive(Clone)]
pub struct Mark {
    pub label: String,
    pub style: Look,
}

#[derive(Clone)]
pub struct Frame {
    pub cells: Vec<Cell>,
    pub marks: Vec<Mark>,
    pub times: Vec<String>,
    pub last: Mark,
    pub entry: Option<Mark>,
}

#[derive(Clone, Copy, Debug, PartialEq)]
struct Scale {
    low: f64,
    high: f64,
}

impl Scale {
    fn of(candles: &[Candle]) -> Self {
        let lows = candles.iter().map(|candle| candle.low);
        let highs = candles.iter().map(|candle| candle.high);
        let low = lows.min().unwrap_or(0) as f64;
        let high = highs.max().unwrap_or(1) as f64;
        let room = ((high - low) * 0.06).max(1.0);
        Self {
            low: low - room,
            high: high + room,
        }
    }

    fn top_of(&self, price: f64) -> f64 {
        (self.high - price) / (self.high - self.low) * 100.0
    }

    fn holds(&self, price: f64) -> bool {
        price > self.low && price < self.high
    }
}

fn span_style_of(scale: &Scale, upper: i64, lower: i64) -> Look {
    let top = scale.top_of(upper as f64);
    let bottom = scale.top_of(lower as f64);
    let height = (bottom - top).max(0.4);
    Look::new()
        .top(relative(top as f32 / 100.0))
        .h(relative(height as f32 / 100.0))
}

fn mark_of(scale: &Scale, price: i64) -> Mark {
    let top = scale.top_of(price as f64);
    Mark {
        label: price_of(price),
        style: Look::new().top(relative(top as f32 / 100.0)),
    }
}

pub fn frame_of(candles: &[Candle], entry: Option<i64>) -> Frame {
    let scale = Scale::of(candles);
    let volumes = candles.iter().map(|candle| candle.volume);
    let most = volumes.max().unwrap_or(1).max(1);
    let mut cells = Vec::new();
    for (index, candle) in candles.iter().enumerate() {
        let upper = candle.open.max(candle.close);
        let lower = candle.open.min(candle.close);
        let volume = f64::from(candle.volume) / f64::from(most) * 100.0;
        cells.push(Cell {
            index,
            wick: span_style_of(&scale, candle.high, candle.low),
            body: span_style_of(&scale, upper, lower),
            volume: Look::new().h(relative(volume as f32 / 100.0)),
            is_up: candle.is_up(),
        });
    }
    let step = (scale.high - scale.low) / (MARK_COUNT as f64 + 1.0);
    let marks = (1..=MARK_COUNT).map(|place| {
        let price = scale.high - step * place as f64;
        mark_of(&scale, price.round() as i64)
    });
    let last_price = candles.last().map_or(0, |candle| candle.close);
    let shown_entry = entry.filter(|price| scale.holds(*price as f64));
    Frame {
        cells,
        marks: marks.collect(),
        times: times_of(candles),
        last: mark_of(&scale, last_price),
        entry: shown_entry.map(|price| mark_of(&scale, price)),
    }
}

fn times_of(candles: &[Candle]) -> Vec<String> {
    let last = candles.len().saturating_sub(1);
    let places = [0, last / 3, last * 2 / 3, last];
    let shown = places.into_iter().filter_map(|place| candles.get(place));
    shown.map(|candle| clock_of(candle.minute)).collect()
}
