#![allow(dead_code, reason = "each screen uses only some of the parts")]

use ndekoui_gpui::prelude::*;

use crate::components::ui::segments::Segment;

use super::wallet::{Token, token_amount_of};

const DEEP_POOL_USD: f64 = 250_000.0;

const SHALLOW_POOL_USD: f64 = 9_000.0;

const DEEP_TOKENS: [&str; 3] = ["TRN", "OXD", "VELD"];

const FEE_SHARE: f64 = 0.003;

const NOTABLE_IMPACT: f64 = 1.0;

const SEVERE_IMPACT: f64 = 5.0;

const HUB: &str = "OXD";

pub const SLIPPAGES: [&str; 3] = ["0.1", "0.5", "1"];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ImpactLevel {
    Low,
    Notable,
    Severe,
}

impl ImpactLevel {
    pub fn ink(self) -> Look {
        match self {
            Self::Low => Look::new().text_color(theme().foreground),
            Self::Notable => Look::new().text_color(theme().warning_foreground),
            Self::Severe => Look::new().text_color(theme().destructive_ink),
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct Quote {
    pub received: f64,
    pub least: f64,
    pub rate: f64,
    pub impact: f64,
    pub fee_usd: f64,
    pub route: Vec<&'static str>,
}

fn pool_of(token: &Token) -> f64 {
    let is_deep = DEEP_TOKENS.contains(&token.symbol);
    if is_deep {
        return DEEP_POOL_USD;
    }
    SHALLOW_POOL_USD
}

fn route_of(from: &'static Token, to: &'static Token) -> Vec<&'static str> {
    let is_direct = from.symbol == HUB || to.symbol == HUB;
    if is_direct {
        return vec![from.symbol, to.symbol];
    }
    vec![from.symbol, HUB, to.symbol]
}

pub fn quote_of(from: &'static Token, to: &'static Token, amount: f64, slippage: f64) -> Quote {
    let worth = amount * from.price;
    let pool = pool_of(from).min(pool_of(to));
    let impact_share = worth / (pool + worth);
    let fee_usd = worth * FEE_SHARE;
    let left = (worth - fee_usd) * (1.0 - impact_share);
    let received = left / to.price;
    let least = received * (1.0 - slippage / 100.0);
    Quote {
        received,
        least,
        rate: from.price / to.price,
        impact: impact_share * 100.0,
        fee_usd,
        route: route_of(from, to),
    }
}

pub fn impact_level_of(impact: f64) -> ImpactLevel {
    if impact >= SEVERE_IMPACT {
        return ImpactLevel::Severe;
    }
    if impact >= NOTABLE_IMPACT {
        return ImpactLevel::Notable;
    }
    ImpactLevel::Low
}

pub fn rate_words_of(from: &Token, to: &Token, rate: f64) -> String {
    let amount = token_amount_of(rate, to.symbol);
    format!("1 {} = {amount}", from.symbol)
}

pub fn swap_problem_of(from: &Token, to: &Token, amount: f64) -> Option<String> {
    if from.symbol == to.symbol {
        return Some("Choose two different tokens".to_string());
    }
    if amount <= 0.0 {
        return Some("Enter an amount".to_string());
    }
    if amount > from.balance {
        return Some(format!("Not enough {}", from.symbol));
    }
    None
}

pub fn slippage_segments() -> Vec<Segment> {
    SLIPPAGES
        .iter()
        .map(|slippage| Segment::new(*slippage, format!("{slippage}%")))
        .collect()
}
