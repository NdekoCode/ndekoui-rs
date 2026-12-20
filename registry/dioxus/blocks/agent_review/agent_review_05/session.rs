use crate::components::hooks::use_session::{SessionStep, StepBy};

use super::data::{AgentId, CHANGE_ORDER, ChangeId, ParagraphId};

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum DocView {
    Doc,
    Table,
}

impl DocView {
    pub fn value(self) -> &'static str {
        match self {
            Self::Doc => "doc",
            Self::Table => "table",
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum ChangeStatus {
    Hidden,
    Typing,
    Pending,
    Accepted,
    Rejected,
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum CommentStatus {
    Hidden,
    Typing,
    Posted,
    Resolved,
}

/// Where an agent is and what it does.
#[derive(Clone, Copy, PartialEq)]
pub struct Pointer {
    /// The paragraph the agent is on, or None while it is idle and its
    /// pointer fades.
    pub target: Option<ParagraphId>,
    pub action: &'static str,
    pub spend_usd: f64,
}

#[derive(Clone, PartialEq)]
pub struct DocState {
    pub view: DocView,
    pub writer: Pointer,
    pub reviewer: Pointer,
    pub first_change: ChangeStatus,
    pub second_change: ChangeStatus,
    pub comment: CommentStatus,
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Decision {
    Accepted,
    Rejected,
}

#[derive(Clone)]
pub enum DocAction {
    Pointer(AgentId, Pointer),
    Change(ChangeId, ChangeStatus),
    Comment(CommentStatus),
    Decided(ChangeId, Decision),
    AcceptAll,
    View(DocView),
    Batch(Vec<DocAction>),
}

type Step = SessionStep<DocState, DocAction>;

const IDLE: Pointer = Pointer {
    target: None,
    action: "Idle",
    spend_usd: 0.0,
};

pub fn initial() -> DocState {
    DocState {
        view: DocView::Doc,
        writer: IDLE,
        reviewer: IDLE,
        first_change: ChangeStatus::Hidden,
        second_change: ChangeStatus::Hidden,
        comment: CommentStatus::Hidden,
    }
}

pub fn pointer_of(state: &DocState, agent: AgentId) -> Pointer {
    match agent {
        AgentId::Writer => state.writer,
        AgentId::Reviewer => state.reviewer,
    }
}

pub fn change_status_of(state: &DocState, id: ChangeId) -> ChangeStatus {
    match id {
        ChangeId::C1 => state.first_change,
        ChangeId::C2 => state.second_change,
    }
}

fn with_pointer(state: &DocState, agent: AgentId, pointer: Pointer) -> DocState {
    match agent {
        AgentId::Writer => DocState {
            writer: pointer,
            ..state.clone()
        },
        AgentId::Reviewer => DocState {
            reviewer: pointer,
            ..state.clone()
        },
    }
}

fn with_change(state: &DocState, id: ChangeId, status: ChangeStatus) -> DocState {
    match id {
        ChangeId::C1 => DocState {
            first_change: status,
            ..state.clone()
        },
        ChangeId::C2 => DocState {
            second_change: status,
            ..state.clone()
        },
    }
}

fn is_pending(state: &DocState, id: ChangeId) -> bool {
    change_status_of(state, id) == ChangeStatus::Pending
}

/// How many suggestions wait for a decision.
pub fn pending_count_of(state: &DocState) -> usize {
    let pending = CHANGE_ORDER.into_iter().filter(|id| is_pending(state, *id));
    pending.count()
}

fn status_of_decision(decision: Decision) -> ChangeStatus {
    match decision {
        Decision::Accepted => ChangeStatus::Accepted,
        Decision::Rejected => ChangeStatus::Rejected,
    }
}

fn decided(state: &DocState, id: ChangeId, decision: Decision) -> DocState {
    if !is_pending(state, id) {
        return state.clone();
    }
    let status = status_of_decision(decision);
    with_change(state, id, status)
}

fn accept_all(state: &DocState) -> DocState {
    let mut next = state.clone();
    for id in CHANGE_ORDER {
        next = decided(&next, id, Decision::Accepted);
    }
    next
}

pub fn reducer(state: &DocState, action: &DocAction) -> DocState {
    match action {
        DocAction::Pointer(agent, pointer) => with_pointer(state, *agent, *pointer),
        DocAction::Change(id, status) => with_change(state, *id, *status),
        DocAction::Comment(status) => DocState {
            comment: *status,
            ..state.clone()
        },
        DocAction::Decided(id, decision) => decided(state, *id, *decision),
        DocAction::AcceptAll => accept_all(state),
        DocAction::View(view) => DocState {
            view: *view,
            ..state.clone()
        },
        DocAction::Batch(actions) => {
            let mut next = state.clone();
            for inner in actions {
                next = reducer(&next, inner);
            }
            next
        }
    }
}

fn frame(after: f64, actions: Vec<DocAction>) -> Step {
    SessionStep::new(after, DocAction::Batch(actions))
}

fn pointing(
    agent: AgentId,
    target: Option<ParagraphId>,
    action: &'static str,
    spend_usd: f64,
) -> DocAction {
    let pointer = Pointer {
        target,
        action,
        spend_usd,
    };
    DocAction::Pointer(agent, pointer)
}

fn has_decided_first(state: &DocState) -> bool {
    !is_pending(state, ChangeId::C1)
}

fn has_nothing_pending(state: &DocState) -> bool {
    pending_count_of(state) == 0
}

/// One character every tick while a suggestion types itself.
pub const TYPE_TICK_MS: u32 = 45;

/// A request that waits on a person is answered by the demonstration after
/// this long.
const DECIDE_AFTER_MS: f64 = 2500.0;

pub fn script() -> Vec<Step> {
    let writer = AgentId::Writer;
    let reviewer = AgentId::Reviewer;
    let proposal = Some(ParagraphId::Proposal);
    let problem = Some(ParagraphId::Problem);
    let measure = Some(ParagraphId::Measure);
    vec![
        frame(800.0, vec![pointing(writer, proposal, "Reading", 0.004)]),
        frame(
            1300.0,
            vec![
                pointing(writer, proposal, "Suggesting an edit", 0.007),
                DocAction::Change(ChangeId::C1, ChangeStatus::Typing),
            ],
        ),
        frame(
            2100.0,
            vec![
                DocAction::Change(ChangeId::C1, ChangeStatus::Pending),
                pointing(writer, proposal, "Suggested an edit", 0.011),
                pointing(reviewer, problem, "Reading", 0.003),
            ],
        ),
        frame(
            1200.0,
            vec![
                pointing(reviewer, problem, "Commenting", 0.005),
                DocAction::Comment(CommentStatus::Typing),
            ],
        ),
        frame(
            1600.0,
            vec![
                DocAction::Comment(CommentStatus::Posted),
                pointing(reviewer, None, "Idle", 0.007),
                pointing(writer, measure, "Suggesting an edit", 0.013),
                DocAction::Change(ChangeId::C2, ChangeStatus::Typing),
            ],
        ),
        frame(
            1500.0,
            vec![
                DocAction::Change(ChangeId::C2, ChangeStatus::Pending),
                pointing(writer, None, "Idle", 0.016),
            ],
        ),
        SessionStep::new(
            DECIDE_AFTER_MS,
            DocAction::Decided(ChangeId::C1, Decision::Accepted),
        )
        .by(StepBy::Person)
        .press("accept-c1")
        .answered_when(has_decided_first),
        SessionStep::new(1500.0, DocAction::View(DocView::Table)).by(StepBy::Demo),
        SessionStep::new(2300.0, DocAction::View(DocView::Doc)).by(StepBy::Demo),
        SessionStep::new(1400.0, DocAction::AcceptAll)
            .by(StepBy::Person)
            .press("accept-all")
            .answered_when(has_nothing_pending),
    ]
}

/// Under reduced motion the document rests with one suggestion still to
/// decide, so the tracked change reads.
pub fn resting() -> DocState {
    let mut state = initial();
    let mut steps = script();
    steps.pop();
    for step in steps {
        state = reducer(&state, &step.action);
    }
    reducer(&state, &DocAction::View(DocView::Doc))
}

pub const LOOP_AFTER_MS: f64 = 3400.0;
