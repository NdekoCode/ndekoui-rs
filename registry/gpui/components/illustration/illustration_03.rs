use ndekoui_gpui::prelude::*;

use crate::components::lib::agent_run::SeriesSlot;
use crate::components::lib::brand_logos::BrandSlug;

use super::parts::run_pulse::{PulseAgent, PulseLead, PulseTool, RunPulse};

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

pub struct Illustration03 {
    key: Key,
}

component!(Illustration03);
ndekoui_gpui::default_new!(Illustration03);

#[allow(dead_code)]
impl Illustration03 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Illustration03 {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        RunPulse::new(LEAD, &AGENTS, &TOOLS)
    }
}
