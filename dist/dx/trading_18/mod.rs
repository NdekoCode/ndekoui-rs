use dioxus::prelude::*;
use ndekoui_dioxus::cn;

use self::parts::market::{Listing, cents_of, listing_of};
use self::parts::panel::{FigureRow, Panel, SIMULATED};
use crate::components::segments::{Segment, Segments};
use crate::components::sparkline::{figure_of, money_of, percent_change_of, signed_percent_of};

const SYMBOL: &str = "KAIO";

const SHARES_PER_CONTRACT: f64 = 100.0;

const STRIKE_STEP: f64 = 2.5;

const STRIKES: usize = 9;

const CHAIN_GRID: &str =
    "grid grid-cols-[minmax(0,1fr)_4.5rem_minmax(0,1fr)] items-stretch text-[13px] tabular-nums";

const PRICE_CELL: &str = "focus-visible:ring-ring/25 hover:bg-foreground/[0.05] aria-pressed:bg-primary/10 aria-pressed:text-foreground flex h-9 min-w-0 cursor-pointer items-center justify-between gap-2 px-4 outline-none transition-colors duration-150 focus-visible:ring-[3px] focus-visible:ring-inset";

const IN_THE_MONEY: &str = "bg-foreground/[0.035]";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Right {
    Call,
    Put,
}

fn right_word_of(right: Right) -> &'static str {
    match right {
        Right::Call => "call",
        Right::Put => "put",
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
struct Expiry {
    id: &'static str,
    label: &'static str,
    days: f64,
}

const EXPIRIES: [Expiry; 3] = [
    Expiry {
        id: "week",
        label: "Jan 2",
        days: 15.0,
    },
    Expiry {
        id: "month",
        label: "Jan 16",
        days: 29.0,
    },
    Expiry {
        id: "quarter",
        label: "Mar 20",
        days: 92.0,
    },
];

fn expiry_from(id: &str) -> Expiry {
    let found = EXPIRIES.into_iter().find(|expiry| expiry.id == id);
    found.unwrap_or(EXPIRIES[1])
}

fn expiry_segments() -> Vec<Segment> {
    EXPIRIES
        .iter()
        .map(|expiry| Segment::new(expiry.id, expiry.label))
        .collect()
}

fn strikes_of(listing: &Listing) -> Vec<f64> {
    let nearest = (listing.price / STRIKE_STEP).round() * STRIKE_STEP;
    let half = (STRIKES / 2) as f64;
    let lowest = nearest - half * STRIKE_STEP;
    (0..STRIKES)
        .map(|place| lowest + place as f64 * STRIKE_STEP)
        .collect()
}

fn inner_value_of(right: Right, strike: f64, last: f64) -> f64 {
    let gap = match right {
        Right::Call => last - strike,
        Right::Put => strike - last,
    };
    gap.max(0.0)
}

fn premium_of(right: Right, strike: f64, last: f64, days: f64) -> f64 {
    let spread = last * 0.42 * (days / 365.0).sqrt();
    let distance = (strike - last) / spread;
    let time_value = spread * 0.4 * (-0.5 * distance * distance).exp();
    cents_of(inner_value_of(right, strike, last) + time_value).max(0.01)
}

#[derive(Clone, Copy, Debug, PartialEq)]
struct Contract {
    right: Right,
    strike: f64,
}

fn break_even_of(contract: &Contract, premium: f64) -> f64 {
    match contract.right {
        Right::Call => contract.strike + premium,
        Right::Put => contract.strike - premium,
    }
}

fn contract_words_of(contract: &Contract, expiry: &Expiry) -> String {
    let strike = figure_of(contract.strike, 2);
    let right = right_word_of(contract.right);
    let label = expiry.label;
    format!("{SYMBOL} {strike} {right}, {label}")
}

fn need_words_of(contract: &Contract, premium: f64, last: f64) -> String {
    let break_even = break_even_of(contract, premium);
    let move_needed = signed_percent_of(percent_change_of(last, break_even));
    let price = figure_of(break_even, 2);
    let side = match contract.right {
        Right::Call => "above",
        Right::Put => "below",
    };
    format!("Pays off {side} {price} at expiry, a move of {move_needed} from here.")
}

fn cell_class_of(contract: &Contract, last: f64) -> String {
    let is_inside = inner_value_of(contract.right, contract.strike, last) > 0.0;
    if is_inside {
        return cn(&[PRICE_CELL, IN_THE_MONEY]);
    }
    PRICE_CELL.to_string()
}

fn cell_label_of(contract: &Contract, premium: f64) -> String {
    let strike = figure_of(contract.strike, 2);
    let right = right_word_of(contract.right);
    let price = figure_of(premium, 2);
    format!("{strike} {right} at {price}")
}

fn time_value_text_of(contract: &Contract, premium: f64, last: f64) -> String {
    let inner = inner_value_of(contract.right, contract.strike, last);
    figure_of(premium - inner, 2)
}

fn is_line_before(strikes: &[f64], index: usize, last: f64) -> bool {
    let Some(strike) = strikes.get(index) else {
        return false;
    };
    let previous = index.checked_sub(1).and_then(|place| strikes.get(place));
    let was_below = previous.is_some_and(|previous| *previous < last);
    was_below && *strike >= last
}

#[component]
fn ContractCell(
    contract: Contract,
    last: f64,
    days: f64,
    is_picked: bool,
    on_pick: EventHandler<Contract>,
) -> Element {
    let premium = premium_of(contract.right, contract.strike, last, days);
    rsx! {
        button {
            r#type: "button",
            "aria-pressed": "{is_picked}",
            "aria-label": cell_label_of(&contract, premium),
            class: cell_class_of(&contract, last),
            onclick: move |_| on_pick.call(contract),
            span { class: "font-medium", {figure_of(premium, 2)} }
            span { class: "text-muted-foreground text-xs", {time_value_text_of(&contract, premium, last)} }
        }
    }
}

#[component]
pub fn Trading18() -> Element {
    let listing = listing_of(SYMBOL);
    let last = listing.price;
    let strikes = strikes_of(listing);
    let mut expiry_id = use_signal(|| "month".to_string());
    let mut picked = use_signal(|| Contract {
        right: Right::Call,
        strike: 95.0,
    });
    let expiry = expiry_from(&expiry_id.read());
    let contract = picked();
    let premium = premium_of(contract.right, contract.strike, last, expiry.days);
    let pick = move |contract: Contract| picked.set(contract);
    rsx! {
        Panel {
            title: "{SYMBOL} options",
            note: SIMULATED,
            class: "max-w-lg",
            actions: rsx! {
                Segments {
                    value: expiry_id(),
                    segments: expiry_segments(),
                    label: "Expiry",
                    on_value_change: move |id: String| expiry_id.set(id),
                }
            },
            div { class: cn(&[CHAIN_GRID, "text-muted-foreground pb-1 text-xs"]),
                span { class: "flex justify-between px-4", span { "Call" } span { "Time value" } }
                span { class: "text-center", "Strike" }
                span { class: "flex justify-between px-4", span { "Put" } span { "Time value" } }
            }
            div { role: "group", "aria-label": "Contracts by strike",
                for (index , strike) in strikes.iter().copied().enumerate() {
                    div { key: "{index}",
                        if is_line_before(&strikes, index, last) {
                            p { class: "text-primary-ink flex h-6 items-center gap-2 px-4 text-xs font-medium tabular-nums",
                                span { "aria-hidden": "true", class: "bg-primary/30 h-px flex-1" }
                                "{SYMBOL} at {figure_of(last, 2)}"
                                span { "aria-hidden": "true", class: "bg-primary/30 h-px flex-1" }
                            }
                        }
                        div { class: CHAIN_GRID,
                            ContractCell {
                                contract: Contract { right: Right::Call, strike },
                                last,
                                days: expiry.days,
                                is_picked: contract == Contract { right: Right::Call, strike },
                                on_pick: pick,
                            }
                            span { class: "flex items-center justify-center font-medium", {figure_of(strike, 2)} }
                            ContractCell {
                                contract: Contract { right: Right::Put, strike },
                                last,
                                days: expiry.days,
                                is_picked: contract == Contract { right: Right::Put, strike },
                                on_pick: pick,
                            }
                        }
                    }
                }
            }
            div { "aria-live": "polite", class: "bg-foreground/[0.03] m-3 rounded-lg p-3",
                p { class: "text-[13px] font-medium tabular-nums", {contract_words_of(&contract, &expiry)} }
                dl { class: "mt-1 flex flex-col",
                    FigureRow { label: "One contract, 100 shares", {money_of(premium * SHARES_PER_CONTRACT)} }
                    FigureRow { label: "Most a buyer can lose", {money_of(premium * SHARES_PER_CONTRACT)} }
                }
                p { class: "text-muted-foreground mt-1 text-xs text-pretty tabular-nums",
                    {need_words_of(&contract, premium, last)}
                }
            }
        }
    }
}

/// The parts this component shares with others of its category.
pub mod parts;
