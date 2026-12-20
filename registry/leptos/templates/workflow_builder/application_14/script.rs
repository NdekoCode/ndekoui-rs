use std::sync::LazyLock;

use crate::components::hooks::use_session::{SessionStep, StepBy};
use crate::components::lib::demonstration::{key_delay_of, prefixes_of};
use crate::components::lib::run_session::resting_of;

use super::data::DEMO_STEP;
use super::model::InsertAt;
use super::run::{Decision, RunPhase};
use super::samples::{SampleId, sample_press_key_of};
use super::session::{
    BuilderAction, BuilderState, Cue, SaveState, SaveStatus, apply_at, initial, is_cue_open,
};
use super::session_setup::AgentPatch;

type Step = SessionStep<BuilderState, BuilderAction>;

/// The pace a person types at, the default of the library: the script has no need of a faster
/// one.
const KEY_MS: u64 = 42;

pub const SAVE_MS: f64 = 900.0;

/// A request that waits on a person is answered by the demonstration after this long.
const DEMO_DECIDES_AFTER_MS: f64 = 2500.0;

pub const LOOP_AFTER_MS: f64 = 3600.0;

/// `nodePressKeyOf(DEMO_STEP.afterId)`: the card of the step the new one goes after.
const AFTER_STEP_PRESS: &str = "node-track";

/// `pressKeyOf(DEMO_STEP.entryId)`: the palette entry of the new step.
const ENTRY_PRESS: &str = "palette-model-claude-haiku";

const SAVE_PRESS: &str = "save";

const RUN_PRESS: &str = "run";

const ALLOW_PRESS: &str = "allow";

fn has_run_once(state: &BuilderState) -> bool {
    state.run.token >= 1
}

fn has_run_twice(state: &BuilderState) -> bool {
    state.run.token >= 2
}

fn has_no_request(state: &BuilderState) -> bool {
    state.run.phase != RunPhase::Waiting
}

fn typing_step_of(index: usize, typed: String, start_after: u64) -> Step {
    let after = key_delay_of(index, start_after, KEY_MS);
    let patch = AgentPatch {
        instructions: Some(typed),
        ..AgentPatch::default()
    };
    let action = BuilderAction::AgentChanged {
        id: DEMO_STEP.id.to_string(),
        patch,
    };
    SessionStep::new(after as f64, action).by(StepBy::Demo)
}

fn typing_steps(text: &str, start_after: u64) -> Vec<Step> {
    let prefixes = prefixes_of(text);
    let mut steps = Vec::new();
    for (index, typed) in prefixes.into_iter().enumerate() {
        let step = typing_step_of(index, typed, start_after);
        steps.push(step);
    }
    steps
}

/// The run is played by its own clock. The script waits here until the run reaches the cue.
fn wait_for(cue: Cue) -> Step {
    SessionStep::new(0.0, BuilderAction::CuePassed { cue })
}

/// A sheet the demonstration opens or closes, as a person would on a narrow page.
fn sheet(after: f64, action: BuilderAction) -> Step {
    SessionStep::new(after, action).by(StepBy::Demo)
}

fn palette_sheet(after: f64, is_open: bool) -> Step {
    sheet(after, BuilderAction::PaletteSheet { is_open })
}

fn inspector_sheet(after: f64, is_open: bool) -> Step {
    sheet(after, BuilderAction::InspectorSheet { is_open })
}

fn picked_after_step() -> Step {
    let id = Some(DEMO_STEP.after_id.to_string());
    SessionStep::new(1200.0, BuilderAction::Selected { id })
        .by(StepBy::Demo)
        .press(AFTER_STEP_PRESS)
}

fn added_step() -> Step {
    let at = InsertAt::After {
        step_id: DEMO_STEP.after_id.to_string(),
    };
    let action = BuilderAction::StepAdded {
        entry_id: DEMO_STEP.entry_id.to_string(),
        at,
        id: DEMO_STEP.id.to_string(),
        name: Some(DEMO_STEP.name.to_string()),
    };
    SessionStep::new(800.0, action)
        .by(StepBy::Demo)
        .press(ENTRY_PRESS)
}

/// A step is added to the Delivery branch and set up. On a narrow page the palette and the
/// inspector live in sheets, which the demonstration opens and closes as a person would.
fn building() -> Vec<Step> {
    let mut steps = vec![
        picked_after_step(),
        palette_sheet(450.0, true),
        added_step(),
        palette_sheet(350.0, false),
        inspector_sheet(300.0, true),
    ];
    let typing = typing_steps(DEMO_STEP.instructions, 600);
    steps.extend(typing);
    steps.push(inspector_sheet(500.0, false));
    let save = SessionStep::new(400.0, BuilderAction::SaveStarted)
        .by(StepBy::Demo)
        .press(SAVE_PRESS);
    steps.push(save);
    steps.push(SessionStep::new(SAVE_MS, BuilderAction::Saved));
    steps
}

fn run_with(after: f64, sample_id: SampleId, press: &'static str) -> Step {
    SessionStep::new(after, BuilderAction::RunStarted { sample_id })
        .by(StepBy::Person)
        .press(press)
}

fn allowed_step() -> Step {
    let action = BuilderAction::Decided {
        decision: Decision::Approved,
    };
    SessionStep::new(DEMO_DECIDES_AFTER_MS, action)
        .by(StepBy::Person)
        .press(ALLOW_PRESS)
        .answered_when(has_no_request)
}

/// Two runs: a delivery question that goes through the new step, then a refund that stops on the
/// approval. Starting a run and answering the approval are the steps of a person.
fn running() -> Vec<Step> {
    let refund_press = sample_press_key_of(SampleId::Refund);
    let delivery = run_with(1000.0, SampleId::Delivery, RUN_PRESS).answered_when(has_run_once);
    let refund = run_with(1100.0, SampleId::Refund, refund_press).answered_when(has_run_twice);
    vec![
        delivery,
        wait_for(Cue::Reply),
        inspector_sheet(250.0, true),
        wait_for(Cue::Settled),
        inspector_sheet(1000.0, false),
        refund,
        wait_for(Cue::Settled),
        allowed_step(),
        wait_for(Cue::Reply),
        inspector_sheet(250.0, true),
        wait_for(Cue::Settled),
        inspector_sheet(1000.0, false),
    ]
}

/// `SCRIPT`.
pub fn script() -> Vec<Step> {
    let mut steps = building();
    steps.extend(running());
    steps
}

fn cues_of(steps: &[Step]) -> Vec<Cue> {
    let mut cues = Vec::new();
    for step in steps {
        if let BuilderAction::CuePassed { cue } = &step.action {
            cues.push(*cue);
        }
    }
    cues
}

static CUES: LazyLock<Vec<Cue>> = LazyLock::new(|| cues_of(&script()));

/// The steps of the system hold while the run has not reached the cue the script waits for.
pub fn holds_for_run(state: &BuilderState) -> bool {
    let found = CUES.get(state.cues_passed);
    let cue = found.copied().unwrap_or(Cue::Settled);
    !is_cue_open(state, cue)
}

/// `RESTING`: under reduced motion the flow shows its last run finished, the Refund branch taken,
/// the others skipped, the reply written.
pub fn resting() -> BuilderState {
    let steps = script();
    let played = resting_of(initial(), &steps, apply_at);
    let save = SaveState {
        status: SaveStatus::Saved,
        at: None,
    };
    BuilderState {
        save,
        arrived_id: None,
        notice: None,
        spoken: String::new(),
        is_palette_open: false,
        is_inspector_open: false,
        ..played
    }
}
