use super::activity::{ACTIVITY, Day, days_of};
use super::wallet::{TOKENS, Token, percent_of, usd_of, value_of};

const HISTORY: [f64; 14] = [
    3197.0, 3252.0, 3183.0, 3310.0, 3361.0, 3295.0, 3382.0, 3344.0, 3418.0, 3457.0, 3431.0, 3521.0,
    3505.0, 0.0,
];

const RECENT: usize = 5;

pub fn total_value() -> f64 {
    TOKENS.iter().map(value_of).sum()
}

pub fn history() -> Vec<f64> {
    let mut history = HISTORY.to_vec();
    if let Some(last) = history.last_mut() {
        *last = total_value();
    }
    history
}

pub fn change_words() -> String {
    let first = HISTORY[0];
    let amount = total_value() - first;
    let percent = percent_of(amount / first * 100.0);
    let amount = usd_of(amount);
    format!("{percent} ({amount}) in two weeks")
}

pub fn found_tokens(search: &str) -> Vec<&'static Token> {
    let wanted = search.trim().to_lowercase();
    let mut found: Vec<&'static Token> = TOKENS
        .iter()
        .filter(|token| {
            let name = token.name.to_lowercase();
            let symbol = token.symbol.to_lowercase();
            name.contains(&wanted) || symbol.contains(&wanted)
        })
        .collect();
    found.sort_by(|first, second| value_of(second).total_cmp(&value_of(first)));
    found
}

pub fn recent_days() -> Vec<Day> {
    let recent = ACTIVITY.iter().take(RECENT).collect();
    days_of(recent)
}
