use crate::components::lib::agent_run::{CallStatus, PlanStep, StepStatus, Timespan, ToolCall};

use super::data::{Tool, ToolId, ToolTask, tool_of};

/// A first run as a short film of five moments. A moment starts or ends a
/// step of the plan or a call to a tool; what is on screen is worked out
/// from how many moments have passed and when.
#[derive(Clone, Default, PartialEq)]
pub struct Run {
    /// The tools the run works with: the first two that are connected.
    pub tools: Vec<ToolId>,
    pub started_at: f64,
    /// How many moments the run has been through.
    pub tick: usize,
    /// When each moment happened.
    pub stamps: Vec<f64>,
}

const RUN_TICKS: usize = 5;

/// The wait before each moment, the first one included.
pub const TICK_DELAYS_MS: [u64; RUN_TICKS] = [700, 1100, 1500, 1400, 1600];

const fn sum_of(values: &[u64]) -> u64 {
    let mut total = 0;
    let mut index = 0;
    while index < values.len() {
        total += values[index];
        index += 1;
    }
    total
}

pub const RUN_MS: u64 = sum_of(&TICK_DELAYS_MS);

/// The moment something starts at and the moment it ends at.
struct Span {
    from: usize,
    to: usize,
}

const PLAN_SPANS: [Span; 3] = [
    Span { from: 1, to: 2 },
    Span { from: 2, to: 4 },
    Span { from: 4, to: 5 },
];

const CALL_SPANS: [Span; 2] = [Span { from: 2, to: 3 }, Span { from: 3, to: 4 }];

pub fn new_run(tools: Vec<ToolId>, now: f64) -> Run {
    Run {
        tools,
        started_at: now,
        tick: 0,
        stamps: Vec::new(),
    }
}

pub fn is_run_done(run: &Run) -> bool {
    run.tick >= RUN_TICKS
}

pub fn ticked_run(run: &Run, now: f64) -> Run {
    if is_run_done(run) {
        return run.clone();
    }
    let mut next = run.clone();
    next.tick += 1;
    next.stamps.push(now);
    next
}

fn has_reached(run: &Run, moment: usize) -> bool {
    run.tick >= moment
}

fn step_status_of(run: &Run, span: &Span) -> StepStatus {
    if has_reached(run, span.to) {
        return StepStatus::Done;
    }
    if has_reached(run, span.from) {
        return StepStatus::Running;
    }
    StepStatus::Upcoming
}

fn call_status_of(run: &Run, span: &Span) -> CallStatus {
    if has_reached(run, span.to) {
        return CallStatus::Done;
    }
    if has_reached(run, span.from) {
        return CallStatus::Running;
    }
    CallStatus::Queued
}

/// The time of a moment. Moments are counted from one, their times are
/// kept from zero. A moment not reached yet has no time.
fn stamp_of(run: &Run, moment: usize) -> Option<f64> {
    let index = moment.checked_sub(1)?;
    run.stamps.get(index).copied()
}

#[derive(Clone, Copy, PartialEq)]
pub struct RunTask {
    pub tool: &'static Tool,
    pub task: &'static ToolTask,
}

/// Two things to do: one in each of two tools, or two in the same one when
/// it is the only one.
pub fn tasks_of(tools: &[ToolId]) -> Vec<RunTask> {
    let Some(&first_id) = tools.first() else {
        return Vec::new();
    };
    let first = tool_of(first_id);
    let Some(&second_id) = tools.get(1) else {
        return vec![
            RunTask {
                tool: first,
                task: &first.tasks[0],
            },
            RunTask {
                tool: first,
                task: &first.tasks[1],
            },
        ];
    };
    let second = tool_of(second_id);
    vec![
        RunTask {
            tool: first,
            task: &first.tasks[0],
        },
        RunTask {
            tool: second,
            task: &second.tasks[0],
        },
    ]
}

fn name_of(id: &ToolId) -> &'static str {
    let tool = tool_of(id);
    tool.name
}

/// Linear and GitHub, or Linear when both tasks are in it.
fn tool_names_of(tools: &[ToolId]) -> String {
    let names: Vec<&str> = tools.iter().map(name_of).collect();
    names.join(" and ")
}

fn plan_titles_of(run: &Run) -> [String; 3] {
    let names = tool_names_of(&run.tools);
    [
        String::from("Read the job"),
        format!("Gather from {names}"),
        String::from("Write the summary"),
    ]
}

pub fn plan_of(run: &Run) -> Vec<PlanStep> {
    let titles = plan_titles_of(run);
    let pairs = PLAN_SPANS.iter().zip(titles);
    let steps = pairs.map(|(span, title)| PlanStep {
        title,
        status: step_status_of(run, span),
        started_at: stamp_of(run, span.from),
        ended_at: stamp_of(run, span.to),
        ..PlanStep::default()
    });
    steps.collect()
}

pub fn calls_of(run: &Run) -> Vec<ToolCall> {
    let tasks = tasks_of(&run.tools);
    let pairs = tasks.iter().zip(CALL_SPANS.iter());
    let calls = pairs.map(|(entry, span)| ToolCall {
        label: entry.task.label.to_string(),
        status: call_status_of(run, span),
        started_at: stamp_of(run, span.from),
        ended_at: stamp_of(run, span.to),
        ..ToolCall::default()
    });
    calls.collect()
}

fn finding_line_of(entry: &RunTask) -> String {
    format!("{}.", entry.task.finding)
}

/// What the agent hands back: where it looked, then what it found there.
pub fn result_of(run: &Run) -> String {
    let tasks = tasks_of(&run.tools);
    let names = tool_names_of(&run.tools);
    let mut sentences = vec![format!("Looked at {names}.")];
    sentences.extend(tasks.iter().map(finding_line_of));
    sentences.join(" ")
}

/// The run from its start to its last moment, for the clock that times it.
pub fn run_times_of(run: &Run) -> Timespan {
    Timespan {
        started_at: Some(run.started_at),
        ended_at: stamp_of(run, RUN_TICKS),
    }
}
