use dioxus::prelude::*;

use self::parts::run_pulse::{PulseAgent, PulseLead, PulseTool, RunPulse};
use crate::components::agent_run::SeriesSlot;
use crate::components::brand_logos::BrandSlug;

const LEAD: PulseLead = PulseLead {
    name: "Planner",
    series: SeriesSlot::One,
};

const TOOLS: [PulseTool; 5] = [
    PulseTool {
        id: "notion",
        name: "Notion",
        brand: BrandSlug::Notion,
    },
    PulseTool {
        id: "drive",
        name: "Google Drive",
        brand: BrandSlug::GoogleDrive,
    },
    PulseTool {
        id: "github",
        name: "GitHub",
        brand: BrandSlug::GitHub,
    },
    PulseTool {
        id: "sentry",
        name: "Sentry",
        brand: BrandSlug::Sentry,
    },
    PulseTool {
        id: "linear",
        name: "Linear",
        brand: BrandSlug::Linear,
    },
];

const AGENTS: [PulseAgent; 3] = [
    PulseAgent {
        id: "researcher",
        name: "Researcher",
        series: SeriesSlot::Two,
        tool_ids: &["notion", "drive"],
    },
    PulseAgent {
        id: "coder",
        name: "Coder",
        series: SeriesSlot::Five,
        tool_ids: &["github", "sentry"],
    },
    PulseAgent {
        id: "reviewer",
        name: "Reviewer",
        series: SeriesSlot::Four,
        tool_ids: &["sentry", "linear"],
    },
];

/// A planner handing work to three agents, who call five tools.
#[component]
pub fn Illustration03() -> Element {
    rsx! {
        RunPulse { lead: LEAD, agents: &AGENTS, tools: &TOOLS }
    }
}

/// The parts this component shares with others of its category.
pub mod parts;
