//! An agent run as its events build it, the store that holds it, and the
//! formats of its times and costs. The expected values are the ones
//! `registry/ndeko/lib/agent-run.ts` gives under Node for the same events.

use std::sync::{Arc, Mutex};

use ndekoui_core::agent_run::{
    AddedUsage, AgentStatus, ApprovalDecision, ApprovalRequest, ApprovalScope, ApprovalStatus,
    CallStatus, PlanStep, PlanStepPatch, RiskLevel, RunAgent, RunAgentPatch, RunEvent, RunOutcome,
    RunSnapshot, RunStatus, RunStore, RunUsage, SeriesSlot, StepStatus, Timespan, ToolCall,
    ToolCallPatch, elapsed_of, format_cost, format_duration, format_tokens, pending_approvals_of,
    reduce_run, series_color_of,
};
use ndekoui_core::json::JsonValue;

fn step(id: &str, title: &str, substeps: Option<Vec<PlanStep>>) -> PlanStep {
    PlanStep {
        id: id.to_string(),
        title: title.to_string(),
        substeps,
        ..PlanStep::default()
    }
}

fn approval(id: &str, title: &str, risk: RiskLevel) -> ApprovalRequest {
    ApprovalRequest {
        id: id.to_string(),
        title: title.to_string(),
        risk,
        ..ApprovalRequest::default()
    }
}

/// The run Node builds from the same events, at the same times.
fn played_run() -> RunSnapshot {
    let initial = RunSnapshot {
        title: "Deploy".to_string(),
        ..RunSnapshot::default()
    };
    let planner = RunAgent {
        id: "a".to_string(),
        name: "Planner".to_string(),
        series: SeriesSlot::Two,
        ..RunAgent::default()
    };
    let scan = step("s2", "Scan", None);
    let read = step("s1", "Read", Some(vec![scan]));
    let input = vec![("q".to_string(), JsonValue::from("x"))];
    let search = ToolCall {
        id: "c".to_string(),
        tool: "grep".to_string(),
        label: "Search".to_string(),
        status: CallStatus::Running,
        input: Some(input),
        ..ToolCall::default()
    };
    let tag = ApprovalRequest {
        scope: Some(ApprovalScope::Once),
        requested_at: Some(5.0),
        ..approval("p2", "Tag", RiskLevel::Low)
    };
    let events = [
        (100.0, RunEvent::RunStarted { title: None }),
        (110.0, RunEvent::AgentAdded(planner)),
        (
            120.0,
            RunEvent::AgentUpdated {
                id: "a".to_string(),
                patch: RunAgentPatch {
                    status: Some(AgentStatus::Running),
                    ..RunAgentPatch::default()
                },
            },
        ),
        (
            130.0,
            RunEvent::AgentUpdated {
                id: "a".to_string(),
                patch: RunAgentPatch {
                    status: Some(AgentStatus::Done),
                    ended_at: Some(999.0),
                    ..RunAgentPatch::default()
                },
            },
        ),
        (140.0, RunEvent::PlanSet(vec![read])),
        (
            150.0,
            RunEvent::StepUpdated {
                id: "s2".to_string(),
                patch: PlanStepPatch {
                    status: Some(StepStatus::Running),
                    ..PlanStepPatch::default()
                },
            },
        ),
        (
            160.0,
            RunEvent::StepUpdated {
                id: "s2".to_string(),
                patch: PlanStepPatch {
                    status: Some(StepStatus::Skipped),
                    ..PlanStepPatch::default()
                },
            },
        ),
        (170.0, RunEvent::CallStarted(search)),
        (
            180.0,
            RunEvent::CallUpdated {
                id: "c".to_string(),
                patch: ToolCallPatch {
                    status: Some(CallStatus::Failed),
                    error: Some("boom".to_string()),
                    ..ToolCallPatch::default()
                },
            },
        ),
        (
            190.0,
            RunEvent::ApprovalRequested(approval("p1", "Push", RiskLevel::High)),
        ),
        (200.0, RunEvent::ApprovalRequested(tag)),
    ];
    let mut run = initial;
    for (now, event) in events {
        run = reduce_run(run, event, now);
    }
    run
}

fn resolved(run: RunSnapshot, id: &str, decision: ApprovalDecision, now: f64) -> RunSnapshot {
    let scope = session_scope_for(id);
    let event = RunEvent::ApprovalResolved {
        id: id.to_string(),
        decision,
        scope,
    };
    reduce_run(run, event, now)
}

fn session_scope_for(id: &str) -> Option<ApprovalScope> {
    let is_first = id == "p1";
    if is_first {
        return Some(ApprovalScope::Session);
    }
    None
}

#[test]
fn an_empty_run_is_idle_with_a_context_of_two_hundred_thousand_tokens() {
    let run = RunSnapshot::default();
    assert_eq!(run.id, "run");
    assert_eq!(run.title, "Run");
    assert_eq!(run.status, RunStatus::Idle);
    assert_eq!(run.usage, RunUsage::default());
    assert_eq!(run.usage.context_limit, 200_000.0);
    assert_eq!(run.timespan(), Timespan::default());
}

#[test]
fn a_series_slot_reads_its_theme_colour() {
    assert_eq!(series_color_of(SeriesSlot::Three), "var(--series-3)");
    assert_eq!(SeriesSlot::Five.number(), 5);
    assert_eq!(RunStatus::Cancelled.name(), "cancelled");
    assert_eq!(StepStatus::Upcoming.name(), "upcoming");
}

#[test]
fn events_stamp_the_times_they_leave_out() {
    let run = played_run();
    assert_eq!(run.started_at, Some(100.0));
    let agent = &run.agents[0];
    assert_eq!(agent.status, AgentStatus::Done);
    assert_eq!(agent.started_at, Some(120.0));
    assert_eq!(agent.ended_at, Some(999.0));
    let read = &run.plan[0];
    assert_eq!(read.status, StepStatus::Upcoming);
    assert_eq!(read.started_at, None);
    let substeps = read.substeps.as_ref().unwrap();
    let scan = &substeps[0];
    assert_eq!(scan.status, StepStatus::Skipped);
    assert_eq!(scan.timespan().started_at, Some(150.0));
    assert_eq!(scan.timespan().ended_at, Some(160.0));
    let call = &run.calls[0];
    assert_eq!(call.status, CallStatus::Failed);
    assert_eq!(call.error.as_deref(), Some("boom"));
    assert_eq!(call.started_at, Some(170.0));
    assert_eq!(call.ended_at, Some(180.0));
    let expected_input = vec![("q".to_string(), JsonValue::from("x"))];
    assert_eq!(call.input, Some(expected_input));
}

#[test]
fn a_running_run_waits_until_every_approval_has_an_answer() {
    let run = played_run();
    assert_eq!(run.status, RunStatus::Waiting);
    assert_eq!(run.approvals[0].requested_at, Some(190.0));
    assert_eq!(run.approvals[1].requested_at, Some(5.0));
    let pending: Vec<&str> = pending_approvals_of(&run)
        .iter()
        .map(|approval| approval.id.as_str())
        .collect();
    assert_eq!(pending, vec!["p1", "p2"]);
    let run = resolved(run, "p1", ApprovalDecision::Approved, 210.0);
    assert_eq!(run.status, RunStatus::Waiting);
    let first = &run.approvals[0];
    assert_eq!(first.status, ApprovalStatus::Approved);
    assert_eq!(first.scope, Some(ApprovalScope::Session));
    assert_eq!(first.resolved_at, Some(210.0));
    let run = resolved(run, "p2", ApprovalDecision::Denied, 220.0);
    assert_eq!(run.status, RunStatus::Running);
    let second = &run.approvals[1];
    assert_eq!(second.status, ApprovalStatus::Denied);
    assert_eq!(second.scope, Some(ApprovalScope::Once));
    assert!(pending_approvals_of(&run).is_empty());
}

#[test]
fn usage_adds_up_and_the_context_stops_at_its_limit() {
    let run = played_run();
    let first = AddedUsage {
        input_tokens: Some(1200.0),
        output_tokens: Some(300.0),
        cost_usd: Some(0.04),
        context_tokens: Some(150_000.0),
    };
    let run = reduce_run(run, RunEvent::UsageAdded(first), 230.0);
    let second = AddedUsage {
        context_tokens: Some(80_000.0),
        ..AddedUsage::default()
    };
    let run = reduce_run(run, RunEvent::UsageAdded(second), 240.0);
    let expected = RunUsage {
        input_tokens: 1200.0,
        output_tokens: 300.0,
        cost_usd: 0.04,
        context_tokens: 200_000.0,
        context_limit: 200_000.0,
    };
    assert_eq!(run.usage, expected);
    let run = reduce_run(run, RunEvent::RunFinished(RunOutcome::Done), 250.0);
    assert_eq!(run.status, RunStatus::Done);
    assert_eq!(run.ended_at, Some(250.0));
    assert_eq!(run.title, "Deploy");
}

#[test]
fn a_reset_puts_the_snapshot_it_carries() {
    let run = played_run();
    let fresh = RunSnapshot::default();
    let reset = reduce_run(run, RunEvent::Reset(fresh.clone()), 300.0);
    assert_eq!(reset, fresh);
}

#[test]
fn elapsed_time_runs_from_the_start_to_the_end_or_to_now() {
    let not_started = Timespan::default();
    let running = Timespan {
        started_at: Some(10.0),
        ended_at: None,
    };
    let ended = Timespan {
        started_at: Some(10.0),
        ended_at: Some(30.0),
    };
    let ahead = Timespan {
        started_at: Some(60.0),
        ended_at: None,
    };
    assert_eq!(elapsed_of(not_started, 50.0), 0.0);
    assert_eq!(elapsed_of(running, 50.0), 40.0);
    assert_eq!(elapsed_of(ended, 50.0), 20.0);
    assert_eq!(elapsed_of(ahead, 50.0), 0.0);
}

#[test]
fn a_cost_keeps_three_digits_under_a_dollar_and_two_from_one_on() {
    let amounts = [0.042, 0.0, 0.0005, 0.9995, 1.0, 12.4, 1234.567, -5.0, -0.01];
    let written: Vec<String> = amounts.iter().map(|usd| format_cost(*usd)).collect();
    let expected = [
        "$0.042",
        "$0.000",
        "$0.001",
        "$1.000",
        "$1.00",
        "$12.40",
        "$1,234.57",
        "-$5.000",
        "-$0.010",
    ];
    assert_eq!(written, expected);
}

fn fixed_clock() -> f64 {
    1000.0
}

#[test]
fn the_store_tells_its_listeners_in_order_as_a_set_of_them_runs() {
    let store = RunStore::new(RunSnapshot::default(), fixed_clock);
    let calls = Arc::new(Mutex::new(Vec::new()));
    let late_unsubscribe = Arc::new(Mutex::new(None));
    let first_calls = Arc::clone(&calls);
    let first_store = store.clone();
    let first_late = Arc::clone(&late_unsubscribe);
    let _unsubscribe_first = store.subscribe(move || {
        first_calls.lock().unwrap().push("a");
        let mut late = first_late.lock().unwrap();
        if late.is_some() {
            return;
        }
        let late_calls = Arc::clone(&first_calls);
        let unsubscribe = first_store.subscribe(move || {
            late_calls.lock().unwrap().push("late");
        });
        *late = Some(Box::new(unsubscribe) as Box<dyn FnOnce() + Send + Sync>);
    });
    let third_calls = Arc::clone(&calls);
    let unsubscribe_third = store.subscribe(move || {
        third_calls.lock().unwrap().push("c");
    });
    store.dispatch(RunEvent::RunStarted {
        title: Some("One".to_string()),
    });
    unsubscribe_third();
    store.dispatch(RunEvent::RunFinished(RunOutcome::Failed));
    let called = calls.lock().unwrap().clone();
    assert_eq!(called, vec!["a", "c", "late", "a", "late"]);
    let snapshot = store.snapshot();
    assert_eq!(snapshot.title, "One");
    assert_eq!(snapshot.status, RunStatus::Failed);
    assert_eq!(snapshot.started_at, Some(1000.0));
    assert_eq!(snapshot.ended_at, Some(1000.0));
}

#[test]
fn a_duration_reads_in_tenths_seconds_minutes_or_hours() {
    let durations = [
        0.0,
        40.0,
        150.0,
        250.0,
        1050.0,
        4249.0,
        4250.0,
        9949.0,
        9950.0,
        9999.0,
        10_000.0,
        42_000.0,
        59_999.0,
        60_000.0,
        64_000.0,
        3_599_999.0,
        3_600_000.0,
        3_720_000.0,
        86_399_999.0,
        -500.0,
        -40.0,
        f64::NAN,
        f64::INFINITY,
    ];
    let written: Vec<String> = durations.iter().map(|ms| format_duration(*ms)).collect();
    let expected = [
        "0.0s",
        "0.0s",
        "0.1s",
        "0.3s",
        "1.1s",
        "4.2s",
        "4.3s",
        "9.9s",
        "9.9s",
        "10.0s",
        "10s",
        "42s",
        "59s",
        "1m 00s",
        "1m 04s",
        "59m 59s",
        "1h 00m",
        "1h 02m",
        "23h 59m",
        "-0.5s",
        "-0.0s",
        "NaNh NaNm",
        "Infinityh NaNm",
    ];
    assert_eq!(written, expected);
}

#[test]
fn a_token_count_reads_in_units_thousands_or_millions() {
    let counts = [
        0.0,
        0.4,
        940.0,
        999.4,
        999.6,
        1000.0,
        1050.0,
        1150.0,
        4250.0,
        9949.0,
        9950.0,
        10_000.0,
        42_400.0,
        42_500.0,
        999_499.0,
        999_500.0,
        1_000_000.0,
        1_250_000.0,
        1_050_000.0,
        123_456_789.0,
        -5.0,
        f64::NAN,
    ];
    let written: Vec<String> = counts.iter().map(|count| format_tokens(*count)).collect();
    let expected = [
        "0", "0", "940", "999", "1000", "1.0k", "1.1k", "1.1k", "4.3k", "9.9k", "9.9k", "10k",
        "42k", "43k", "999k", "1000k", "1.0M", "1.3M", "1.1M", "123.5M", "-5", "NaNM",
    ];
    assert_eq!(written, expected);
}
