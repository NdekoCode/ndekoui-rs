use leptos::ev::MouseEvent;
use leptos::prelude::*;
use ndekoui_leptos::icons::ChevronDownIcon;
use ndekoui_leptos::{cn, use_id};

use crate::components::core::word_roll::WordRoll;
use crate::components::lib::agent_run::{
    AgentStatus, ApprovalDecision, PlanStep, RunAgent, RunSnapshot, RunStatus, StepStatus,
    Timespan, elapsed_of, format_duration,
};
use crate::components::lib::hatch::{HATCH_STRENGTH, hatch_of};
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::chat_motion::Fold;
use crate::components::ui::live_duration::LiveDuration;
use crate::components::ui::wash::Wash;

use super::agent_parts::{
    AgentTile, CostFigure, StatusDot, agent_status_word_of, agent_status_words,
};
use super::approval_block::ApprovalBlock;
use super::data::plan_seed_of;
use super::model::{is_agent_waiting, monitored_agent_of};
use super::panel::Panel;

const CHEVRON: &str = "transition-transform duration-200 ease-(--ease-out-strong)";

const SEGMENT: &str = "bg-foreground/10 relative h-1.5 min-w-0 flex-1 overflow-hidden rounded-full";

const FILL: &str =
    "origin-left scale-x-100 transition-[scale,background-color] ease-linear starting:scale-x-0";

const NO_TASK: &str = "Waiting for its turn";

/// What fills a segment of the time strip.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum FillKind {
    Waiting,
    Skipped,
    Fill,
}

/// The wash only says what is live: a run at rest has none.
fn wash_hue_of(status: RunStatus) -> Option<&'static str> {
    match status {
        RunStatus::Running => Some("var(--info)"),
        RunStatus::Waiting => Some("var(--warning)"),
        RunStatus::Done => Some("var(--success)"),
        _ => None,
    }
}

fn chevron_turn_of(is_open: bool) -> &'static str {
    if is_open {
        return "rotate-180";
    }
    "rotate-0"
}

fn is_owned_by(step: &PlanStep, agent: &RunAgent) -> bool {
    let owner_id = plan_seed_of(&step.id).owner_id;
    owner_id.value() == agent.id
}

/// The step the agent works on, else its first.
fn step_of_agent<'a>(run: &'a RunSnapshot, agent: &RunAgent) -> Option<&'a PlanStep> {
    let mut owned = run.plan.iter().filter(|step| is_owned_by(step, agent));
    let first = owned.clone().next();
    let live = owned.find(|step| step.status == StepStatus::Running);
    live.or(first)
}

fn step_line_of(run: &RunSnapshot, step: Option<&PlanStep>) -> String {
    let Some(step) = step else {
        return "No step of the plan is its own".to_string();
    };
    let position = run
        .plan
        .iter()
        .position(|candidate| candidate.id == step.id);
    let number = position.unwrap_or(0) + 1;
    let count = run.plan.len();
    format!("Step {number} of {count}: {}", step.title)
}

fn step_text_of(run: &RunSnapshot, agent: &RunAgent) -> String {
    if agent.task.is_none() {
        return "Nothing assigned yet".to_string();
    }
    let step = step_of_agent(run, agent);
    step_line_of(run, step)
}

fn task_of(agent: &RunAgent) -> String {
    let task = agent.task.as_deref();
    task.unwrap_or(NO_TASK).to_string()
}

fn done_text_of(timespan: Timespan) -> String {
    let ended_at = timespan.ended_at.unwrap_or(0.0);
    let elapsed = elapsed_of(timespan, ended_at);
    format_duration(elapsed)
}

fn agent_clock_of(status: AgentStatus, timespan: Signal<Timespan>) -> AnyView {
    if status == AgentStatus::Running {
        return view! {
            <LiveDuration item=timespan is_running=true class="text-muted-foreground text-xs" />
        }
        .into_any();
    }
    if status == AgentStatus::Done {
        let text = move || done_text_of(timespan.get());
        return view! { <span class="text-muted-foreground text-xs tabular-nums">{text}</span> }
            .into_any();
    }
    ().into_any()
}

fn fill_kind_of(status: StepStatus, is_waiting: bool) -> Option<FillKind> {
    if status == StepStatus::Upcoming {
        return None;
    }
    if is_waiting {
        return Some(FillKind::Waiting);
    }
    if status == StepStatus::Skipped {
        return Some(FillKind::Skipped);
    }
    Some(FillKind::Fill)
}

fn fill_tone_of(status: StepStatus) -> &'static str {
    match status {
        StepStatus::Running => "bg-primary/70",
        StepStatus::Done => "bg-primary",
        _ => "",
    }
}

fn fill_class_of(kind: FillKind, status: StepStatus) -> String {
    match kind {
        FillKind::Waiting => cn(&["absolute inset-0", "bg-warning/10"]),
        FillKind::Skipped => cn(&["absolute inset-0", "bg-foreground/15"]),
        FillKind::Fill => cn(&["absolute inset-0", FILL, fill_tone_of(status)]),
    }
}

/// A running segment fills over the time its step usually takes, in one
/// transition on the compositor.
fn fill_style_of(kind: FillKind, expected_ms: f64) -> String {
    match kind {
        FillKind::Waiting => {
            let hatch = hatch_of("var(--warning)", HATCH_STRENGTH);
            format!("background-image:{hatch}")
        }
        FillKind::Skipped => String::new(),
        FillKind::Fill => format!("transition-duration:{expected_ms}ms"),
    }
}

fn step_status_of(run: &RunSnapshot, id: &str) -> StepStatus {
    let step = run.plan.iter().find(|step| step.id == id);
    step.map(|step| step.status).unwrap_or_default()
}

fn step_ids_of(run: &RunSnapshot) -> Vec<String> {
    let ids = run.plan.iter().map(|step| step.id.clone());
    ids.collect()
}

#[component]
fn Segment(run: Signal<RunSnapshot>, id: String) -> impl IntoView {
    let seed = plan_seed_of(&id);
    let status = Memo::new(move |_| run.with(|run| step_status_of(run, &id)));
    let is_owner_waiting =
        Memo::new(move |_| run.with(|run| is_agent_waiting(run, seed.owner_id.value())));
    let kind = Memo::new(move |_| {
        let current = status.get();
        let is_running = current == StepStatus::Running;
        let is_waiting = is_owner_waiting.get() && is_running;
        fill_kind_of(current, is_waiting)
    });
    // Keyed by the kind in React: a new kind of fill comes in fresh, and a
    // fill that only changes tone keeps its transition.
    let fill = move || {
        kind.get().map(|kind| {
            let style = fill_style_of(kind, seed.expected_ms);
            let class = move || fill_class_of(kind, status.get());
            view! { <span style=style class=class></span> }
        })
    };
    let label = move || format!("{}, {}", seed.title, status.get().name());

    view! {
        <li class=SEGMENT>
            {fill}
            <span class="sr-only">{label}</span>
        </li>
    }
}

#[component]
fn TimeStrip(run: Signal<RunSnapshot>) -> impl IntoView {
    let step_ids = move || run.with(step_ids_of);
    let is_empty = move || run.with(|run| run.plan.is_empty());

    view! {
        <div class="flex flex-col gap-1.5">
            <ol aria-label="Steps of the plan" class="flex gap-1">
                <For each=step_ids key=|id| id.clone() let:id>
                    <Segment run=run id=id />
                </For>
                <Show when=is_empty>
                    <li class="bg-foreground/10 h-1.5 flex-1 rounded-full">
                        <span class="sr-only">"No plan yet"</span>
                    </li>
                </Show>
            </ol>
        </div>
    }
}

#[component]
fn MonitorBody(run: Signal<RunSnapshot>, agent: Signal<RunAgent>) -> impl IntoView {
    let name = Memo::new(move |_| agent.with(|agent| agent.name.clone()));
    let series = Memo::new(move |_| agent.with(|agent| agent.series));
    let status = Memo::new(move |_| agent.with(|agent| agent.status));
    let task = Memo::new(move |_| agent.with(task_of));
    let timespan = Signal::derive(move || agent.with(RunAgent::timespan));
    let cost = Signal::derive(move || agent.with(|agent| agent.cost_usd.unwrap_or(0.0)));
    let model = move || agent.with(|agent| agent.model.clone());
    let word = Signal::derive(move || agent_status_word_of(status.get()).to_string());
    let step_text = move || run.with(|run| agent.with(|agent| step_text_of(run, agent)));
    let clock = move || agent_clock_of(status.get(), timespan);
    // Keyed by the task in React: a new task fades in.
    let task_line = move || {
        let text = task.get();
        view! {
            <p class="min-h-5 text-[13px] leading-5 font-medium transition-opacity duration-300 starting:opacity-0">
                {text}
            </p>
        }
    };
    let spent_by = move || format!("Spent by {}", name.get());

    view! {
        <div class="flex flex-col gap-4">
            <div class="flex items-center gap-2.5">
                <AgentTile name=name series=series />
                <div class="flex min-w-0 flex-1 flex-col leading-tight">
                    <span class="truncate text-[13px] font-medium">{move || name.get()}</span>
                    <span class="text-muted-foreground truncate text-xs">{model}</span>
                </div>
                <span class="flex shrink-0 items-center gap-1.5 text-xs">
                    <StatusDot status=status />
                    <WordRoll text=word labels=agent_status_words() />
                </span>
            </div>
            <div class="bg-foreground/[0.04] flex flex-col gap-1.5 rounded-lg p-3">
                {task_line}
                <div class="text-muted-foreground flex items-center justify-between gap-3 text-xs">
                    <span class="min-w-0 truncate">{step_text}</span>
                    <span class="w-10 shrink-0 text-end">{clock}</span>
                </div>
            </div>
            <TimeStrip run=run />
            <div class="flex items-end justify-between gap-3">
                <div class="flex min-w-0 flex-col gap-0.5">
                    <span class="text-muted-foreground text-xs">{spent_by}</span>
                    <CostFigure usd=cost class="text-2xl leading-8 font-semibold" />
                </div>
            </div>
        </div>
    }
}

/// The agent the page follows, what it does now, the steps of the plan in
/// time, and the request that waits on a person.
#[component]
pub fn Monitor(
    #[prop(into)] run: Signal<RunSnapshot>,
    #[prop(into)] focus_agent_id: Signal<Option<String>>,
    #[prop(into)] pressed: Signal<Option<&'static str>>,
    on_decide: Callback<ApprovalDecision>,
    class: &'static str,
) -> impl IntoView {
    let is_folded = RwSignal::new(false);
    let body_id = use_id();
    let controls = body_id.clone();
    let agent = Memo::new(move |_| {
        let focus = focus_agent_id.get();
        run.with(|run| monitored_agent_of(run, focus.as_deref()).cloned())
    });
    let has_agent = move || agent.with(Option::is_some);
    let shown_agent = Signal::derive(move || agent.get().unwrap_or_default());
    let status = Memo::new(move |_| run.with(|run| run.status));
    let hue = Signal::derive(move || {
        let hue = wash_hue_of(status.get());
        hue.unwrap_or("var(--info)").to_string()
    });
    let is_wash_shown = Signal::derive(move || wash_hue_of(status.get()).is_some());
    let is_open = Signal::derive(move || !is_folded.get());
    let aria_expanded = move || is_open.get().to_string();
    let chevron_class = move || cn(&[CHEVRON, chevron_turn_of(is_open.get())]);
    let toggle = move |_: MouseEvent| is_folded.update(|folded| *folded = !*folded);
    let wash = move || view! { <Wash color=hue is_shown=is_wash_shown /> };
    let meta = move || {
        view! {
            <Button
                r#type="button"
                variant=ButtonVariant::Ghost
                size=ButtonSize::IconSm
                attr:aria-expanded=aria_expanded
                attr:aria-controls=controls.clone()
                attr:aria-label="Fold the monitor"
                on_click=toggle
                class="text-muted-foreground -me-1"
            >
                <ChevronDownIcon class=Signal::derive(chevron_class) />
            </Button>
        }
    };

    view! {
        <Panel panel="monitor" title="Monitor" class=class wash=wash meta=meta>
            <Fold open=is_open id=body_id>
                <Show when=has_agent>
                    <MonitorBody run=run agent=shown_agent />
                </Show>
            </Fold>
            <ApprovalBlock run=run pressed=pressed on_decide=on_decide />
        </Panel>
    }
}
