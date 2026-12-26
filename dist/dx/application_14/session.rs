use ndekoui_dioxus::time::now_ms;

use super::data::workflow;
use super::model::{InsertAt, LoopRounds, WaitDuration, Workflow};
use super::run::{Decision, IDLE_RUN, Run, cleared_run, is_busy, is_over, started_run};
use super::run_beats::{Outcome, advanced_run, decided_run};
use super::samples::{SampleId, sample_of};
use super::session_edits::{
    step_added, step_duplicated, step_removed, step_renamed, workflow_renamed,
};
use super::session_history::{redone, undone};
use super::session_setup::{
    AgentPatch, ApprovalPatch, action_picked, agent_changed, approval_changed, field_changed,
    loop_changed, output_added, output_removed, output_renamed, step_reset, wait_changed,
};

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum InspectorTab {
    Setup,
    Variables,
    Run,
}

#[derive(Clone, PartialEq, Debug)]
pub struct Notice {
    pub token: u32,
    pub text: String,
    pub can_undo: bool,
    pub restores_id: Option<String>,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum SaveStatus {
    Saved,
    Saving,
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub struct SaveState {
    pub status: SaveStatus,
    pub at: Option<f64>,
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub struct RunTotals {
    pub duration_ms: f64,
    pub cost_usd: f64,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Cue {
    Reply,
    Settled,
}

#[derive(Clone, PartialEq, Debug)]
pub struct BuilderState {
    pub workflow: Workflow,
    pub saved_workflow: Workflow,
    pub saving_workflow: Option<Workflow>,
    pub save: SaveState,
    pub is_live: bool,
    pub past: Vec<Workflow>,
    pub future: Vec<Workflow>,
    pub last_edit_key: Option<String>,
    pub selected_id: Option<String>,
    pub arrived_id: Option<String>,
    pub tab: InspectorTab,
    pub is_following_run: bool,
    pub run: Run,
    pub last_run: Option<RunTotals>,
    pub notice: Option<Notice>,
    pub notice_count: u32,
    pub spoken: String,
    pub cues_passed: usize,
    pub is_palette_open: bool,
    pub is_inspector_open: bool,
}

#[derive(Clone, Debug)]
pub enum BuilderAction {
    Selected {
        id: Option<String>,
    },
    TabPicked {
        tab: InspectorTab,
    },
    PaletteSheet {
        is_open: bool,
    },
    InspectorSheet {
        is_open: bool,
    },
    StepAdded {
        entry_id: String,
        at: InsertAt,
        id: String,
        name: Option<String>,
    },
    StepRemoved {
        id: String,
    },
    StepDuplicated {
        id: String,
        copy_id: String,
    },
    StepRenamed {
        id: String,
        name: String,
    },
    WorkflowRenamed {
        name: String,
    },
    AgentChanged {
        id: String,
        patch: AgentPatch,
    },
    ApprovalChanged {
        id: String,
        patch: ApprovalPatch,
    },
    ActionPicked {
        id: String,
        action_id: String,
    },
    FieldChanged {
        id: String,
        field_id: String,
        value: String,
    },
    WaitChanged {
        id: String,
        duration: WaitDuration,
    },
    LoopChanged {
        id: String,
        rounds: LoopRounds,
    },
    OutputAdded {
        id: String,
        output_id: String,
    },
    OutputRenamed {
        id: String,
        output_id: String,
        label: String,
    },
    OutputRemoved {
        id: String,
        output_id: String,
    },
    StepReset {
        id: String,
    },
    Undone,
    Redone,
    NoticeCleared {
        token: u32,
    },
    SaveStarted,
    Saved,
    Published {
        is_live: bool,
    },
    RunStarted {
        sample_id: SampleId,
    },
    RunAdvanced {
        token: u32,
        beat: u32,
    },
    Decided {
        decision: Decision,
    },
    RunCleared,
    CuePassed {
        cue: Cue,
    },
}

pub fn initial() -> BuilderState {
    BuilderState {
        workflow: workflow(),
        saved_workflow: workflow(),
        saving_workflow: None,
        save: SaveState {
            status: SaveStatus::Saved,
            at: None,
        },
        is_live: false,
        past: Vec::new(),
        future: Vec::new(),
        last_edit_key: None,
        selected_id: None,
        arrived_id: None,
        tab: InspectorTab::Setup,
        is_following_run: false,
        run: IDLE_RUN,
        last_run: None,
        notice: None,
        notice_count: 0,
        spoken: String::new(),
        cues_passed: 0,
        is_palette_open: false,
        is_inspector_open: false,
    }
}

pub fn has_unsaved_changes(state: &BuilderState) -> bool {
    state.workflow != state.saved_workflow
}

fn selected(state: &BuilderState, id: Option<&str>) -> BuilderState {
    BuilderState {
        selected_id: id.map(str::to_string),
        is_following_run: false,
        last_edit_key: None,
        ..state.clone()
    }
}

fn save_started(state: &BuilderState) -> BuilderState {
    if state.save.status == SaveStatus::Saving {
        return state.clone();
    }
    let save = SaveState {
        status: SaveStatus::Saving,
        at: state.save.at,
    };
    BuilderState {
        saving_workflow: Some(state.workflow.clone()),
        save,
        ..state.clone()
    }
}

fn saved(state: &BuilderState, now: f64) -> BuilderState {
    let is_saving = state.save.status == SaveStatus::Saving;
    let Some(sent) = state.saving_workflow.clone() else {
        return state.clone();
    };
    if !is_saving {
        return state.clone();
    }
    let save = SaveState {
        status: SaveStatus::Saved,
        at: Some(now),
    };
    BuilderState {
        saved_workflow: sent,
        saving_workflow: None,
        save,
        last_edit_key: None,
        spoken: "Saved".to_string(),
        ..state.clone()
    }
}

const LIVE_LINE: &str = "Live. Every new email now runs through this workflow";

const DRAFT_LINE: &str = "Back to draft. New emails wait until you publish again";

fn publish_line_of(is_live: bool) -> &'static str {
    if is_live {
        return LIVE_LINE;
    }
    DRAFT_LINE
}

fn published(state: &BuilderState, is_live: bool) -> BuilderState {
    if is_live == state.is_live {
        return state.clone();
    }
    let notice_count = state.notice_count + 1;
    let text = publish_line_of(is_live).to_string();
    let notice = Notice {
        token: notice_count,
        text: text.clone(),
        can_undo: false,
        restores_id: None,
    };
    BuilderState {
        is_live,
        notice: Some(notice),
        notice_count,
        spoken: text,
        ..state.clone()
    }
}

fn notice_cleared(state: &BuilderState, token: u32) -> BuilderState {
    let shown_token = state.notice.as_ref().map(|notice| notice.token);
    if shown_token != Some(token) {
        return state.clone();
    }
    BuilderState {
        notice: None,
        ..state.clone()
    }
}

fn totals_of(run: &Run) -> RunTotals {
    RunTotals {
        duration_ms: run.duration_ms,
        cost_usd: run.cost_usd,
    }
}

fn spoken_after(before: &str, spoken: &str) -> String {
    if spoken.is_empty() {
        return before.to_string();
    }
    spoken.to_string()
}

fn with_outcome(state: &BuilderState, outcome: Outcome) -> BuilderState {
    let run = outcome.run;
    let is_new_stream = run.streaming_id != state.run.streaming_id;
    let starts_streaming = is_new_stream && run.streaming_id.is_some();
    let follows_stream = starts_streaming && state.is_following_run;
    let has_just_ended = is_over(&run) && !is_over(&state.run);
    let mut next = BuilderState {
        spoken: spoken_after(&state.spoken, &outcome.spoken),
        run,
        ..state.clone()
    };
    if follows_stream {
        next.selected_id = next.run.streaming_id.clone();
        next.tab = InspectorTab::Run;
    }
    if has_just_ended {
        next.last_run = Some(totals_of(&next.run));
    }
    next
}

fn run_started(state: &BuilderState, sample_id: SampleId) -> BuilderState {
    if is_busy(&state.run) {
        return state.clone();
    }
    let sample = sample_of(sample_id);
    let run = started_run(&state.run, &state.workflow, sample_id);
    let spoken = format!("Test run started with the email from {}", sample.from);
    let following = BuilderState {
        is_following_run: true,
        ..state.clone()
    };
    with_outcome(&following, Outcome { run, spoken })
}

fn run_advanced(state: &BuilderState, token: u32, beat: u32) -> BuilderState {
    let is_next_beat = token == state.run.token && beat == state.run.beat;
    if !is_next_beat {
        return state.clone();
    }
    let outcome = advanced_run(&state.run, &state.workflow);
    with_outcome(state, outcome)
}

fn decided(state: &BuilderState, decision: Decision) -> BuilderState {
    let outcome = decided_run(&state.run, &state.workflow, decision);
    with_outcome(state, outcome)
}

fn run_cleared(state: &BuilderState) -> BuilderState {
    if is_busy(&state.run) {
        return state.clone();
    }
    BuilderState {
        run: cleared_run(&state.run),
        ..state.clone()
    }
}

pub fn is_cue_open(state: &BuilderState, cue: Cue) -> bool {
    if !is_busy(&state.run) {
        return true;
    }
    if cue == Cue::Reply {
        return state.run.streaming_id.is_some();
    }
    false
}

const CUE_BEAT_LIMIT: usize = 200;

fn cue_passed(state: &BuilderState, cue: Cue) -> BuilderState {
    let mut next = state.clone();
    for _ in 0..CUE_BEAT_LIMIT {
        if is_cue_open(&next, cue) {
            break;
        }
        let token = next.run.token;
        let beat = next.run.beat;
        next = run_advanced(&next, token, beat);
    }
    next.cues_passed = state.cues_passed + 1;
    next
}

pub fn apply_at(state: &BuilderState, action: &BuilderAction, now: f64) -> BuilderState {
    match action {
        BuilderAction::Selected { id } => selected(state, id.as_deref()),
        BuilderAction::TabPicked { tab } => BuilderState {
            tab: *tab,
            is_following_run: false,
            ..state.clone()
        },
        BuilderAction::PaletteSheet { is_open } => BuilderState {
            is_palette_open: *is_open,
            ..state.clone()
        },
        BuilderAction::InspectorSheet { is_open } => BuilderState {
            is_inspector_open: *is_open,
            ..state.clone()
        },
        BuilderAction::StepAdded {
            entry_id,
            at,
            id,
            name,
        } => step_added(state, entry_id, at, id, name.as_deref()),
        BuilderAction::StepRemoved { id } => step_removed(state, id),
        BuilderAction::StepDuplicated { id, copy_id } => step_duplicated(state, id, copy_id),
        BuilderAction::StepRenamed { id, name } => step_renamed(state, id, name),
        BuilderAction::WorkflowRenamed { name } => workflow_renamed(state, name),
        BuilderAction::AgentChanged { id, patch } => agent_changed(state, id, patch),
        BuilderAction::ApprovalChanged { id, patch } => approval_changed(state, id, patch),
        BuilderAction::ActionPicked { id, action_id } => action_picked(state, id, action_id),
        BuilderAction::FieldChanged {
            id,
            field_id,
            value,
        } => field_changed(state, id, field_id, value),
        BuilderAction::WaitChanged { id, duration } => wait_changed(state, id, *duration),
        BuilderAction::LoopChanged { id, rounds } => loop_changed(state, id, *rounds),
        BuilderAction::OutputAdded { id, output_id } => output_added(state, id, output_id),
        BuilderAction::OutputRenamed {
            id,
            output_id,
            label,
        } => output_renamed(state, id, output_id, label),
        BuilderAction::OutputRemoved { id, output_id } => output_removed(state, id, output_id),
        BuilderAction::StepReset { id } => step_reset(state, id),
        BuilderAction::Undone => undone(state),
        BuilderAction::Redone => redone(state),
        BuilderAction::NoticeCleared { token } => notice_cleared(state, *token),
        BuilderAction::SaveStarted => save_started(state),
        BuilderAction::Saved => saved(state, now),
        BuilderAction::Published { is_live } => published(state, *is_live),
        BuilderAction::RunStarted { sample_id } => run_started(state, *sample_id),
        BuilderAction::RunAdvanced { token, beat } => run_advanced(state, *token, *beat),
        BuilderAction::Decided { decision } => decided(state, *decision),
        BuilderAction::RunCleared => run_cleared(state),
        BuilderAction::CuePassed { cue } => cue_passed(state, *cue),
    }
}

pub fn reducer(state: &BuilderState, action: &BuilderAction) -> BuilderState {
    apply_at(state, action, now_ms())
}
