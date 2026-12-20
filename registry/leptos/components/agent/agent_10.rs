use leptos::html::Div;
use leptos::prelude::*;
use ndekoui_leptos::cn;
use ndekoui_leptos::motion::{
    CubicBezier, PresenceMotion, PresenceRow, Target, Transition, use_row_presence, use_swap,
};
use ndekoui_leptos::use_prefers_reduced_motion;

use crate::components::core::motion_number::MotionNumber;
use crate::components::core::word_roll::{WordRoll, WordRollWord};
use crate::components::hooks::use_kept_height::use_kept_height;
use crate::components::hooks::use_session::{SessionConfig, use_session};
use crate::components::lib::agent_run::{
    AgentStatus as AgentState, RunAgent, RunAgentPatch, RunEvent, RunSnapshot,
};
use crate::components::lib::demonstration::spoken_unless;
use crate::components::lib::motion_presets::EASE_OUT_STRONG;
use crate::components::lib::run_session::{
    RunBatch, RunStep, apply_batch_at, batch, reduce_batch, resting_of,
};
use crate::components::ui::live_duration::ClockGate;
use crate::components::ui::live_region::LiveRegion;
use crate::components::ui::replay_button::ReplayButton;

use super::parts::agent_status::{AGENT_STATES, AgentStatus, pulsing_ids_of, status_word_of};
use super::parts::agent_tile::AgentTile;
use super::parts::crew::{coder, planner, researcher, reviewer, writer};
use super::parts::use_agent_announcement::use_agent_announcement;

const LOOP_AFTER_MS: f64 = 3200.0;

const EASE_OUT: CubicBezier = CubicBezier::new(0.0, 0.0, 0.58, 1.0);

const TASK_SWAP_TRANSITION: Transition = Transition::tween(0.2, EASE_OUT_STRONG);

const TASK_SWAP: PresenceMotion = PresenceMotion {
    initial: Target {
        opacity: Some(0.0),
        y: Some(4.0),
        blur: Some(2.0),
        ..Target::NONE
    },
    animate: Target {
        opacity: Some(1.0),
        y: Some(0.0),
        blur: Some(0.0),
        ..Target::NONE
    },
    exit: Target {
        opacity: Some(0.0),
        y: Some(-4.0),
        blur: Some(2.0),
        ..Target::NONE
    },
    transition: TASK_SWAP_TRANSITION,
    delay: 0.0,
    exit_transition: TASK_SWAP_TRANSITION,
    exit_delay: 0.0,
};

const TASK_FADE_TRANSITION: Transition = Transition::tween(0.15, EASE_OUT);

const TASK_FADE: PresenceMotion = PresenceMotion {
    initial: Target {
        opacity: Some(0.0),
        ..Target::NONE
    },
    animate: Target {
        opacity: Some(1.0),
        ..Target::NONE
    },
    exit: Target {
        opacity: Some(0.0),
        ..Target::NONE
    },
    transition: TASK_FADE_TRANSITION,
    delay: 0.0,
    exit_transition: TASK_FADE_TRANSITION,
    exit_delay: 0.0,
};

/// The states the summary counts, each with its words.
const SUMMARY_PARTS: [(AgentState, &[&str]); 3] = [
    (AgentState::Running, &["running"]),
    (AgentState::Waiting, &["waiting", "on", "you"]),
    (AgentState::Failed, &["failed"]),
];

fn task_motion_of(should_reduce_motion: bool) -> PresenceMotion {
    if should_reduce_motion {
        return TASK_FADE;
    }
    TASK_SWAP
}

fn count_with_status(agents: &[RunAgent], status: AgentState) -> usize {
    let matching = agents.iter().filter(|agent| agent.status == status);
    matching.count()
}

/// A counted part of the summary: the state, how many agents are in it and
/// its words.
struct SummaryPart {
    status: AgentState,
    count: usize,
    words: &'static [&'static str],
}

fn summary_parts_of(agents: &[RunAgent]) -> Vec<SummaryPart> {
    let mut parts = Vec::new();
    for (status, words) in SUMMARY_PARTS {
        let count = count_with_status(agents, status);
        if count > 0 {
            parts.push(SummaryPart {
                status,
                count,
                words,
            });
        }
    }
    parts
}

fn with_trailing_comma(words: &[&str]) -> Vec<WordRollWord> {
    let last = words.len().saturating_sub(1);
    let mut marked = Vec::new();
    for (index, word) in words.iter().enumerate() {
        if index == last {
            let with_comma = format!("{word},");
            marked.push(WordRollWord::from(with_comma));
            continue;
        }
        marked.push(WordRollWord::from(*word));
    }
    marked
}

fn settled_words_of(agents: &[RunAgent]) -> Vec<WordRollWord> {
    let done_count = count_with_status(agents, AgentState::Done);
    let is_all_done = done_count == agents.len();
    if is_all_done {
        return vec!["All".into(), "done".into()];
    }
    vec!["All".into(), "idle".into()]
}

fn count_word_of(agents: Signal<Vec<RunAgent>>, part: &SummaryPart) -> WordRollWord {
    let status = part.status;
    let key = format!("{}-count", status.name());
    let text = part.count.to_string();
    let value = Signal::derive(move || {
        let count = agents.with(|all| count_with_status(all, status));
        count as f64
    });
    WordRollWord::node(key, text, move || view! { <MotionNumber value=value /> })
}

fn summary_words_of(agents: Signal<Vec<RunAgent>>) -> Vec<WordRollWord> {
    let parts = agents.with(|all| summary_parts_of(all));
    if parts.is_empty() {
        return agents.with(|all| settled_words_of(all));
    }
    let mut words = Vec::new();
    let last_index = parts.len() - 1;
    for (index, part) in parts.iter().enumerate() {
        let count_word = count_word_of(agents, part);
        words.push(count_word);
        let is_last = index == last_index;
        if is_last {
            let plain = part.words.iter().map(|word| WordRollWord::from(*word));
            words.extend(plain);
            continue;
        }
        let with_comma = with_trailing_comma(part.words);
        words.extend(with_comma);
    }
    words
}

fn status_in(agents: &[RunAgent], id: &str) -> AgentState {
    let agent = agents.iter().find(|agent| agent.id == id);
    let Some(agent) = agent else {
        return AgentState::Idle;
    };
    agent.status
}

fn task_in(agents: &[RunAgent], id: &str) -> String {
    let agent = agents.iter().find(|agent| agent.id == id);
    let task = agent.and_then(|agent| agent.task.clone());
    task.unwrap_or_default()
}

fn update(after: f64, id: &str, status: AgentState, task: &str) -> RunStep {
    let patch = RunAgentPatch {
        status: Some(status),
        task: Some(task.to_string()),
        ..RunAgentPatch::default()
    };
    let event = RunEvent::AgentUpdated {
        id: id.to_string(),
        patch,
    };
    batch(after, vec![event])
}

fn with_task(agent: RunAgent, task: &str) -> RunAgent {
    RunAgent {
        task: Some(task.to_string()),
        ..agent
    }
}

fn roster() -> Vec<RunAgent> {
    let lead = RunAgent {
        status: AgentState::Running,
        ..planner()
    };
    vec![
        with_task(lead, "Splitting the review into tasks"),
        with_task(researcher(), "Waits for a brief"),
        with_task(coder(), "Waits for the price lists"),
        with_task(writer(), "Waits for the findings"),
        with_task(reviewer(), "Waits for a draft"),
    ]
}

fn initial_run() -> RunSnapshot {
    RunSnapshot {
        id: "crew-status".to_string(),
        agents: roster(),
        ..RunSnapshot::default()
    }
}

/// The round stops while the review is still under way, with one agent in
/// each of the five states: that is the picture the crew rests on, under
/// reduced motion too.
fn script() -> Vec<RunStep> {
    vec![
        update(
            1400.0,
            "researcher",
            AgentState::Running,
            "Collecting vendor price lists",
        ),
        update(
            1400.0,
            "planner",
            AgentState::Waiting,
            "Asks to raise the budget to $40",
        ),
        update(
            2600.0,
            "planner",
            AgentState::Running,
            "Budget raised, tracking progress",
        ),
        update(
            1200.0,
            "researcher",
            AgentState::Done,
            "Found 14 vendors with prices",
        ),
        update(
            200.0,
            "coder",
            AgentState::Running,
            "Comparing invoices with list prices",
        ),
        update(
            1600.0,
            "writer",
            AgentState::Running,
            "Drafting the credit request",
        ),
        update(
            1600.0,
            "coder",
            AgentState::Failed,
            "The invoice sheet lacks a SKU column",
        ),
        update(
            1400.0,
            "planner",
            AgentState::Waiting,
            "Asks if items may be matched by name",
        ),
    ]
}

fn session_config() -> SessionConfig<RunSnapshot, RunBatch> {
    let initial = initial_run();
    let steps = script();
    let resting = resting_of(initial.clone(), &steps, apply_batch_at);
    SessionConfig::new(reduce_batch, initial, resting, steps, LOOP_AFTER_MS)
}

fn announcement_of(agent: &RunAgent) -> String {
    let word = status_word_of(agent.status);
    let task = agent.task.clone().unwrap_or_default();
    format!("{}: {word}. {task}", agent.name)
}

/// A crew of five agents, each with its state and its task, a summary of
/// the states and a legend of what each one means.
#[component]
pub fn Agent10() -> impl IntoView {
    let session = use_session::<Div, _, _>(session_config());
    let state = session.state;
    let is_autoplaying = session.is_autoplaying;
    let is_finished = session.is_finished;
    let agents = Signal::derive(move || state.with(|run| run.agents.clone()));
    let message = use_agent_announcement(agents, announcement_of);
    let can_replay = Signal::derive(move || {
        let is_over = is_finished.get();
        is_over && !is_autoplaying.get()
    });
    let spoken = Signal::derive(move || {
        let said = message.get();
        spoken_unless(is_autoplaying.get(), &said).to_string()
    });
    use_kept_height(session.node_ref);
    view! {
        <div
            node_ref=session.node_ref
            class="flex min-h-[23.5rem] w-full max-w-[26rem] flex-col gap-3"
        >
            <ClockGate is_active=session.is_in_view>
                <AgentRoster title="Brightmoor review crew" agents=agents />
            </ClockGate>
            <AgentStatusLegend class="px-2" />
            <div class="flex h-7 items-center justify-end">
                <ReplayButton is_shown=can_replay on_replay=session.restart label="Replay the crew" />
            </div>
            <LiveRegion message=spoken />
        </div>
    }
}

/// A crew at a glance: each agent with its picture, its task and its state,
/// and a summary of how many run, wait and failed.
#[component]
pub fn AgentRoster(
    #[prop(into)] title: String,
    #[prop(into)] agents: Signal<Vec<RunAgent>>,
    #[prop(into, optional)] class: MaybeProp<String>,
) -> impl IntoView {
    let summary_words = Signal::derive(move || summary_words_of(agents));
    let pulsing_ids = Signal::derive(move || agents.with(|all| pulsing_ids_of(all)));
    let classes = move || {
        let caller_class = class.get();
        let caller_classes = caller_class.unwrap_or_default();
        cn(&[
            "bg-card hairline-ring ring-border flex flex-col gap-2 rounded-xl p-2 shadow-[0_1px_2px_rgb(0_0_0/0.04)]",
            &caller_classes,
        ])
    };
    let heading = title.clone();
    view! {
        <section aria-label=title class=classes>
            <header class="flex items-baseline justify-between gap-3 px-2 pt-1.5">
                <h3 class="text-sm font-medium">{heading}</h3>
                <span class="text-muted-foreground text-xs">
                    <WordRoll words=summary_words />
                </span>
            </header>
            <ul aria-label="Agents" class="flex flex-col">
                <For each=move || agents.get() key=|agent| agent.id.clone() let:agent>
                    <RosterRow agent=agent agents=agents pulsing_ids=pulsing_ids />
                </For>
            </ul>
        </section>
    }
}

/// A row of the roster: the agent's name and series stay, its state and task
/// follow the run.
#[component]
fn RosterRow(
    agent: RunAgent,
    agents: Signal<Vec<RunAgent>>,
    pulsing_ids: Signal<Vec<String>>,
) -> impl IntoView {
    let status_id = agent.id.clone();
    let task_id = agent.id.clone();
    let pulse_id = agent.id.clone();
    let status = Signal::derive(move || agents.with(|all| status_in(all, &status_id)));
    let task = Signal::derive(move || agents.with(|all| task_in(all, &task_id)));
    let is_still = Signal::derive(move || {
        let is_pulsing = pulsing_ids.with(|ids| ids.contains(&pulse_id));
        !is_pulsing
    });
    let name = agent.name.clone();
    view! {
        <li class="flex min-h-12 items-center gap-3 rounded-lg px-2 py-1.5">
            <AgentTile name=agent.name series=agent.series />
            <div class="min-w-0 flex-1">
                <p class="text-[13px] leading-5 font-medium">{name}</p>
                <TaskLine task=task />
            </div>
            <AgentStatus status=status reserve_width=true is_still=is_still class="shrink-0" />
        </li>
    }
}

/// The task of an agent: a new task rises in while the old one leaves.
#[component]
fn TaskLine(#[prop(into)] task: Signal<String>) -> impl IntoView {
    let should_reduce_motion = use_prefers_reduced_motion();
    let motion = Signal::derive(move || task_motion_of(should_reduce_motion.get()));
    let list = use_swap(task, String::clone);
    view! {
        <span class="text-muted-foreground relative block min-w-0 text-xs leading-5">
            <For each=move || list.rows() key=|row| row.key.clone() let:row>
                <TaskText text=row.key presence=row.presence motion=motion />
            </For>
        </span>
    }
}

/// One task, entering, at rest or leaving.
#[component]
fn TaskText(text: String, presence: PresenceRow, motion: Signal<PresenceMotion>) -> impl IntoView {
    let presence = use_row_presence(presence, motion);
    view! {
        <span class="block truncate" style=move || presence.style() node_ref=presence.node()>
            {text}
        </span>
    }
}

/// A legend names the states, it runs nothing: its running mark holds
/// still.
#[component]
fn AgentStatusLegend(#[prop(into, optional)] class: MaybeProp<String>) -> impl IntoView {
    let classes = move || {
        let caller_class = class.get();
        let caller_classes = caller_class.unwrap_or_default();
        cn(&["flex flex-wrap gap-x-4 gap-y-2", &caller_classes])
    };
    let items = move || {
        let rows = AGENT_STATES.iter().map(|state| {
            let status = *state;
            view! {
                <li>
                    <AgentStatus status=status is_still=true />
                </li>
            }
        });
        rows.collect_view()
    };
    view! {
        <ul aria-label="What each state means" class=classes>
            {items}
        </ul>
    }
}
