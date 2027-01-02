#![allow(dead_code, reason = "a screen uses only some of the live figures")]

use ndekoui_gpui::effect::{on_cleanup, start_interval, use_cleanup_effect};
use ndekoui_gpui::prelude::*;

use crate::components::ui::sparkline::Trend;

use super::market::{LISTINGS, Listing, Noise, ticked_price_of};

const TICK_MS: u64 = 1100;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Quote {
    pub listing: &'static Listing,
    pub price: f64,
}

impl Quote {
    pub fn change(&self) -> f64 {
        let previous = self.listing.previous;
        let moved = self.price - previous;
        moved / previous * 100.0
    }

    pub fn moved(&self) -> f64 {
        self.price - self.listing.previous
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct LastTick {
    pub symbol: &'static str,
    pub trend: Trend,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Board {
    pub quotes: Vec<Quote>,
    pub last_tick: Option<LastTick>,
    pub beat: u32,
    noise: Noise,
}

impl Board {
    pub fn new() -> Self {
        let quotes = LISTINGS
            .iter()
            .map(|listing| Quote {
                listing,
                price: listing.price,
            })
            .collect();
        Self {
            quotes,
            last_tick: None,
            beat: 0,
            noise: Noise::new(404),
        }
    }

    pub fn quote(&self, symbol: &str) -> Quote {
        let found = self
            .quotes
            .iter()
            .find(|quote| quote.listing.symbol == symbol);
        found.copied().unwrap_or(Quote {
            listing: &LISTINGS[0],
            price: LISTINGS[0].price,
        })
    }

    pub fn price(&self, symbol: &str) -> f64 {
        self.quote(symbol).price
    }

    pub fn fresh_trend(&self, symbol: &str) -> Option<Trend> {
        let last_tick = self.last_tick?;
        if last_tick.symbol == symbol {
            return Some(last_tick.trend);
        }
        None
    }

    fn tick(&mut self) {
        let count = self.quotes.len();
        let place = self.noise.share() * count as f64;
        let index = (place as usize).min(count.saturating_sub(1));
        let swing = self.noise.swing();
        self.beat = self.beat.wrapping_add(1);
        let Some(quote) = self.quotes.get_mut(index) else {
            return;
        };
        let next = ticked_price_of(quote.price, swing);
        let trend = tick_trend_of(quote.price, next);
        quote.price = next;
        self.last_tick = Some(LastTick {
            symbol: quote.listing.symbol,
            trend,
        });
    }
}

fn tick_trend_of(from: f64, to: f64) -> Trend {
    if to > from {
        return Trend::Up;
    }
    if to < from {
        return Trend::Down;
    }
    Trend::Flat
}

pub fn flash_look_of(trend: Option<Trend>) -> Look {
    match trend {
        Some(Trend::Up) => Look::new()
            .bg(theme().success.opacity(0.15))
            .rounded(theme().radius_sm)
            .transition(Moves::COLORS, 75, Curve::Default),
        Some(Trend::Down) => Look::new()
            .bg(theme().destructive.opacity(0.15))
            .rounded(theme().radius_sm)
            .transition(Moves::COLORS, 75, Curve::Default),
        Some(Trend::Flat) | None => Look::new()
            .bg(transparent_black())
            .rounded(theme().radius_sm)
            .transition(Moves::COLORS, 700, Curve::Out),
    }
}

#[track_caller]
pub fn use_live_board(
    window: &mut Window,
    cx: &mut App,
    is_running: Signal<bool>,
) -> Signal<Board> {
    let board = use_signal(window, cx, Board::new);
    use_cleanup_effect(window, cx, {
        let board = board.clone();
        move || {
            if !is_running() {
                return;
            }
            let tick = {
                let board = board.clone();
                move || board.write().tick()
            };
            let timer = start_interval(tick, TICK_MS);
            on_cleanup(move || timer.clear());
        }
    });
    board
}
