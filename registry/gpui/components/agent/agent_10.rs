use gpui::Role;
use ndekoui_gpui::motion::{
    CubicBezier, PresenceMotion, PresenceRow, Target, Transition, use_row_presence, use_swap,
};
use ndekoui_gpui::prelude::*;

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

fn count_word_of(part: &SummaryPart) -> WordRollWord {
    let key = format!("{}-count", part.status.name());
    let text = part.count.to_string();
    let value = part.count as f64;
    WordRollWord::node(
        key,
        text,
        MotionNumber::new().value(value).into_any_element(),
    )
}

fn summary_words_of(agents: &[RunAgent]) -> Vec<WordRollWord> {
    let parts = summary_parts_of(agents);
    if parts.is_empty() {
        return settled_words_of(agents);
    }
    let mut words = Vec::new();
    let last_index = parts.len() - 1;
    for (index, part) in parts.iter().enumerate() {
        let count_word = count_word_of(part);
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

pub struct Agent10 {
    key: Key,
}

component!(Agent10);
ndekoui_gpui::default_new!(Agent10);

#[allow(dead_code)]
impl Agent10 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Agent10 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let session = use_session(window, cx, session_config());
        let state = session.state();
        let is_autoplaying = session.is_autoplaying();
        let agents = state.agents;
        let message = use_agent_announcement(window, cx, &agents, announcement_of);
        let is_over = session.is_finished();
        let can_replay = is_over && !is_autoplaying;
        let spoken = spoken_unless(is_autoplaying, &message).to_string();
        let kept = use_kept_height(window, cx);
        div()
            .look(cn([
                Look::new().min_h(kept.min_height()),
                Look::new()
                    .flex()
                    .min_h(rems(23.5))
                    .w_full()
                    .max_w(rems(26.0))
                    .flex_col()
                    .gap_3(),
            ]))
            .child(
                ClockGate::new()
                    .is_active(session.is_in_view())
                    .child(AgentRoster::new(agents).title("Brightmoor review crew")),
            )
            .child(AgentStatusLegend::new().look(Look::new().px_2()))
            .child(
                div()
                    .look(Look::new().flex().h_7().items_center().justify_end())
                    .child(
                        ReplayButton::new()
                            .is_shown(can_replay)
                            .on_replay({
                                let session = session.clone();
                                move |_| session.restart()
                            })
                            .label("Replay the crew"),
                    ),
            )
            .child(LiveRegion::new().message(spoken))
            .child(session.probe())
            .child(kept.probe())
    }
}

pub struct AgentRoster {
    key: Key,
    title: String,
    agents: Vec<RunAgent>,
    look: Option<Look>,
}

component!(AgentRoster);

#[allow(dead_code)]
impl AgentRoster {
    #[track_caller]
    pub fn new(agents: Vec<RunAgent>) -> Self {
        Self {
            key: Key::here(),
            title: String::new(),
            agents,
            look: None,
        }
    }

    pub fn title(mut self, title: impl Into<String>) -> Self {
        self.title = title.into();
        self
    }

    pub fn look(mut self, look: Look) -> Self {
        self.look = Some(look);
        self
    }
}

impl RenderOnce for AgentRoster {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self {
            title,
            agents,
            look,
            ..
        } = self;

        let summary_words = summary_words_of(&agents);
        let pulsing_ids = pulsing_ids_of(&agents);
        let caller_looks = look.unwrap_or_default();
        let looks = cn([
            Look::new()
                .bg(theme().card)
                .ring(theme().hairline, theme().border)
                .flex()
                .flex_col()
                .gap_2()
                .rounded(theme().radius_xl)
                .p_2()
                .shadow_css(&[
                    BoxShadow::new(px(0.0), px(1.0), black().opacity(0.04)).blur_radius(px(2.0))
                ]),
            caller_looks,
        ]);
        div()
            .look(looks)
            .role(Role::Region)
            .aria_label(title.clone())
            .child(
                div()
                    .look(
                        Look::new()
                            .flex()
                            .items_baseline()
                            .justify_between()
                            .gap_3()
                            .px_2()
                            .pt_1p5(),
                    )
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .text_sm()
                                    .line_height(rems(1.25))
                                    .font_weight(FontWeight::MEDIUM),
                            )
                            .child(title),
                    )
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .text_color(theme().muted_foreground)
                                    .text_xs()
                                    .line_height(rems(1.0)),
                            )
                            .child(WordRoll::new().words(summary_words)),
                    ),
            )
            .child(
                div()
                    .look(Look::new().flex().flex_col())
                    .role(Role::List)
                    .aria_label("Agents")
                    .children(agents.into_iter().map(|agent| {
                        div()
                            .id(agent.id.clone())
                            .look(
                                Look::new()
                                    .flex()
                                    .min_h_12()
                                    .items_center()
                                    .gap_3()
                                    .rounded(theme().radius_lg)
                                    .px_2()
                                    .py_1p5(),
                            )
                            .child(AgentTile::new(agent.series).name(agent.name.clone()))
                            .child(
                                div()
                                    .look(Look::new().min_w_0().flex_1())
                                    .child(
                                        div()
                                            .look(
                                                Look::new()
                                                    .text_size(px(13.0))
                                                    .line_height(rems(1.25))
                                                    .font_weight(FontWeight::MEDIUM),
                                            )
                                            .child(agent.name.clone()),
                                    )
                                    .child(
                                        TaskLine::new()
                                            .task(agent.task.clone().unwrap_or_default()),
                                    ),
                            )
                            .child(
                                AgentStatus::new(agent.status)
                                    .look(Look::new().flex_shrink_0())
                                    .reserve_width(true)
                                    .is_still(!pulsing_ids.contains(&agent.id)),
                            )
                    })),
            )
    }
}

struct TaskLine {
    key: Key,
    task: String,
}

component!(TaskLine);

impl TaskLine {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            task: String::new(),
        }
    }

    pub fn task(mut self, task: impl Into<String>) -> Self {
        self.task = task.into();
        self
    }
}

impl RenderOnce for TaskLine {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self { task, .. } = self;

        let should_reduce_motion = use_prefers_reduced_motion(window, cx);
        let motion = task_motion_of(should_reduce_motion());
        let list = use_swap(window, cx, &task, String::clone);
        let rows = list.rows();
        div()
            .look(
                Look::new()
                    .text_color(theme().muted_foreground)
                    .relative()
                    .block()
                    .min_w_0()
                    .text_xs()
                    .line_height(rems(1.25)),
            )
            .children(rows.into_iter().map(|row| {
                TaskText::new(row.presence, motion)
                    .key(row.key.to_string())
                    .text(row.item.to_string())
            }))
    }
}

struct TaskText {
    key: Key,
    text: String,
    presence: PresenceRow,
    motion: PresenceMotion,
}

component!(TaskText);

impl TaskText {
    #[track_caller]
    pub fn new(presence: PresenceRow, motion: PresenceMotion) -> Self {
        Self {
            key: Key::here(),
            text: String::new(),
            presence,
            motion,
        }
    }

    pub fn text(mut self, text: impl Into<String>) -> Self {
        self.text = text.into();
        self
    }
}

impl RenderOnce for TaskText {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            text,
            presence,
            motion,
            ..
        } = self;

        let presence = use_row_presence(window, cx, presence, motion);
        div()
            .look(cn([Look::new().block().truncate(), presence.look()]))
            .child(text)
            .carried(presence)
    }
}

struct AgentStatusLegend {
    key: Key,
    look: Option<Look>,
}

component!(AgentStatusLegend);

impl AgentStatusLegend {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            look: None,
        }
    }

    pub fn look(mut self, look: Look) -> Self {
        self.look = Some(look);
        self
    }
}

impl RenderOnce for AgentStatusLegend {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { look, .. } = self;

        let caller_looks = look.unwrap_or_default();
        let looks = cn([
            Look::new().flex().flex_wrap().gap_x_4().gap_y_2(),
            caller_looks,
        ]);
        div()
            .look(looks)
            .role(Role::List)
            .aria_label("What each state means")
            .children(AGENT_STATES.into_iter().map(|state| {
                div()
                    .id(state.name())
                    .child(AgentStatus::new(state).is_still(true))
            }))
    }
}
