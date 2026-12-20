use std::f64::consts::PI;

use dioxus::prelude::*;
use ndekoui_dioxus::icons::{ChevronDownIcon, CircleIcon};
use ndekoui_dioxus::motion::use_presence;
use ndekoui_dioxus::{cn, use_id, use_prefers_reduced_motion};

use crate::components::motion_number::MotionNumber;
use crate::components::use_kept_height::use_kept_height;
use crate::components::use_session::{SessionConfig, SessionStep, StepBy, use_session};
use crate::components::agent_run::RunAgent;
use crate::components::demonstration::{pressed_quiet_of, spoken_unless};
use crate::components::motion_presets::row_presence_of;
use crate::components::chat_motion::{Fold, Swap};
use crate::components::drawn_check::{DrawnCheck, DrawnCheckEntrance, DrawnCheckTone};
use crate::components::live_duration::ClockGate;
use crate::components::live_region::LiveRegion;
use crate::components::replay_button::ReplayButton;

use self::parts::agent_tile::{AgentTile, AgentTileSize};
use self::parts::crew::researcher;
use self::parts::use_open_state::use_open_state;

const HEADER_RING_SIZE: f64 = 28.0;

const HEADER_RING_STROKE: f64 = 3.0;

const STEP_RING_SIZE: f64 = 18.0;

const STEP_RING_STROKE: f64 = 2.5;

const TITLE: &str = "Prepare the Q3 vendor review";

const PROGRESS_STOPS: [f64; 3] = [22.0, 58.0, 86.0];

const LOOP_AFTER_MS: f64 = 3000.0;

/// Where a step of the checklist stands.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ChecklistStepStatus {
    Pending,
    Running,
    Done,
}

impl ChecklistStepStatus {
    const fn name(self) -> &'static str {
        match self {
            Self::Pending => "pending",
            Self::Running => "running",
            Self::Done => "done",
        }
    }

    const fn word(self) -> &'static str {
        match self {
            Self::Pending => "Not started",
            Self::Running => "Running",
            Self::Done => "Done",
        }
    }
}

/// A step of an agent's checklist.
#[derive(Clone, Debug, PartialEq)]
pub struct ChecklistStep {
    pub id: &'static str,
    pub title: &'static str,
    pub status: ChecklistStepStatus,
    /// How far the running step is, from 0 to 100.
    pub progress: Option<f64>,
    pub detail: Option<&'static str>,
}

/// A step as the script writes it.
struct StepSpec {
    id: &'static str,
    title: &'static str,
    detail: &'static str,
}

const SPECS: [StepSpec; 5] = [
    StepSpec {
        id: "collect",
        title: "Collect the Q3 invoices",
        detail: "Reading 117 invoice lines",
    },
    StepSpec {
        id: "match",
        title: "Match each line to the price list",
        detail: "Comparing 42 products",
    },
    StepSpec {
        id: "flag",
        title: "Flag the lines above the list price",
        detail: "Checking 9 suspect lines",
    },
    StepSpec {
        id: "draft",
        title: "Draft the credit request",
        detail: "Writing to Brightmoor accounts",
    },
    StepSpec {
        id: "send",
        title: "Send the summary to finance",
        detail: "Preparing one email",
    },
];

fn circumference_of(size: f64, stroke: f64) -> f64 {
    let radius = (size - stroke) / 2.0;
    2.0 * PI * radius
}

fn is_done(step: &ChecklistStep) -> bool {
    step.status == ChecklistStepStatus::Done
}

fn progress_of(step: &ChecklistStep) -> f64 {
    step.progress.unwrap_or(0.0)
}

fn done_count_of(steps: &[ChecklistStep]) -> usize {
    let done = steps.iter().filter(|step| is_done(step));
    done.count()
}

fn whole_share_of(steps: &[ChecklistStep]) -> f64 {
    if steps.is_empty() {
        return 0.0;
    }
    let mut total = 0.0;
    for step in steps {
        if is_done(step) {
            total += 100.0;
        }
        if step.status == ChecklistStepStatus::Running {
            total += progress_of(step);
        }
    }
    let whole = steps.len() as f64 * 100.0;
    total / whole
}

fn is_complete_of(steps: &[ChecklistStep]) -> bool {
    let has_steps = !steps.is_empty();
    let done_count = done_count_of(steps);
    has_steps && done_count == steps.len()
}

const fn title_tone_of(status: ChecklistStepStatus) -> &'static str {
    match status {
        ChecklistStepStatus::Done => "text-muted-foreground",
        ChecklistStepStatus::Running => "text-foreground",
        ChecklistStepStatus::Pending => "text-foreground/70",
    }
}

fn strike_of(status: ChecklistStepStatus) -> &'static str {
    if status == ChecklistStepStatus::Done {
        return "scale-x-100";
    }
    "scale-x-0"
}

fn ring_fill_of(is_complete: bool) -> &'static str {
    if is_complete {
        return "stroke-success";
    }
    "stroke-primary"
}

fn chevron_turn_of(is_open: bool) -> &'static str {
    if is_open {
        return "rotate-180";
    }
    "rotate-0"
}

fn bounded_of(share: f64) -> f64 {
    let floored = share.max(0.0);
    floored.min(1.0)
}

/// A ring that fills with `share`, from 0 to 1.
#[component]
fn Ring(size: f64, stroke: f64, share: f64, #[props(into)] fill_class: String) -> Element {
    let radius = (size - stroke) / 2.0;
    let center = size / 2.0;
    let circumference = circumference_of(size, stroke);
    let bounded = bounded_of(share);
    let dash_offset = circumference * (1.0 - bounded);
    let view_box = format!("0 0 {size} {size}");
    let fill = cn(&[
        "transition-[stroke-dashoffset,stroke] duration-500 ease-(--ease-out-strong) motion-reduce:transition-none",
        &fill_class,
    ]);
    rsx! {
        svg {
            "aria-hidden": "true",
            width: "{size}",
            height: "{size}",
            "viewBox": view_box,
            class: "-rotate-90",
            circle {
                "cx": "{center}",
                "cy": "{center}",
                "r": "{radius}",
                "fill": "none",
                "stroke-width": "{stroke}",
                class: "stroke-foreground/10",
            }
            circle {
                "cx": "{center}",
                "cy": "{center}",
                "r": "{radius}",
                "fill": "none",
                "stroke-width": "{stroke}",
                "stroke-linecap": "round",
                "stroke-dasharray": "{circumference}",
                "stroke-dashoffset": "{dash_offset}",
                class: fill,
            }
        }
    }
}

/// The glyph of a step: a circle, a filling ring, then a drawn check.
#[component]
fn StepGlyph(step: ChecklistStep) -> Element {
    match step.status {
        ChecklistStepStatus::Pending => rsx! {
            CircleIcon { class: "text-muted-foreground/60 size-4" }
        },
        ChecklistStepStatus::Running => rsx! {
            Ring {
                size: STEP_RING_SIZE,
                stroke: STEP_RING_STROKE,
                share: progress_of(&step) / 100.0,
                fill_class: "stroke-primary",
            }
        },
        ChecklistStepStatus::Done => rsx! {
            DrawnCheck {
                tone: DrawnCheckTone::Success,
                entrance: DrawnCheckEntrance::Draw,
            }
        },
    }
}

/// The mark of a step, which swaps when its state moves.
#[component]
fn StepMark(step: ChecklistStep) -> Element {
    let word = step.status.word();
    rsx! {
        span { class: "inline-flex size-5 shrink-0 items-center justify-center",
            Swap { swap_key: step.status.name(), class: "size-5 justify-center",
                StepGlyph { step: step.clone() }
            }
            span { class: "sr-only", "{word}" }
        }
    }
}

fn shows_detail_of(step: &ChecklistStep) -> bool {
    let is_running = step.status == ChecklistStepStatus::Running;
    let has_detail = step.detail.is_some();
    is_running && has_detail
}

/// A step of the list: its mark, its title struck once done, its detail and
/// its percent while it runs.
#[component]
fn StepRow(step: ChecklistStep) -> Element {
    let should_reduce_motion = use_prefers_reduced_motion();
    let row_presence = row_presence_of(should_reduce_motion());
    let is_running = step.status == ChecklistStepStatus::Running;
    let shows_detail = shows_detail_of(&step);
    let percent = progress_of(&step).round();
    let detail_presence = use_presence(shows_detail, row_presence);
    let percent_presence = use_presence(is_running, row_presence);
    let detail = step.detail.unwrap_or_default();
    let title_class = cn(&[
        "block truncate text-[13px] leading-5 transition-colors duration-300 ease-(--ease-out-strong)",
        title_tone_of(step.status),
    ]);
    let strike_class = cn(&[
        "bg-muted-foreground/70 absolute inset-x-0 top-2.5 h-px origin-left transition-[scale] duration-300 ease-(--ease-out-strong) motion-reduce:transition-none",
        strike_of(step.status),
    ]);
    rsx! {
        li {
            "data-status": step.status.name(),
            class: "flex items-start gap-3 py-1.5",
            StepMark { step: step.clone() }
            span { class: "min-w-0 flex-1",
                span { class: "relative inline-block max-w-full align-top",
                    span { class: title_class, "{step.title}" }
                    span { "aria-hidden": "true", class: strike_class }
                }
                if detail_presence.is_mounted() {
                    span {
                        class: "text-muted-foreground block overflow-hidden text-xs leading-5",
                        style: detail_presence.style(),
                        "data-ndekoui-presence": detail_presence.mark(),
                        onmounted: move |event| detail_presence.on_mounted(event),
                        "{detail}"
                    }
                }
            }
            if percent_presence.is_mounted() {
                span {
                    class: "text-muted-foreground inline-flex shrink-0 text-xs leading-5",
                    style: percent_presence.style(),
                    "data-ndekoui-presence": percent_presence.mark(),
                    onmounted: move |event| percent_presence.on_mounted(event),
                    MotionNumber { value: percent, suffix: "%" }
                }
            }
        }
    }
}

/// The state of the demonstration: the steps, and whether the list is open.
#[derive(Clone, Debug, PartialEq)]
struct ChecklistState {
    steps: Vec<ChecklistStep>,
    is_open: bool,
}

#[derive(Clone, Debug, PartialEq)]
enum ChecklistAction {
    Start(&'static str),
    Progress(&'static str, f64),
    Finish(&'static str),
    Open(bool),
    Hold,
}

fn pending_step(spec: &StepSpec) -> ChecklistStep {
    ChecklistStep {
        id: spec.id,
        title: spec.title,
        status: ChecklistStepStatus::Pending,
        progress: None,
        detail: None,
    }
}

fn initial() -> ChecklistState {
    let steps = SPECS.iter().map(pending_step);
    ChecklistState {
        steps: steps.collect(),
        is_open: true,
    }
}

fn with_step(
    state: &ChecklistState,
    id: &str,
    change: impl Fn(&ChecklistStep) -> ChecklistStep,
) -> ChecklistState {
    let steps = state.steps.iter().map(|step| {
        if step.id == id {
            return change(step);
        }
        step.clone()
    });
    ChecklistState {
        steps: steps.collect(),
        is_open: state.is_open,
    }
}

fn detail_of(id: &str) -> Option<&'static str> {
    let spec = SPECS.iter().find(|candidate| candidate.id == id);
    spec.map(|spec| spec.detail)
}

fn reducer(state: &ChecklistState, action: &ChecklistAction) -> ChecklistState {
    match action {
        ChecklistAction::Start(id) => with_step(state, id, |step| ChecklistStep {
            status: ChecklistStepStatus::Running,
            progress: Some(0.0),
            detail: detail_of(step.id),
            ..step.clone()
        }),
        ChecklistAction::Progress(id, percent) => with_step(state, id, |step| ChecklistStep {
            progress: Some(*percent),
            ..step.clone()
        }),
        ChecklistAction::Finish(id) => with_step(state, id, |step| ChecklistStep {
            status: ChecklistStepStatus::Done,
            progress: Some(100.0),
            detail: None,
            ..step.clone()
        }),
        ChecklistAction::Open(is_open) => ChecklistState {
            is_open: *is_open,
            ..state.clone()
        },
        ChecklistAction::Hold => state.clone(),
    }
}

type ChecklistScriptStep = SessionStep<ChecklistState, ChecklistAction>;

fn script_of_step(id: &'static str) -> Vec<ChecklistScriptStep> {
    let mut steps = vec![SessionStep::new(500.0, ChecklistAction::Start(id))];
    for percent in PROGRESS_STOPS {
        let progress = ChecklistAction::Progress(id, percent);
        steps.push(SessionStep::new(500.0, progress));
    }
    steps.push(SessionStep::new(450.0, ChecklistAction::Finish(id)));
    steps
}

fn script() -> Vec<ChecklistScriptStep> {
    let mut steps = Vec::new();
    for spec in &SPECS {
        let of_step = script_of_step(spec.id);
        steps.extend(of_step);
    }
    let close = SessionStep::new(1400.0, ChecklistAction::Open(false))
        .by(StepBy::Demo)
        .press("toggle");
    steps.push(close);
    steps.push(SessionStep::new(2600.0, ChecklistAction::Hold));
    steps
}

fn resting_step_of(index: usize, spec: &StepSpec) -> ChecklistStep {
    let pending = pending_step(spec);
    if index < 3 {
        return ChecklistStep {
            status: ChecklistStepStatus::Done,
            progress: Some(100.0),
            ..pending
        };
    }
    if index == 3 {
        return ChecklistStep {
            status: ChecklistStepStatus::Running,
            progress: Some(58.0),
            detail: Some(spec.detail),
            ..pending
        };
    }
    pending
}

fn resting() -> ChecklistState {
    let steps = SPECS
        .iter()
        .enumerate()
        .map(|(index, spec)| resting_step_of(index, spec));
    ChecklistState {
        steps: steps.collect(),
        is_open: true,
    }
}

fn announcement_of(steps: &[ChecklistStep]) -> String {
    let running = steps
        .iter()
        .position(|step| step.status == ChecklistStepStatus::Running);
    if let Some(index) = running {
        let position = index + 1;
        let title = steps[index].title;
        return format!("Step {position} of {}: {title}", steps.len());
    }
    let done_count = done_count_of(steps);
    if done_count == steps.len() {
        return "The checklist is done".to_string();
    }
    String::new()
}

/// An agent works through a five-step checklist: each step runs with its
/// percent, is struck once done, and the list folds away at the end.
#[component]
pub fn Agent11() -> Element {
    let session = use_session(SessionConfig::new(
        reducer,
        initial(),
        resting(),
        script(),
        LOOP_AFTER_MS,
    ));
    let state = session.state();
    let is_autoplaying = session.is_autoplaying();
    let is_over = state.steps.iter().all(is_done);
    let is_script_over = session.is_finished();
    let is_person_left = !is_autoplaying;
    let is_settled = is_script_over && is_person_left;
    let can_replay = is_over && is_settled;
    let announcement = announcement_of(&state.steps);
    let spoken = spoken_unless(is_autoplaying, &announcement).to_string();
    let is_toggle_pressed = session.pressed() == Some("toggle");
    let kept = use_kept_height();
    rsx! {
        div {
            "data-ndekoui-autoplay": session.mark(),
            "data-ndekoui-kept-height": kept.mark(),
            onmounted: move |event| {
                session.on_mounted(event.clone());
                kept.on_mounted(event);
            },
            class: "flex min-h-[22rem] w-full max-w-[30rem] flex-col gap-2",
            ClockGate { is_active: session.is_in_view(),
                TaskChecklist {
                    title: TITLE,
                    agent: researcher(),
                    steps: state.steps,
                    is_open: state.is_open,
                    on_open_change: move |is_open: bool| session.act(ChecklistAction::Open(is_open)),
                    is_toggle_pressed,
                }
            }
            div { class: "flex h-7 items-center justify-end",
                ReplayButton {
                    is_shown: can_replay,
                    on_replay: move |_| session.restart(),
                }
            }
            LiveRegion { message: spoken }
        }
    }
}

/// An agent's checklist: a header with how many steps are done and a ring
/// that fills, over the steps, which fold away.
#[component]
fn TaskChecklist(
    #[props(into)] title: String,
    agent: RunAgent,
    steps: Vec<ChecklistStep>,
    /// When given, the parent owns the open state.
    is_open: Option<bool>,
    on_open_change: Option<EventHandler<bool>>,
    /// Shows the header held down, for a demonstration that presses it.
    #[props(default)]
    is_toggle_pressed: bool,
    #[props(into)] class: Option<String>,
) -> Element {
    let list_id = use_id();
    let open_state = use_open_state(is_open, true, on_open_change);
    let is_open = open_state.is_open;
    let done_count = done_count_of(&steps) as f64;
    let step_count = steps.len() as f64;
    let share = whole_share_of(&steps);
    let is_complete = is_complete_of(&steps);
    let ring_fill = ring_fill_of(is_complete);
    let label = format!("{}'s checklist: {title}", agent.name);
    let caller_classes = class.unwrap_or_default();
    let classes = cn(&[
        "bg-card hairline-ring ring-border rounded-xl p-2 shadow-[0_1px_2px_rgb(0_0_0/0.04)]",
        &caller_classes,
    ]);
    let button_class = cn(&[
        "hover:bg-foreground/[0.03] focus-visible:ring-ring/25 flex min-h-12 w-full cursor-pointer items-center gap-3 rounded-lg px-2 py-2 text-start transition-[background-color,scale] outline-none focus-visible:ring-[3px]",
        pressed_quiet_of(is_toggle_pressed),
    ]);
    let chevron_class = cn(&[
        "text-muted-foreground size-4 shrink-0 transition-transform duration-200 ease-(--ease-out-strong)",
        chevron_turn_of(is_open),
    ]);
    rsx! {
        section { "aria-label": label, class: classes,
            button {
                r#type: "button",
                "aria-expanded": "{is_open}",
                "aria-controls": "{list_id}",
                onclick: move |_| open_state.toggle(),
                class: button_class,
                AgentTile {
                    name: agent.name.clone(),
                    series: agent.series,
                    size: AgentTileSize::Lg,
                }
                span { class: "flex min-w-0 flex-1 flex-col",
                    span { class: "truncate text-sm font-medium", "{title}" }
                    span { class: "text-muted-foreground text-xs",
                        MotionNumber { value: done_count }
                        " of "
                        MotionNumber { value: step_count }
                        " done"
                    }
                }
                Ring {
                    size: HEADER_RING_SIZE,
                    stroke: HEADER_RING_STROKE,
                    share,
                    fill_class: ring_fill,
                }
                ChevronDownIcon { class: chevron_class }
            }
            Fold { open: is_open, id: list_id.clone(),
                ol {
                    "aria-label": "Steps",
                    class: "flex flex-col px-2 pt-1 pb-2",
                    for step in steps {
                        StepRow { key: "{step.id}", step }
                    }
                }
            }
        }
    }
}

/// The parts this component shares with others of its category.
pub mod parts;
