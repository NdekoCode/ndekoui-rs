use crate::components::lib::agent_run::SeriesSlot;

pub const RUN_TITLE: &str = "Autumn catalogue launch";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AgentId {
    Planner,
    Researcher,
    Writer,
    Reviewer,
    Coder,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Agent {
    pub name: &'static str,
    pub series: SeriesSlot,
}

pub const fn agent_of(id: AgentId) -> Agent {
    match id {
        AgentId::Planner => Agent {
            name: "Planner",
            series: SeriesSlot::One,
        },
        AgentId::Researcher => Agent {
            name: "Researcher",
            series: SeriesSlot::Two,
        },
        AgentId::Writer => Agent {
            name: "Writer",
            series: SeriesSlot::Three,
        },
        AgentId::Reviewer => Agent {
            name: "Reviewer",
            series: SeriesSlot::Four,
        },
        AgentId::Coder => Agent {
            name: "Coder",
            series: SeriesSlot::Five,
        },
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LaneId {
    Running,
    Review,
    Done,
}

impl LaneId {
    /// The id the drag and drop knows the lane by.
    pub const fn value(self) -> &'static str {
        match self {
            Self::Running => "running",
            Self::Review => "review",
            Self::Done => "done",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Lane {
    pub id: LaneId,
    pub label: &'static str,
    /// Said in an empty lane, which still takes a drop.
    pub empty_line: &'static str,
}

pub static LANES: [Lane; 3] = [
    Lane {
        id: LaneId::Running,
        label: "Running",
        empty_line: "No agent is working. Drop a task here to send it back",
    },
    Lane {
        id: LaneId::Review,
        label: "Needs review",
        empty_line: "Nothing waits on you",
    },
    Lane {
        id: LaneId::Done,
        label: "Done",
        empty_line: "Approved tasks land here",
    },
];

pub fn lane_label_of(id: LaneId) -> &'static str {
    let mut lanes = LANES.iter();
    let lane = lanes.find(|candidate| candidate.id == id);
    let Some(lane) = lane else {
        return "";
    };
    lane.label
}

/// The lane a drop target's id names.
pub fn lane_id_of(value: &str) -> Option<LaneId> {
    let mut lanes = LANES.iter();
    let lane = lanes.find(|candidate| candidate.id.value() == value)?;
    Some(lane.id)
}

pub struct TaskSeed {
    pub id: &'static str,
    pub agent_id: AgentId,
    pub title: &'static str,
    pub lane: LaneId,
    pub cost_usd: f64,
    /// Minutes before the page loaded.
    pub started_ago: f64,
    pub ended_ago: Option<f64>,
    /// What the agent asks a person to approve once its work is ready.
    pub request: &'static str,
}

/// Invented tasks and costs. The figures are illustrative.
pub static TASKS: [TaskSeed; 5] = [
    TaskSeed {
        id: "couriers",
        agent_id: AgentId::Researcher,
        title: "Compare three couriers for parcels under 2 kg",
        lane: LaneId::Running,
        cost_usd: 0.412,
        started_ago: 12.0,
        ended_ago: None,
        request: "Share the comparison with the operations team",
    },
    TaskSeed {
        id: "returns-page",
        agent_id: AgentId::Writer,
        title: "Draft the returns page",
        lane: LaneId::Running,
        cost_usd: 0.188,
        started_ago: 4.0,
        ended_ago: None,
        request: "Publish the draft to the help center",
    },
    TaskSeed {
        id: "tax-rounding",
        agent_id: AgentId::Coder,
        title: "Fix the rounding in the tax step",
        lane: LaneId::Running,
        cost_usd: 1.204,
        started_ago: 21.0,
        ended_ago: None,
        request: "Merge the fix into main",
    },
    TaskSeed {
        id: "contract",
        agent_id: AgentId::Reviewer,
        title: "Summarise the supplier contract",
        lane: LaneId::Review,
        cost_usd: 0.356,
        started_ago: 9.0,
        ended_ago: Some(2.0),
        request: "Send the summary to legal@solwaybooks.example",
    },
    TaskSeed {
        id: "catalogue-plan",
        agent_id: AgentId::Planner,
        title: "Plan the catalogue in six steps",
        lane: LaneId::Done,
        cost_usd: 0.884,
        started_ago: 31.0,
        ended_ago: Some(14.0),
        request: "Share the plan with the team",
    },
];

/// The task a dragged card's id names.
pub fn task_id_of(value: &str) -> Option<&'static str> {
    let mut seeds = TASKS.iter();
    let seed = seeds.find(|candidate| candidate.id == value)?;
    Some(seed.id)
}
