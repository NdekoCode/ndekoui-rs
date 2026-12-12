use std::f64::consts::PI;

use leptos::html::Div;
use leptos::prelude::*;
use ndekoui_leptos::icons::{ChevronDownIcon, CircleIcon};
use ndekoui_leptos::motion::use_presence;
use ndekoui_leptos::{cn, use_id, use_prefers_reduced_motion};

use crate::components::core::motion_number::MotionNumber;
use crate::components::hooks::use_kept_height::use_kept_height;
use crate::components::hooks::use_session::{SessionConfig, SessionStep, StepBy, use_session};
use crate::components::lib::agent_run::RunAgent;
use crate::components::lib::demonstration::{pressed_quiet_of, spoken_unless};
use crate::components::lib::motion_presets::row_presence_of;
use crate::components::ui::chat_motion::{Fold, Swap};
use crate::components::ui::drawn_check::{DrawnCheck, DrawnCheckEntrance, DrawnCheckTone};
use crate::components::ui::live_duration::ClockGate;
use crate::components::ui::live_region::LiveRegion;
use crate::components::ui::replay_button::ReplayButton;

use super::parts::agent_tile::{AgentTile, AgentTileSize};
use super::parts::crew::researcher;
use super::parts::use_open_state::use_open_state;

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

fn step_in(steps: &[ChecklistStep], id: &str) -> Option<ChecklistStep> {
    let step = steps.iter().find(|step| step.id == id);
    step.cloned()
}

fn step_ids_of(steps: &[ChecklistStep]) -> Vec<&'static str> {
    let ids = steps.iter().map(|step| step.id);
    ids.collect()
}

fn bounded_of(share: f64) -> f64 {
    let floored = share.max(0.0);
    floored.min(1.0)
}

/// A ring that fills with `share`, from 0 to 1.
#[component]
fn Ring(
    size: f64,
    stroke: f64,
    #[prop(into)] share: Signal<f64>,
    #[prop(into)] fill_class: Signal<String>,
) -> impl IntoView {
    let radius = (size - stroke) / 2.0;
    let center = size / 2.0;
    let circumference = circumference_of(size, stroke);
    let dash_offset = move || {
        let bounded = bounded_of(share.get());
        circumference * (1.0 - bounded)
    };
    let view_box = format!("0 0 {size} {size}");
    let fill = move || {
        let fill_class = fill_class.get();
        cn(&[
            "transition-[stroke-dashoffset,stroke] duration-500 ease-(--ease-out-strong) motion-reduce:transition-none",
            &fill_class,
        ])
    };
    view! {
        <svg aria-hidden="true" width=size height=size viewBox=view_box class="-rotate-90">
            <circle
                cx=center
                cy=center
                r=radius
                fill="none"
                stroke-width=stroke
                class="stroke-foreground/10"
            ></circle>
            <circle
                cx=center
                cy=center
                r=radius
                fill="none"
                stroke-width=stroke
                stroke-linecap="round"
                stroke-dasharray=circumference
                stroke-dashoffset=dash_offset
                class=fill
            ></circle>
        </svg>
    }
}

/// The glyph of a step: a circle, a filling ring, then a drawn check.
#[component]
fn StepGlyph(step: Signal<ChecklistStep>) -> impl IntoView {
    let status = Memo::new(move |_| step.with(|step| step.status));
    let share = Signal::derive(move || step.with(|step| progress_of(step) / 100.0));
    move || match status.get() {
        ChecklistStepStatus::Pending => {
            view! { <CircleIcon class="text-muted-foreground/60 size-4" /> }.into_any()
        }
        ChecklistStepStatus::Running => view! {
            <Ring
                size=STEP_RING_SIZE
                stroke=STEP_RING_STROKE
                share=share
                fill_class="stroke-primary".to_string()
            />
        }
        .into_any(),
        ChecklistStepStatus::Done => view! {
            <DrawnCheck tone=DrawnCheckTone::Success entrance=DrawnCheckEntrance::Draw />
        }
        .into_any(),
    }
}

/// The mark of a step, which swaps when its state moves.
#[component]
fn StepMark(step: Signal<ChecklistStep>) -> impl IntoView {
    let swap_key = Signal::derive(move || step.with(|step| step.status.name().to_string()));
    let word = move || step.with(|step| step.status.word());
    view! {
        <span class="inline-flex size-5 shrink-0 items-center justify-center">
            <Swap swap_key=swap_key class="size-5 justify-center">
                <StepGlyph step=step />
            </Swap>
            <span class="sr-only">{word}</span>
        </span>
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
fn StepRow(step: Signal<ChecklistStep>) -> impl IntoView {
    let should_reduce_motion = use_prefers_reduced_motion();
    let row_presence = Signal::derive(move || row_presence_of(should_reduce_motion.get()));
    let is_running =
        Signal::derive(move || step.with(|step| step.status == ChecklistStepStatus::Running));
    let shows_detail = Signal::derive(move || step.with(shows_detail_of));
    let percent = Signal::derive(move || step.with(|step| progress_of(step).round()));
    let detail_presence = use_presence(shows_detail, row_presence);
    let percent_presence = use_presence(is_running, row_presence);
    let data_status = move || step.with(|step| step.status.name());
    let title = move || step.with(|step| step.title);
    let detail = move || step.with(|step| step.detail.unwrap_or_default());
    let title_class = move || {
        let tone = step.with(|step| title_tone_of(step.status));
        cn(&[
            "block truncate text-[13px] leading-5 transition-colors duration-300 ease-(--ease-out-strong)",
            tone,
        ])
    };
    let strike_class = move || {
        let strike = step.with(|step| strike_of(step.status));
        cn(&[
            "bg-muted-foreground/70 absolute inset-x-0 top-2.5 h-px origin-left transition-[scale] duration-300 ease-(--ease-out-strong) motion-reduce:transition-none",
            strike,
        ])
    };
    view! {
        <li data-status=data_status class="flex items-start gap-3 py-1.5">
            <StepMark step=step />
            <span class="min-w-0 flex-1">
                <span class="relative inline-block max-w-full align-top">
                    <span class=title_class>{title}</span>
                    <span aria-hidden="true" class=strike_class></span>
                </span>
                <Show when=move || detail_presence.is_mounted()>
                    <span
                        class="text-muted-foreground block overflow-hidden text-xs leading-5"
                        style=move || detail_presence.style()
                        node_ref=detail_presence.node()
                    >
                        {detail}
                    </span>
                </Show>
            </span>
            <Show when=move || percent_presence.is_mounted()>
                <span
                    class="text-muted-foreground inline-flex shrink-0 text-xs leading-5"
                    style=move || percent_presence.style()
                    node_ref=percent_presence.node()
                >
                    <MotionNumber value=percent suffix="%" />
                </span>
            </Show>
        </li>
    }
}

/// A step the list no longer holds: a pending one with no title.
fn missing_step(id: &'static str) -> ChecklistStep {
    ChecklistStep {
        id,
        title: "",
        status: ChecklistStepStatus::Pending,
        progress: None,
        detail: None,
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
pub fn Agent11() -> impl IntoView {
    let config = SessionConfig::new(reducer, initial(), resting(), script(), LOOP_AFTER_MS);
    let session = use_session::<Div, _, _>(config);
    let state = session.state;
    let act = session.act;
    let pressed = session.pressed;
    let is_autoplaying = session.is_autoplaying;
    let is_finished = session.is_finished;
    let steps = Signal::derive(move || state.with(|state| state.steps.clone()));
    let is_open = Signal::derive(move || state.with(|state| state.is_open));
    let can_replay = Signal::derive(move || {
        let is_over = steps.with(|all| all.iter().all(is_done));
        let is_script_over = is_finished.get();
        let is_person_left = !is_autoplaying.get();
        let is_settled = is_script_over && is_person_left;
        is_over && is_settled
    });
    let spoken = Signal::derive(move || {
        let announcement = steps.with(|all| announcement_of(all));
        spoken_unless(is_autoplaying.get(), &announcement).to_string()
    });
    let is_toggle_pressed = Signal::derive(move || pressed.get() == Some("toggle"));
    let change_open = Callback::new(move |is_open: bool| act.run(ChecklistAction::Open(is_open)));
    use_kept_height(session.node_ref);
    view! {
        <div node_ref=session.node_ref class="flex min-h-[22rem] w-full max-w-[30rem] flex-col gap-2">
            <ClockGate is_active=session.is_in_view>
                <TaskChecklist
                    title=TITLE
                    agent=researcher()
                    steps=steps
                    is_open=is_open
                    on_open_change=change_open
                    is_toggle_pressed=is_toggle_pressed
                />
            </ClockGate>
            <div class="flex h-7 items-center justify-end">
                <ReplayButton is_shown=can_replay on_replay=session.restart />
            </div>
            <LiveRegion message=spoken />
        </div>
    }
}

/// An agent's checklist: a header with how many steps are done and a ring
/// that fills, over the steps, which fold away.
#[component]
fn TaskChecklist(
    #[prop(into)] title: String,
    agent: RunAgent,
    #[prop(into)] steps: Signal<Vec<ChecklistStep>>,
    /// When given, the parent owns the open state.
    #[prop(into, optional)]
    is_open: MaybeProp<bool>,
    #[prop(into, optional)] on_open_change: Option<Callback<bool>>,
    /// Shows the header held down, for a demonstration that presses it.
    #[prop(into, optional)]
    is_toggle_pressed: Signal<bool>,
    #[prop(into, optional)] class: MaybeProp<String>,
) -> impl IntoView {
    let list_id = use_id();
    let open_state = use_open_state(is_open, true, on_open_change);
    let is_open = open_state.is_open;
    let toggle = open_state.toggle;
    let done_count = Signal::derive(move || steps.with(|all| done_count_of(all)) as f64);
    let step_count = Signal::derive(move || steps.with(|all| all.len()) as f64);
    let share = Signal::derive(move || steps.with(|all| whole_share_of(all)));
    let ring_fill = Signal::derive(move || {
        let is_complete = steps.with(|all| is_complete_of(all));
        ring_fill_of(is_complete).to_string()
    });
    let label = format!("{}'s checklist: {title}", agent.name);
    let classes = move || {
        let caller_class = class.get();
        let caller_classes = caller_class.unwrap_or_default();
        cn(&[
            "bg-card hairline-ring ring-border rounded-xl p-2 shadow-[0_1px_2px_rgb(0_0_0/0.04)]",
            &caller_classes,
        ])
    };
    let button_class = move || {
        let pressed = pressed_quiet_of(is_toggle_pressed.get());
        cn(&[
            "hover:bg-foreground/[0.03] focus-visible:ring-ring/25 flex min-h-12 w-full cursor-pointer items-center gap-3 rounded-lg px-2 py-2 text-start transition-[background-color,scale] outline-none focus-visible:ring-[3px]",
            pressed,
        ])
    };
    let chevron_class = Signal::derive(move || {
        let turn = chevron_turn_of(is_open.get());
        cn(&[
            "text-muted-foreground size-4 shrink-0 transition-transform duration-200 ease-(--ease-out-strong)",
            turn,
        ])
    });

    let expanded = move || is_open.get().to_string();
    let controls = list_id.clone();
    let ids = Memo::new(move |_| steps.with(|all| step_ids_of(all)));
    let rows = move || {
        let rows = ids.get().into_iter().map(|id| {
            let step = Signal::derive(move || {
                let found = steps.with(|all| step_in(all, id));
                found.unwrap_or_else(|| missing_step(id))
            });
            view! { <StepRow step=step /> }
        });
        rows.collect_view()
    };
    view! {
        <section aria-label=label class=classes>
            <button
                type="button"
                aria-expanded=expanded
                aria-controls=controls
                on:click=move |_| toggle.run(())
                class=button_class
            >
                <AgentTile name=agent.name series=agent.series size=AgentTileSize::Lg />
                <span class="flex min-w-0 flex-1 flex-col">
                    <span class="truncate text-sm font-medium">{title}</span>
                    <span class="text-muted-foreground text-xs">
                        <MotionNumber value=done_count />
                        " of "
                        <MotionNumber value=step_count />
                        " done"
                    </span>
                </span>
                <Ring size=HEADER_RING_SIZE stroke=HEADER_RING_STROKE share=share fill_class=ring_fill />
                <ChevronDownIcon class=chevron_class />
            </button>
            <Fold open=is_open id=list_id>
                <ol aria-label="Steps" class="flex flex-col px-2 pt-1 pb-2">
                    {rows}
                </ol>
            </Fold>
        </section>
    }
}
