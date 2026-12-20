use crate::components::lib::agent_run::SeriesSlot;

use super::data::{MODELS, Model};
use super::model::{
    AgentSetup, AgentStep, ApprovalSetup, ApprovalStep, BranchOutput, BranchStep, Creativity,
    LoopRounds, LoopStep, ModelId, PersonId, Step, TimeoutHours, TimeoutRule, ToolId, ToolSetup,
    ToolStep, WaitDuration, WaitStep,
};
use super::tools::{TOOLS, Tool, tool_of, values_of};

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum PaletteGroup {
    Models,
    Logic,
    Tools,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum LogicKind {
    Branch,
    Approval,
    Wait,
    Loop,
}

#[derive(Clone, PartialEq, Debug)]
pub enum PaletteEntry {
    Models {
        id: String,
        label: String,
        model_id: ModelId,
    },
    Logic {
        id: String,
        label: String,
        hint: String,
        logic: LogicKind,
    },
    Tools {
        id: String,
        label: String,
        tool_id: ToolId,
    },
}

impl PaletteEntry {
    pub fn id(&self) -> &str {
        match self {
            Self::Models { id, .. } => id,
            Self::Logic { id, .. } => id,
            Self::Tools { id, .. } => id,
        }
    }

    pub fn label(&self) -> &str {
        match self {
            Self::Models { label, .. } => label,
            Self::Logic { label, .. } => label,
            Self::Tools { label, .. } => label,
        }
    }

    pub fn group(&self) -> PaletteGroup {
        match self {
            Self::Models { .. } => PaletteGroup::Models,
            Self::Logic { .. } => PaletteGroup::Logic,
            Self::Tools { .. } => PaletteGroup::Tools,
        }
    }
}

/// `GROUP_WORD[group]`.
pub fn group_word_of(group: PaletteGroup) -> &'static str {
    match group {
        PaletteGroup::Models => "Models",
        PaletteGroup::Logic => "Logic",
        PaletteGroup::Tools => "Tools",
    }
}

pub const GROUPS: [PaletteGroup; 3] = [
    PaletteGroup::Models,
    PaletteGroup::Logic,
    PaletteGroup::Tools,
];

fn entry_of_model(model: &Model) -> PaletteEntry {
    PaletteEntry::Models {
        id: format!("model-{}", model.id.as_ref()),
        label: model.name.to_string(),
        model_id: model.id,
    }
}

fn entry_of_tool(tool: &Tool) -> PaletteEntry {
    PaletteEntry::Tools {
        id: format!("tool-{}", tool.id.as_ref()),
        label: tool.name.to_string(),
        tool_id: tool.id,
    }
}

fn logic_entry(logic: LogicKind, label: &str, hint: &str) -> PaletteEntry {
    let key = label.to_lowercase();
    PaletteEntry::Logic {
        id: format!("logic-{key}"),
        label: label.to_string(),
        hint: hint.to_string(),
        logic,
    }
}

fn logic_entries() -> Vec<PaletteEntry> {
    vec![
        logic_entry(LogicKind::Branch, "Branch", "Route by a condition"),
        logic_entry(LogicKind::Approval, "Approval", "Ask a person first"),
        logic_entry(LogicKind::Wait, "Wait", "Pause before the next step"),
        logic_entry(LogicKind::Loop, "Loop", "Repeat the steps after it"),
    ]
}

/// `PALETTE`.
pub fn palette() -> Vec<PaletteEntry> {
    let mut entries: Vec<PaletteEntry> = MODELS.iter().map(entry_of_model).collect();
    entries.extend(logic_entries());
    entries.extend(TOOLS.iter().map(entry_of_tool));
    entries
}

pub fn press_key_of(entry_id: &str) -> String {
    format!("palette-{entry_id}")
}

pub fn entry_of(id: &str) -> Option<PaletteEntry> {
    palette().into_iter().find(|entry| entry.id() == id)
}

/// Agents take the series colours in their fixed order, so the third agent of a flow is always the third colour.
const SERIES_ORDER: [SeriesSlot; 5] = [
    SeriesSlot::One,
    SeriesSlot::Two,
    SeriesSlot::Three,
    SeriesSlot::Four,
    SeriesSlot::Five,
];

pub fn series_after(agent_count: usize) -> SeriesSlot {
    let index = agent_count % SERIES_ORDER.len();
    SERIES_ORDER[index]
}

fn logic_step_of(logic: LogicKind, id: &str) -> Step {
    let id = id.to_string();
    match logic {
        LogicKind::Branch => {
            let outputs = vec![
                BranchOutput {
                    id: format!("{id}-yes"),
                    label: "If yes".to_string(),
                    steps: Vec::new(),
                },
                BranchOutput {
                    id: format!("{id}-else"),
                    label: "Otherwise".to_string(),
                    steps: Vec::new(),
                },
            ];
            Step::Branch(BranchStep {
                id,
                name: "New branch".to_string(),
                outputs,
            })
        }
        LogicKind::Approval => {
            let approval = ApprovalSetup {
                approver_id: PersonId::Maren,
                timeout_hours: TimeoutHours::Four,
                on_timeout: TimeoutRule::Deny,
            };
            Step::Approval(ApprovalStep {
                id,
                name: "Ask a person".to_string(),
                approval,
            })
        }
        LogicKind::Wait => Step::Wait(WaitStep {
            id,
            name: "Wait".to_string(),
            duration: WaitDuration::OneHour,
        }),
        LogicKind::Loop => Step::Loop(LoopStep {
            id,
            name: "Repeat".to_string(),
            rounds: LoopRounds::Three,
        }),
    }
}

fn tool_step_of(tool_id: ToolId, id: &str) -> Step {
    let tool = tool_of(tool_id);
    let first_action = tool.actions.iter().find(|action| !action.is_event);
    let action = first_action.unwrap_or(&tool.actions[0]);
    let setup = ToolSetup {
        tool_id: tool.id,
        action_id: action.id.to_string(),
        values: values_of(action),
    };
    Step::Tool(ToolStep {
        id: id.to_string(),
        name: action.label.to_string(),
        tool: setup,
    })
}

fn agent_step_of(model_id: ModelId, id: &str, series: SeriesSlot) -> Step {
    let agent = AgentSetup {
        instructions: String::new(),
        model_id,
        creativity: Creativity::Balanced,
        streams: false,
        remembers: false,
        retries: true,
        output_name: "answer".to_string(),
        output_parts: Vec::new(),
    };
    Step::Agent(AgentStep {
        id: id.to_string(),
        name: "New agent".to_string(),
        seed: id.to_string(),
        series,
        agent,
    })
}

/// A step as it lands on the canvas: ready to run, with the first action of its product and plain settings.
pub fn step_of_entry(entry: &PaletteEntry, id: &str, series: SeriesSlot) -> Step {
    match entry {
        PaletteEntry::Logic { logic, .. } => logic_step_of(*logic, id),
        PaletteEntry::Tools { tool_id, .. } => tool_step_of(*tool_id, id),
        PaletteEntry::Models { model_id, .. } => agent_step_of(*model_id, id, series),
    }
}
