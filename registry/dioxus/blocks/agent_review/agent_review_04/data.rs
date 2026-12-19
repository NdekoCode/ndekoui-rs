use ndekoui_dioxus::number_format::{
    Currency, NumberFormat, NumberFormatOptions, NumberLocale, NumberStyle,
};

use crate::components::lib::agent_run::SeriesSlot;

pub const TASK: &str = "Renew tallis.example for one year";

/// The agent that drives the browser.
pub struct Operator {
    pub name: &'static str,
    pub series: SeriesSlot,
}

pub const OPERATOR: Operator = Operator {
    name: "Operator",
    series: SeriesSlot::Two,
};

pub const PERSON_NAME: &str = "Lena Brandt";

/// An invented registrar: it has no mark, so it wears a drawn initial.
pub const SITE_NAME: &str = "Northgate Domains";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PageId {
    Blank,
    List,
    Domain,
    Renew,
    Done,
}

impl PageId {
    pub fn url(self) -> &'static str {
        match self {
            Self::Blank => "about:blank",
            Self::List => "northgate.example/domains",
            Self::Domain => "northgate.example/domains/tallis.example",
            Self::Renew => "northgate.example/domains/tallis.example/renew",
            Self::Done => "northgate.example/orders/confirmed",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PointerTarget {
    Row,
    Renew,
    Period,
    Pay,
}

impl PointerTarget {
    /// The `data-target` the pointer looks for.
    pub fn key(self) -> &'static str {
        match self {
            Self::Row => "row",
            Self::Renew => "renew",
            Self::Period => "period",
            Self::Pay => "pay",
        }
    }
}

pub struct Domain {
    pub name: &'static str,
    pub note: &'static str,
    pub is_due: bool,
}

pub static DOMAINS: [Domain; 3] = [
    Domain {
        name: "tallis.example",
        note: "Expires in 12 days",
        is_due: true,
    },
    Domain {
        name: "okapi.example",
        note: "Renews by itself",
        is_due: false,
    },
    Domain {
        name: "harbourline.example",
        note: "Renews by itself",
        is_due: false,
    },
];

pub const YEAR_PRICE: f64 = 14.0;

pub const ADDON_PRICE: f64 = 9.0;

fn addon_of(has_addon: bool) -> f64 {
    if has_addon {
        return ADDON_PRICE;
    }
    0.0
}

/// The total for `period` years, 1 or 2.
pub fn total_of(period: u8, has_addon: bool) -> f64 {
    let addon = addon_of(has_addon);
    let per_year = YEAR_PRICE + addon;
    per_year * f64::from(period)
}

pub const PRICE_FORMAT: NumberFormatOptions = NumberFormatOptions {
    style: NumberStyle::Currency(Currency::Eur),
    minimum_fraction_digits: Some(2),
    ..NumberFormatOptions::new()
};

pub fn format_price(amount: f64) -> String {
    let format = NumberFormat::new(NumberLocale::EnIe, &PRICE_FORMAT);
    let Ok(format) = format else {
        return amount.to_string();
    };
    format.format(amount)
}

/// A move of the agent's, which becomes a frame the scrubber can go back to.
pub struct AgentMove {
    pub text: &'static str,
    pub page: PageId,
    pub pointer: Option<PointerTarget>,
}

/// What the agent does, in order.
pub static AGENT_MOVES: [AgentMove; 5] = [
    AgentMove {
        text: "Found tallis.example in the list",
        page: PageId::List,
        pointer: Some(PointerTarget::Row),
    },
    AgentMove {
        text: "Opened the domain",
        page: PageId::Domain,
        pointer: Some(PointerTarget::Renew),
    },
    AgentMove {
        text: "Opened the renewal form and kept 1 year",
        page: PageId::Renew,
        pointer: Some(PointerTarget::Period),
    },
    AgentMove {
        text: "Moved to Pay and asked you first",
        page: PageId::Renew,
        pointer: Some(PointerTarget::Pay),
    },
    AgentMove {
        text: "Paid. Renewed until 12 November 2027",
        page: PageId::Done,
        pointer: None,
    },
];

/// The move that spends money: it waits for a person before the next one
/// runs.
pub const PAY_MOVE: usize = 3;
