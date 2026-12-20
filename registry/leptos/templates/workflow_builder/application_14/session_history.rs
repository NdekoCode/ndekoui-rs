use super::flow::step_of;
use super::model::Workflow;
use super::run::reconciled_run;
use super::session::BuilderState;

const HISTORY_DEPTH: usize = 50;

/// True when `edit_key` names the same edit as the last one: a text typed key by key.
fn is_continued(state: &BuilderState, edit_key: Option<&str>) -> bool {
    let Some(key) = edit_key else {
        return false;
    };
    state.last_edit_key.as_deref() == Some(key)
}

fn past_after(state: &BuilderState, continues_edit: bool) -> Vec<Workflow> {
    if continues_edit {
        return state.past.clone();
    }
    let mut grown = state.past.clone();
    grown.push(state.workflow.clone());
    let overflow = grown.len().saturating_sub(HISTORY_DEPTH);
    grown.drain(..overflow);
    grown
}

fn selected_in(workflow: &Workflow, id: Option<&str>) -> Option<String> {
    let step = step_of(workflow, id)?;
    Some(step.id().to_string())
}

/// Every change to the flow goes through here, so Undo can walk each of them back. Edits that
/// carry the same key continue one another: a text typed key by key is one step of the history.
pub fn edited(state: &BuilderState, workflow: Workflow, edit_key: Option<String>) -> BuilderState {
    if workflow == state.workflow {
        return state.clone();
    }
    let continues_edit = is_continued(state, edit_key.as_deref());
    let past = past_after(state, continues_edit);
    let selected_id = selected_in(&workflow, state.selected_id.as_deref());
    let run = reconciled_run(&state.run, &workflow);
    BuilderState {
        workflow,
        past,
        future: Vec::new(),
        last_edit_key: edit_key,
        arrived_id: None,
        notice: None,
        selected_id,
        run,
        ..state.clone()
    }
}

/// `state.notice?.restoresId ?? state.selectedId`: the step an Undo brings back, else the one
/// selected.
fn restored_id_of(state: &BuilderState) -> Option<&str> {
    if let Some(notice) = &state.notice
        && let Some(id) = &notice.restores_id
    {
        return Some(id);
    }
    state.selected_id.as_deref()
}

/// A walk through the history shows the flow as it was: what was selected stays so only if it is
/// still there.
fn walked_to(
    state: &BuilderState,
    workflow: Workflow,
    past: Vec<Workflow>,
    future: Vec<Workflow>,
) -> BuilderState {
    let restored_id = restored_id_of(state);
    let selected_id = selected_in(&workflow, restored_id);
    let run = reconciled_run(&state.run, &workflow);
    BuilderState {
        workflow,
        past,
        future,
        last_edit_key: None,
        arrived_id: None,
        notice: None,
        selected_id,
        run,
        ..state.clone()
    }
}

pub fn undone(state: &BuilderState) -> BuilderState {
    let Some(previous) = state.past.last() else {
        return state.clone();
    };
    let previous = previous.clone();
    let mut past = state.past.clone();
    past.pop();
    let mut future = vec![state.workflow.clone()];
    future.extend(state.future.iter().cloned());
    let walked = walked_to(state, previous, past, future);
    BuilderState {
        spoken: "Undone".to_string(),
        ..walked
    }
}

pub fn redone(state: &BuilderState) -> BuilderState {
    let Some(next) = state.future.first() else {
        return state.clone();
    };
    let next = next.clone();
    let mut past = state.past.clone();
    past.push(state.workflow.clone());
    let future = state.future[1..].to_vec();
    let walked = walked_to(state, next, past, future);
    BuilderState {
        spoken: "Redone".to_string(),
        ..walked
    }
}
