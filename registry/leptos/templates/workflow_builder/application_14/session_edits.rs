use crate::components::lib::words::count_of;

use super::catalog::{entry_of, series_after, step_of_entry};
use super::edits::{changed, copy_of, inserted, removed};
use super::flow::{agent_count_of, placement_of, step_of, with_inside};
use super::model::{AgentStep, InsertAt, Step, Workflow};
use super::session::{BuilderState, InspectorTab, Notice};
use super::session_history::edited;

fn named_as(step: Step, name: Option<&str>) -> Step {
    let Some(name) = name else {
        return step;
    };
    step.with_name(name.to_string())
}

/// A new step takes the selection, and the inspector opens on its setup.
fn arrived(state: BuilderState, step: &Step, spoken: String) -> BuilderState {
    let id = step.id().to_string();
    BuilderState {
        selected_id: Some(id.clone()),
        arrived_id: Some(id),
        tab: InspectorTab::Setup,
        is_following_run: false,
        spoken,
        ..state
    }
}

pub fn step_added(
    state: &BuilderState,
    entry_id: &str,
    at: &InsertAt,
    id: &str,
    name: Option<&str>,
) -> BuilderState {
    let Some(entry) = entry_of(entry_id) else {
        return state.clone();
    };
    let agent_count = agent_count_of(&state.workflow);
    let series = series_after(agent_count);
    let fresh = step_of_entry(&entry, id, series);
    let step = named_as(fresh, name);
    let mut workflow = inserted(&state.workflow, at, &step);
    let mut placement = placement_of(&state.workflow, at);
    let is_place_gone = workflow == state.workflow;
    if is_place_gone {
        workflow = inserted(&state.workflow, &InsertAt::End, &step);
        placement = placement_of(&state.workflow, &InsertAt::End);
    }
    let next = edited(state, workflow, None);
    let spoken = format!("{} added {placement}", step.name());
    arrived(next, &step, spoken)
}

fn removed_text_of(count: usize) -> String {
    if count == 1 {
        return "Step removed".to_string();
    }
    let steps = count_of(count, "step", Some("steps"));
    format!("{steps} removed")
}

pub fn step_removed(state: &BuilderState, id: &str) -> BuilderState {
    let Some(step) = step_of(&state.workflow, Some(id)) else {
        return state.clone();
    };
    let gone = with_inside(step);
    let text = removed_text_of(gone.len());
    let spoken = format!("{} removed. Undo is in the tool bar", step.name());
    let workflow = removed(&state.workflow, id);
    let next = edited(state, workflow, None);
    let notice_count = state.notice_count + 1;
    let notice = Notice {
        token: notice_count,
        text,
        can_undo: true,
        restores_id: Some(id.to_string()),
    };
    BuilderState {
        notice: Some(notice),
        notice_count,
        spoken,
        ..next
    }
}

/// A copied agent is another agent: it takes the next series colour, never the one of its model.
fn recolored(copy: Step, workflow: &Workflow) -> Step {
    match copy {
        Step::Agent(agent) => {
            let agent_count = agent_count_of(workflow);
            let series = series_after(agent_count);
            Step::Agent(AgentStep { series, ..agent })
        }
        other => other,
    }
}

pub fn step_duplicated(state: &BuilderState, id: &str, copy_id: &str) -> BuilderState {
    let Some(step) = step_of(&state.workflow, Some(id)) else {
        return state.clone();
    };
    let plain_copy = copy_of(step, copy_id);
    let copy = recolored(plain_copy, &state.workflow);
    let after = InsertAt::After {
        step_id: id.to_string(),
    };
    let workflow = inserted(&state.workflow, &after, &copy);
    let spoken = format!("{} added after {}", copy.name(), step.name());
    let next = edited(state, workflow, None);
    arrived(next, &copy, spoken)
}

pub fn step_renamed(state: &BuilderState, id: &str, name: &str) -> BuilderState {
    let workflow = changed(&state.workflow, id, |step| step.with_name(name.to_string()));
    let next = edited(state, workflow, None);
    BuilderState {
        spoken: format!("Renamed to {name}"),
        ..next
    }
}

pub fn workflow_renamed(state: &BuilderState, name: &str) -> BuilderState {
    if name == state.workflow.name {
        return state.clone();
    }
    let renamed = Workflow {
        name: name.to_string(),
        ..state.workflow.clone()
    };
    let next = edited(state, renamed, None);
    BuilderState {
        spoken: format!("Workflow renamed to {name}"),
        ..next
    }
}
