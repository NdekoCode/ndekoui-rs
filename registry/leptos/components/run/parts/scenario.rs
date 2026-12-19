#![allow(dead_code, reason = "each item uses only some of the scenario")]

use ndekoui_leptos::json::{JsonObject, JsonValue};

use crate::components::lib::agent_run::{RunAgent, SeriesSlot};

pub const RUN_TITLE: &str = "Quarterly vendor review for Brightmoor Supply";

pub const PRICING_URL: &str = "https://brightmoor-supply.example/pricing";

pub const PAGE_ERROR: &str = "403 Forbidden: the site refused the reader";

/// An idle agent that works under the planner.
fn helper_of(id: &str, name: &str, series: SeriesSlot, model: &str) -> RunAgent {
    RunAgent {
        id: id.to_string(),
        name: name.to_string(),
        series,
        model: Some(model.to_string()),
        parent_id: Some("planner".to_string()),
        ..RunAgent::default()
    }
}

/// The lead: it splits the work and hands it out.
pub fn planner() -> RunAgent {
    RunAgent {
        id: "planner".to_string(),
        name: "Planner".to_string(),
        series: SeriesSlot::One,
        model: Some("Claude Opus".to_string()),
        role: Some("Lead".to_string()),
        ..RunAgent::default()
    }
}

pub fn researcher() -> RunAgent {
    helper_of("researcher", "Researcher", SeriesSlot::Two, "Claude Sonnet")
}

pub fn writer() -> RunAgent {
    helper_of("writer", "Writer", SeriesSlot::Three, "Claude Haiku")
}

/// The members of an object, in the order they are written.
pub fn members_of<const N: usize>(members: [(&str, JsonValue); N]) -> JsonObject {
    let pairs = members
        .into_iter()
        .map(|(key, value)| (key.to_string(), value));
    pairs.collect()
}

pub fn search_input() -> JsonObject {
    members_of([
        ("query", "Brightmoor Supply wholesale price list".into()),
        ("limit", 5.into()),
    ])
}

pub fn search_output() -> JsonValue {
    JsonValue::object([("results", 5.into()), ("top", PRICING_URL.into())])
}

pub fn page_input() -> JsonObject {
    members_of([("url", PRICING_URL.into()), ("timeoutMs", 8000.into())])
}

pub fn page_output() -> JsonValue {
    JsonValue::object([
        ("title", "Wholesale pricing".into()),
        ("tables", 3.into()),
        ("updated", "2026-10-02".into()),
    ])
}

pub fn sheet_input() -> JsonObject {
    members_of([
        ("file", "q3-invoices.xlsx".into()),
        ("sheet", "Brightmoor".into()),
        ("range", "A1:F118".into()),
    ])
}

pub fn sheet_output() -> JsonValue {
    JsonValue::object([
        ("rows", 117.into()),
        ("total", 48210.5.into()),
        ("currency", "USD".into()),
        ("flagged", false.into()),
    ])
}

pub fn script_input() -> JsonObject {
    let args = vec!["--quarter".into(), "Q3".into()];
    members_of([
        ("script", "compare_prices.py".into()),
        ("args", args.into()),
    ])
}

pub fn script_output() -> JsonValue {
    JsonValue::object([
        ("items", 42.into()),
        ("aboveList", 6.into()),
        ("overpaid", 1840.2.into()),
    ])
}

pub fn email_input() -> JsonObject {
    members_of([
        ("to", "accounts@brightmoor-supply.example".into()),
        ("subject", "Q3 pricing review".into()),
    ])
}

pub fn email_output() -> JsonValue {
    JsonValue::object([("words", 186.into()), ("attachments", 1.into())])
}
