use crate::components::hooks::use_session::{SessionStep, StepBy};
use crate::components::lib::brand_logos::BrandSlug;

use super::data::{ToolId, tool_of};

#[derive(Clone, PartialEq)]
pub struct ToolsState {
    pub connected: Vec<ToolId>,
    pub open_id: Option<ToolId>,
    pub is_connecting: bool,
}

#[derive(Clone, PartialEq)]
pub enum ToolsAction {
    Opened { id: ToolId },
    Closed,
    ConnectStarted,
    Connected,
    Disconnected { id: ToolId },
}

type Step = SessionStep<ToolsState, ToolsAction>;

pub fn initial() -> ToolsState {
    ToolsState {
        connected: Vec::new(),
        open_id: None,
        is_connecting: false,
    }
}

pub const CONNECT_MS: u64 = 800;

fn connect_started(state: &ToolsState) -> ToolsState {
    let Some(open_id) = state.open_id else {
        return state.clone();
    };
    let is_already = state.connected.contains(&open_id);
    if is_already {
        return state.clone();
    }
    ToolsState {
        is_connecting: true,
        ..state.clone()
    }
}

fn connected(state: &ToolsState) -> ToolsState {
    let Some(open_id) = state.open_id else {
        return state.clone();
    };
    if !state.is_connecting {
        return state.clone();
    }
    let mut next = state.connected.clone();
    next.push(open_id);
    ToolsState {
        connected: next,
        is_connecting: false,
        ..state.clone()
    }
}

fn disconnected(state: &ToolsState, id: ToolId) -> ToolsState {
    let mut rest = state.connected.clone();
    rest.retain(|connected_id| *connected_id != id);
    ToolsState {
        connected: rest,
        ..state.clone()
    }
}

pub fn reducer(state: &ToolsState, action: &ToolsAction) -> ToolsState {
    match action {
        ToolsAction::Opened { id } => ToolsState {
            open_id: Some(*id),
            is_connecting: false,
            ..state.clone()
        },
        ToolsAction::Closed => ToolsState {
            open_id: None,
            is_connecting: false,
            ..state.clone()
        },
        ToolsAction::ConnectStarted => connect_started(state),
        ToolsAction::Connected => connected(state),
        ToolsAction::Disconnected { id } => disconnected(state, *id),
    }
}

const DEMO_TOOLS: [ToolId; 4] = [
    BrandSlug::Gmail,
    BrandSlug::GitHub,
    BrandSlug::Notion,
    BrandSlug::Stripe,
];

/// The demo's press on the pill of the tool `id`.
fn press_of(id: ToolId) -> &'static str {
    let found = tool_of(id);
    let Some(tool) = found else {
        return "";
    };
    tool.press
}

fn connecting(id: ToolId, first_after: f64) -> Vec<Step> {
    vec![
        SessionStep::new(first_after, ToolsAction::Opened { id })
            .by(StepBy::Demo)
            .press(press_of(id)),
        SessionStep::new(1500.0, ToolsAction::ConnectStarted)
            .by(StepBy::Demo)
            .press("connect"),
        SessionStep::new(2600.0, ToolsAction::Closed).by(StepBy::Demo),
    ]
}

fn first_after_of(is_first: bool) -> f64 {
    if is_first {
        return 2200.0;
    }
    1400.0
}

/// Four tools are opened and connected one after the other, so the rows fill in with colour as
/// the round goes on.
pub fn script() -> Vec<Step> {
    let mut steps = Vec::new();
    for (index, id) in DEMO_TOOLS.iter().enumerate() {
        let is_first = index == 0;
        let first_after = first_after_of(is_first);
        let tool_steps = connecting(*id, first_after);
        steps.extend(tool_steps);
    }
    steps
}

/// Under reduced motion three tools are connected and a fourth waits to be.
pub fn resting() -> ToolsState {
    ToolsState {
        connected: vec![BrandSlug::Gmail, BrandSlug::GitHub, BrandSlug::Linear],
        open_id: Some(BrandSlug::Notion),
        is_connecting: false,
    }
}

pub const LOOP_AFTER_MS: f64 = 2800.0;
