#![allow(dead_code, reason = "each screen uses only some of the parts")]

use ndekoui_gpui::number_format::{
    Currency, NumberFormat, NumberFormatOptions, NumberLocale, NumberStyle, SignDisplay,
};
use ndekoui_gpui::prelude::*;

#[derive(Debug, PartialEq, Clone)]
pub struct Network {
    pub id: &'static str,
    pub name: &'static str,
    pub prefix: &'static str,
    pub native: &'static str,
    pub fee_usd: f64,
    pub minutes: u32,
}

#[derive(Debug, PartialEq, Clone)]
pub struct Token {
    pub symbol: &'static str,
    pub name: &'static str,
    pub network: &'static str,
    pub price: f64,
    pub balance: f64,
    pub change: f64,
}

pub static NETWORKS: [Network; 4] = [
    Network {
        id: "tarnway",
        name: "Tarnway",
        prefix: "trn1",
        native: "TRN",
        fee_usd: 1.24,
        minutes: 2,
    },
    Network {
        id: "veldra",
        name: "Veldra",
        prefix: "vld1",
        native: "VELD",
        fee_usd: 0.18,
        minutes: 1,
    },
    Network {
        id: "quorin",
        name: "Quorin",
        prefix: "qrn1",
        native: "QORI",
        fee_usd: 0.03,
        minutes: 1,
    },
    Network {
        id: "lumeth",
        name: "Lumeth",
        prefix: "lmh1",
        native: "LMTH",
        fee_usd: 0.09,
        minutes: 4,
    },
];

pub static TOKENS: [Token; 8] = [
    Token {
        symbol: "TRN",
        name: "Tarn",
        network: "tarnway",
        price: 48.2,
        balance: 32.5,
        change: 2.14,
    },
    Token {
        symbol: "OXD",
        name: "Oxide dollar",
        network: "tarnway",
        price: 1.0,
        balance: 840.0,
        change: 0.0,
    },
    Token {
        symbol: "VELD",
        name: "Veld",
        network: "veldra",
        price: 3.15,
        balance: 210.0,
        change: -1.32,
    },
    Token {
        symbol: "FRNL",
        name: "Fernleaf",
        network: "veldra",
        price: 12.8,
        balance: 18.25,
        change: 0.87,
    },
    Token {
        symbol: "QORI",
        name: "Quori",
        network: "quorin",
        price: 0.42,
        balance: 390.0,
        change: -3.05,
    },
    Token {
        symbol: "LMTH",
        name: "Lumeth",
        network: "lumeth",
        price: 7.6,
        balance: 11.4,
        change: 1.02,
    },
    Token {
        symbol: "PEBL",
        name: "Pebble",
        network: "quorin",
        price: 0.0061,
        balance: 420.0,
        change: 0.4,
    },
    Token {
        symbol: "MOSA",
        name: "Mossa",
        network: "lumeth",
        price: 0.09,
        balance: 6.0,
        change: -0.2,
    },
];

pub const WALLET_NAME: &str = "Alder wallet";

pub const WALLET_ADDRESS: &str = "trn18mse5fps6527gwhk48kfvppmwbmgzbfuqmjusj";

pub const ADDRESS_LENGTH: usize = 42;

pub const MONEY: NumberFormatOptions = NumberFormatOptions {
    style: NumberStyle::Currency(Currency::Usd),
    ..NumberFormatOptions::new()
};

const PERCENT: NumberFormatOptions = NumberFormatOptions {
    minimum_fraction_digits: Some(2),
    maximum_fraction_digits: Some(2),
    sign_display: SignDisplay::ExceptZero,
    ..NumberFormatOptions::new()
};

pub fn network_of(id: &str) -> &'static Network {
    let network = NETWORKS.iter().find(|network| network.id == id);
    network.unwrap_or(&NETWORKS[0])
}

pub fn token_of(symbol: &str) -> &'static Token {
    let token = TOKENS.iter().find(|token| token.symbol == symbol);
    token.unwrap_or(&TOKENS[0])
}

pub fn value_of(token: &Token) -> f64 {
    token.balance * token.price
}

fn formatted(value: f64, options: &NumberFormatOptions) -> String {
    let format = NumberFormat::new(NumberLocale::EnUs, options);
    let Ok(format) = format else {
        return value.to_string();
    };
    format.format(value)
}

pub fn usd_of(value: f64) -> String {
    let is_dust = value > 0.0 && value < 0.01;
    if is_dust {
        return "Under $0.01".to_string();
    }
    formatted(value, &MONEY)
}

fn digits_of(value: f64) -> u8 {
    let size = value.abs();
    if size >= 1000.0 {
        return 2;
    }
    if size >= 1.0 {
        return 4;
    }
    6
}

pub fn amount_of(value: f64) -> String {
    let options = NumberFormatOptions {
        maximum_fraction_digits: Some(digits_of(value)),
        ..NumberFormatOptions::new()
    };
    formatted(value, &options)
}

pub fn token_amount_of(value: f64, symbol: &str) -> String {
    let amount = amount_of(value);
    format!("{amount} {symbol}")
}

pub fn percent_of(value: f64) -> String {
    let text = formatted(value, &PERCENT);
    format!("{text}%")
}

pub fn change_ink_of(change: f64) -> Look {
    if change > 0.0 {
        return Look::new().text_color(theme().success_foreground);
    }
    if change < 0.0 {
        return Look::new().text_color(theme().destructive_ink);
    }
    Look::new().text_color(theme().muted_foreground)
}

pub fn minutes_of(minutes: u32) -> String {
    if minutes == 1 {
        return "About 1 minute".to_string();
    }
    format!("About {minutes} minutes")
}
