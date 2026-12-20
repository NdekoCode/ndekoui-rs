use crate::components::hooks::use_session::{SessionStep, StepBy};
use crate::components::lib::run_session::resting_of;
use crate::components::lib::words::count_of;

use super::data::{
    AGENT_TASK, DEMO_TASK, DENIED_NOTE, RUNS, RunId, RunStatus, STAGE_COUNTS_AFTER,
    STAGE_COUNTS_BEFORE, STRIP, TASKS, events_of_day, run_copy_of, spoken_node_of, task_of,
};
use super::graph_layouts::{LayoutId, layout_name_of};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Decision {
    Approved,
    Denied,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct RunLive {
    pub status: RunStatus,
    pub note: &'static str,
}

/// Where each run of the agent stands, as React's `Record<RunId, RunLive>`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Runs {
    enrich: RunLive,
    qualify: RunLive,
    drafts: RunLive,
    merge: RunLive,
}

impl Runs {
    /// Where the run `id` stands.
    pub fn of(&self, id: RunId) -> RunLive {
        match id {
            RunId::Enrich => self.enrich,
            RunId::Qualify => self.qualify,
            RunId::Drafts => self.drafts,
            RunId::Merge => self.merge,
        }
    }

    fn with(self, id: RunId, live: RunLive) -> Self {
        match id {
            RunId::Enrich => Self {
                enrich: live,
                ..self
            },
            RunId::Qualify => Self {
                qualify: live,
                ..self
            },
            RunId::Drafts => Self {
                drafts: live,
                ..self
            },
            RunId::Merge => Self {
                merge: live,
                ..self
            },
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct CrmState {
    pub is_loaded: bool,
    pub layout: LayoutId,
    pub selected_id: Option<&'static str>,
    pub task_ids: Vec<&'static str>,
    pub done_task_ids: Vec<&'static str>,
    pub runs: Runs,
    pub stage_counts: [u32; 5],
    pub day_index: Option<usize>,
    pub is_sidebar_open: bool,
    pub spoken: String,
}

#[derive(Clone, Debug, PartialEq)]
pub enum CrmAction {
    Loaded,
    LayoutSet(LayoutId),
    NodeSelected(Option<&'static str>),
    TaskToggled(&'static str),
    TaskAdded(&'static str),
    RunStarted(RunId),
    RunFinished(RunId),
    Decided(RunId, Decision),
    FunnelUpdated,
    DaySelected(Option<usize>),
    Sidebar(bool),
    Batch(Vec<CrmAction>),
}

type Step = SessionStep<CrmState, CrmAction>;

const MERGE: RunId = RunId::Merge;

const QUIET: RunLive = RunLive {
    status: RunStatus::Done,
    note: "",
};

fn runs_of() -> Runs {
    let mut runs = Runs {
        enrich: QUIET,
        qualify: QUIET,
        drafts: QUIET,
        merge: QUIET,
    };
    for seed in &RUNS {
        let live = RunLive {
            status: seed.status,
            note: seed.note,
        };
        runs = runs.with(seed.id, live);
    }
    runs
}

pub fn initial() -> CrmState {
    let task_ids = TASKS.iter().map(|task| task.id).collect();
    CrmState {
        is_loaded: false,
        layout: LayoutId::Cluster,
        selected_id: None,
        task_ids,
        done_task_ids: Vec::new(),
        runs: runs_of(),
        stage_counts: STAGE_COUNTS_BEFORE,
        day_index: None,
        is_sidebar_open: false,
        spoken: String::new(),
    }
}

fn spoken_selection_of(id: Option<&str>) -> String {
    let Some(id) = id else {
        return String::from("Selection cleared");
    };
    spoken_node_of(id)
}

fn task_toggled(state: &CrmState, id: &'static str) -> CrmState {
    let task = task_of(id);
    let is_done = state.done_task_ids.contains(&id);
    if is_done {
        let kept = state.done_task_ids.iter().filter(|done_id| **done_id != id);
        let done_task_ids = kept.copied().collect();
        let spoken = format!("{}, open again", task.title);
        return CrmState {
            done_task_ids,
            spoken,
            ..state.clone()
        };
    }
    let mut done_task_ids = state.done_task_ids.clone();
    done_task_ids.push(id);
    let spoken = format!("{}, done", task.title);
    CrmState {
        done_task_ids,
        spoken,
        ..state.clone()
    }
}

fn task_added(state: &CrmState, id: &'static str) -> CrmState {
    let is_known = state.task_ids.contains(&id);
    if is_known {
        return state.clone();
    }
    let mut task_ids = vec![id];
    task_ids.extend(state.task_ids.iter().copied());
    CrmState {
        task_ids,
        ..state.clone()
    }
}

fn run_patched(state: &CrmState, id: RunId, from: RunStatus, to: RunLive) -> CrmState {
    let run = state.runs.of(id);
    if run.status != from {
        return state.clone();
    }
    let runs = state.runs.with(id, to);
    CrmState {
        runs,
        ..state.clone()
    }
}

fn run_started(state: &CrmState, id: RunId) -> CrmState {
    let copy = run_copy_of(id);
    let live = RunLive {
        status: RunStatus::Running,
        note: copy.running,
    };
    run_patched(state, id, RunStatus::Queued, live)
}

fn run_finished(state: &CrmState, id: RunId) -> CrmState {
    let copy = run_copy_of(id);
    let live = RunLive {
        status: RunStatus::Done,
        note: copy.done,
    };
    run_patched(state, id, RunStatus::Running, live)
}

fn decided(state: &CrmState, id: RunId, decision: Decision) -> CrmState {
    if decision == Decision::Approved {
        let copy = run_copy_of(id);
        let live = RunLive {
            status: RunStatus::Running,
            note: copy.running,
        };
        let next = run_patched(state, id, RunStatus::Waiting, live);
        return CrmState {
            spoken: String::from("Allowed. Scout merges the duplicates"),
            ..next
        };
    }
    let live = RunLive {
        status: RunStatus::Done,
        note: DENIED_NOTE,
    };
    let next = run_patched(state, id, RunStatus::Waiting, live);
    CrmState {
        spoken: String::from("Denied. Nothing is merged"),
        ..next
    }
}

fn spoken_day_of(index: Option<usize>) -> String {
    let Some(index) = index else {
        return String::from("No day selected");
    };
    let Some(day) = STRIP.get(index) else {
        return String::new();
    };
    let events = events_of_day(index);
    let count = count_of(events.len(), "event", None);
    format!("{}, {count}", day.spoken)
}

pub fn reducer(state: &CrmState, action: &CrmAction) -> CrmState {
    match action {
        CrmAction::Loaded => CrmState {
            is_loaded: true,
            ..state.clone()
        },
        CrmAction::LayoutSet(layout) => {
            let name = layout_name_of(*layout);
            CrmState {
                layout: *layout,
                spoken: format!("{name} layout"),
                ..state.clone()
            }
        }
        CrmAction::NodeSelected(id) => {
            let spoken = spoken_selection_of(*id);
            CrmState {
                selected_id: *id,
                spoken,
                ..state.clone()
            }
        }
        CrmAction::TaskToggled(id) => task_toggled(state, id),
        CrmAction::TaskAdded(id) => task_added(state, id),
        CrmAction::RunStarted(id) => run_started(state, *id),
        CrmAction::RunFinished(id) => run_finished(state, *id),
        CrmAction::Decided(id, decision) => decided(state, *id, *decision),
        CrmAction::FunnelUpdated => CrmState {
            stage_counts: STAGE_COUNTS_AFTER,
            ..state.clone()
        },
        CrmAction::DaySelected(index) => {
            let spoken = spoken_day_of(*index);
            CrmState {
                day_index: *index,
                spoken,
                ..state.clone()
            }
        }
        CrmAction::Sidebar(is_open) => CrmState {
            is_sidebar_open: *is_open,
            ..state.clone()
        },
        CrmAction::Batch(actions) => {
            let mut next = state.clone();
            for inner in actions {
                next = reducer(&next, inner);
            }
            next
        }
    }
}

pub fn open_task_count(state: &CrmState) -> usize {
    let open = state
        .task_ids
        .iter()
        .filter(|id| !state.done_task_ids.contains(*id));
    open.count()
}

fn has_decided(state: &CrmState) -> bool {
    let merge = state.runs.of(MERGE);
    merge.status != RunStatus::Waiting
}

const DEMO_DECIDES_AFTER_MS: f64 = 2000.0;

const SWITCH_MS: f64 = 2600.0;

/// The press of the demonstration on the task it ticks, `task-${DEMO_TASK}`.
const DEMO_TASK_PRESS: &str = "task-proposal";

fn layout_step(after: f64, layout: LayoutId) -> Step {
    SessionStep::new(after, CrmAction::LayoutSet(layout)).by(StepBy::Demo)
}

fn demo_step(after: f64, press: &'static str, action: CrmAction) -> Step {
    SessionStep::new(after, action)
        .by(StepBy::Demo)
        .press(press)
}

fn frame(after: f64, actions: Vec<CrmAction>) -> Step {
    SessionStep::new(after, CrmAction::Batch(actions))
}

fn opening() -> Vec<Step> {
    vec![
        SessionStep::new(700.0, CrmAction::Loaded),
        layout_step(1900.0, LayoutId::Rings),
        layout_step(SWITCH_MS, LayoutId::Grid),
        layout_step(SWITCH_MS, LayoutId::Orbit),
        layout_step(SWITCH_MS, LayoutId::Radial),
        demo_step(
            SWITCH_MS,
            "node-esther",
            CrmAction::NodeSelected(Some("esther")),
        ),
        layout_step(SWITCH_MS, LayoutId::Cluster),
        frame(
            2400.0,
            vec![
                CrmAction::RunFinished(RunId::Qualify),
                CrmAction::FunnelUpdated,
                CrmAction::RunStarted(RunId::Drafts),
            ],
        ),
        demo_step(1800.0, DEMO_TASK_PRESS, CrmAction::TaskToggled(DEMO_TASK)),
        frame(
            1800.0,
            vec![
                CrmAction::RunFinished(RunId::Drafts),
                CrmAction::TaskAdded(AGENT_TASK.id),
            ],
        ),
    ]
}

fn closing() -> Vec<Step> {
    let decide = CrmAction::Decided(MERGE, Decision::Approved);
    vec![
        SessionStep::new(DEMO_DECIDES_AFTER_MS, decide)
            .by(StepBy::Person)
            .press("allow")
            .answered_when(has_decided),
        SessionStep::new(1100.0, CrmAction::RunFinished(MERGE)),
        demo_step(1800.0, "day-3", CrmAction::DaySelected(Some(3))),
        demo_step(SWITCH_MS, "day-6", CrmAction::DaySelected(Some(6))),
    ]
}

pub fn script() -> Vec<Step> {
    [opening(), closing()].concat()
}

/// Under reduced motion the figures are loaded, the agent's work is done and one person of the
/// graph is open.
pub fn resting() -> CrmState {
    let script = script();
    let finished = resting_of(initial(), &script, |state, action, _| {
        reducer(state, action)
    });
    CrmState {
        layout: LayoutId::Orbit,
        day_index: Some(3),
        spoken: String::new(),
        ..finished
    }
}

pub const LOOP_AFTER_MS: f64 = 3500.0;
