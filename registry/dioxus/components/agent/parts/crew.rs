#![allow(dead_code, reason = "each item uses only some of the crew")]

use crate::components::lib::agent_run::{RunAgent, SeriesSlot};

pub const RUN_TITLE: &str = "Q3 vendor review for Brightmoor Supply";

pub const PAGE_ERROR: &str = "The pricing page refused the reader (403)";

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
        role: Some("Lead".to_string()),
        model: Some("Claude Opus".to_string()),
        ..RunAgent::default()
    }
}

pub fn researcher() -> RunAgent {
    helper_of("researcher", "Researcher", SeriesSlot::Two, "Claude Sonnet")
}

pub fn writer() -> RunAgent {
    helper_of("writer", "Writer", SeriesSlot::Three, "Claude Haiku")
}

pub fn reviewer() -> RunAgent {
    helper_of("reviewer", "Reviewer", SeriesSlot::Four, "Claude Sonnet")
}

pub fn coder() -> RunAgent {
    helper_of("coder", "Coder", SeriesSlot::Five, "Claude Opus")
}

/// The whole crew, the planner first.
pub fn crew() -> Vec<RunAgent> {
    vec![planner(), researcher(), writer(), reviewer(), coder()]
}
