use ndekoui_core::agent_run::{RunEvent, RunOutcome, RunSnapshot, RunStatus};
use ndekoui_core::run_session::{
    RESTING_EPOCH_MS, RunBatch, apply_batch_at, batch, batch_of, resting_of,
};

fn started() -> RunEvent {
    RunEvent::RunStarted {
        title: Some("Triage".to_string()),
    }
}

#[test]
fn a_batch_lands_its_events_in_order_at_one_time() {
    let action = batch_of(vec![started(), RunEvent::RunFinished(RunOutcome::Done)]);
    let run = RunSnapshot::default();
    let landed = apply_batch_at(&run, &action, 5000.0);
    assert_eq!(landed.title, "Triage");
    assert_eq!(landed.status, RunStatus::Done);
    assert_eq!(landed.started_at, Some(5000.0));
    assert_eq!(landed.ended_at, Some(5000.0));
}

#[test]
fn an_empty_batch_keeps_the_run() {
    let run = RunSnapshot::default();
    let landed = apply_batch_at(&run, &RunBatch::default(), 5000.0);
    assert_eq!(landed, run);
}

#[test]
fn a_batch_step_is_the_agents() {
    let step = batch(300.0, vec![started()]);
    assert_eq!(step.after, 300.0);
    assert_eq!(step.action.events, vec![started()]);
    assert!(step.press.is_none());
}

#[test]
fn the_resting_state_spreads_the_times_like_the_script() {
    let script = vec![
        batch(300.0, vec![started()]),
        batch(1200.0, vec![RunEvent::RunFinished(RunOutcome::Done)]),
    ];
    let resting = resting_of(RunSnapshot::default(), &script, apply_batch_at);
    let started_at = RESTING_EPOCH_MS + 300.0;
    let ended_at = started_at + 1200.0;
    assert_eq!(resting.started_at, Some(started_at));
    assert_eq!(resting.ended_at, Some(ended_at));
    assert_eq!(resting.status, RunStatus::Done);
}
