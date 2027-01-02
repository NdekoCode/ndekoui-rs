use crate::components::lib::agent_run::SeriesSlot;

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum AgentId {
    Planner,
    Researcher,
    Writer,
    Reviewer,
    Coder,
}

#[derive(Clone)]
pub struct Agent {
    pub id: AgentId,
    pub role: &'static str,
    pub series: SeriesSlot,
}

#[derive(Clone, Copy, PartialEq)]
pub struct Change {
    pub id: i32,
    pub from: AgentId,
    pub to: AgentId,
}

#[derive(Clone)]
pub struct Hero {
    pub title_start: &'static str,
    pub description: &'static str,
    pub primary_action: &'static str,
    pub secondary_action: &'static str,
    pub agents_label: &'static str,
}

pub const HERO: Hero = Hero {
    title_start: "Hand the next task to your",
    description: "Each agent owns one kind of work and shows its steps as it goes. You read what it made before anything leaves your workspace.",
    primary_action: "Meet the agents",
    secondary_action: "See a run step by step",
    agents_label: "Agents",
};

pub const AGENTS: &[Agent] = &[
    Agent {
        id: AgentId::Planner,
        role: "Planner",
        series: SeriesSlot::One,
    },
    Agent {
        id: AgentId::Researcher,
        role: "Researcher",
        series: SeriesSlot::Two,
    },
    Agent {
        id: AgentId::Writer,
        role: "Writer",
        series: SeriesSlot::Three,
    },
    Agent {
        id: AgentId::Reviewer,
        role: "Reviewer",
        series: SeriesSlot::Four,
    },
    Agent {
        id: AgentId::Coder,
        role: "Coder",
        series: SeriesSlot::Five,
    },
];

pub const FIRST_AGENT: AgentId = AgentId::Planner;

pub const INITIAL_CHANGE: Change = Change {
    id: 0,
    from: FIRST_AGENT,
    to: FIRST_AGENT,
};
