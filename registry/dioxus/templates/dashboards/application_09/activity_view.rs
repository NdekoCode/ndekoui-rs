use super::data::{AgentId, RequestId, RunId, agent_of, request_of, run_of};
use super::session::{ActivityEntry, Decision, RunStatus, decision_text_of};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum EntryMark {
    Running,
    Done,
    Allowed,
    Denied,
}

impl EntryMark {
    pub const fn value(self) -> &'static str {
        match self {
            Self::Running => "running",
            Self::Done => "done",
            Self::Allowed => "allowed",
            Self::Denied => "denied",
        }
    }
}

/// What a line of the feed shows.
#[derive(Clone, PartialEq)]
pub struct EntryView {
    /// Who did it: an agent, or `None` when the person did.
    pub agent_id: Option<AgentId>,
    pub text: String,
    pub detail: String,
    pub mark: EntryMark,
}

fn view_of_run(id: RunId, status: RunStatus) -> EntryView {
    let seed = run_of(id);
    let agent_id = Some(seed.agent_id);
    if status == RunStatus::Running {
        return EntryView {
            agent_id,
            text: seed.running_text.to_string(),
            detail: seed.running_detail.to_string(),
            mark: EntryMark::Running,
        };
    }
    EntryView {
        agent_id,
        text: seed.done_text.to_string(),
        detail: seed.done_detail.to_string(),
        mark: EntryMark::Done,
    }
}

fn mark_of_decision(decision: Decision) -> EntryMark {
    if decision == Decision::Approved {
        return EntryMark::Allowed;
    }
    EntryMark::Denied
}

fn view_of_decision(request_id: RequestId, decision: Decision) -> EntryView {
    let request = request_of(request_id);
    let asker = agent_of(request.agent_id);
    EntryView {
        agent_id: None,
        text: decision_text_of(request_id, decision),
        detail: format!("Asked by {}, answered just now", asker.name),
        mark: mark_of_decision(decision),
    }
}

pub fn view_of_entry(entry: &ActivityEntry) -> EntryView {
    match *entry {
        ActivityEntry::Run(id, status) => view_of_run(id, status),
        ActivityEntry::Decision(request_id, decision) => view_of_decision(request_id, decision),
    }
}
