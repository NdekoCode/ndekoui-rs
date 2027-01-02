use gpui::{Empty, Role};
use ndekoui_gpui::icons::ChevronDownIcon;
use ndekoui_gpui::prelude::*;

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

fn chevron_look() -> Look {
    Look::new().transition(Moves::MOVE, 200, Curve::OutStrong)
}

fn segment_look() -> Look {
    Look::new()
        .bg(theme().foreground.opacity(0.1))
        .relative()
        .h_1p5()
        .min_w_0()
        .flex_1()
        .overflow_hidden()
        .rounded_full()
}

/// A running step fills its segment over the time it is expected to take.
fn fill_look(expected_ms: f64) -> Look {
    Look::new()
        .absolute()
        .left_0()
        .top_0()
        .bottom_0()
        .w_full()
        .transition(
            Moves::SIZE | Moves::COLORS,
            expected_ms as u64,
            Curve::Linear,
        )
        .starting(|look| look.w(relative(0.0)))
}

const NO_TASK: &str = "Waiting for its turn";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum FillKind {
    Waiting,
    Skipped,
    Fill,
}

impl FillKind {
    const fn key(self) -> &'static str {
        match self {
            Self::Waiting => "waiting",
            Self::Skipped => "skipped",
            Self::Fill => "fill",
        }
    }
}

fn wash_hue_of(status: RunStatus) -> Option<Hsla> {
    match status {
        RunStatus::Running => Some(theme().info),
        RunStatus::Waiting => Some(theme().warning),
        RunStatus::Done => Some(theme().success),
        _ => None,
    }
}

fn chevron_turn_of(is_open: bool) -> Look {
    if is_open {
        return Look::new().rotate(180.0);
    }
    Look::new().rotate(0.0)
}

fn is_owned_by(step: &PlanStep, agent: &RunAgent) -> bool {
    let owner_id = plan_seed_of(&step.id).owner_id;
    owner_id.value() == agent.id
}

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

struct AgentClock {
    key: Key,
    status: AgentStatus,
    timespan: Timespan,
}

component!(AgentClock);

impl AgentClock {
    #[track_caller]
    pub fn new(status: AgentStatus, timespan: Timespan) -> Self {
        Self {
            key: Key::here(),
            status,
            timespan,
        }
    }
}

impl RenderOnce for AgentClock {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self {
            status, timespan, ..
        } = self;

        if status == AgentStatus::Running {
            return LiveDuration::new()
                .look(
                    Look::new()
                        .text_color(theme().muted_foreground)
                        .text_xs()
                        .line_height(rems(1.0)),
                )
                .item(timespan)
                .is_running(true)
                .into_any_element();
        }
        if status == AgentStatus::Done {
            let text = done_text_of(timespan);
            return div()
                .look(
                    Look::new()
                        .text_color(theme().muted_foreground)
                        .text_xs()
                        .line_height(rems(1.0))
                        .tabular(),
                )
                .child(text)
                .into_any_element();
        }
        Empty.into_any_element()
    }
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

fn fill_tone_of(status: StepStatus) -> Look {
    match status {
        StepStatus::Running => Look::new().bg(theme().primary.opacity(0.7)),
        StepStatus::Done => Look::new().bg(theme().primary),
        _ => Look::new(),
    }
}

fn fill_look_of(kind: FillKind, status: StepStatus, expected_ms: f64) -> Look {
    match kind {
        FillKind::Waiting => Look::new()
            .absolute()
            .inset_0()
            .bg(theme().warning.opacity(0.1))
            .hatch(hatch_of(theme().warning, HATCH_STRENGTH)),
        FillKind::Skipped => Look::new()
            .absolute()
            .inset_0()
            .bg(theme().foreground.opacity(0.15)),
        FillKind::Fill => cn([fill_look(expected_ms), fill_tone_of(status)]),
    }
}

struct Segment {
    key: Key,
    step: PlanStep,
    is_waiting: bool,
}

component!(Segment);

impl Segment {
    #[track_caller]
    pub fn new(step: PlanStep) -> Self {
        Self {
            key: Key::here(),
            step,
            is_waiting: false,
        }
    }

    pub fn is_waiting(mut self, is_waiting: bool) -> Self {
        self.is_waiting = is_waiting;
        self
    }
}

impl RenderOnce for Segment {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self {
            step, is_waiting, ..
        } = self;

        let seed = plan_seed_of(&step.id);
        let fill = fill_kind_of(step.status, is_waiting);
        let label = format!("{}, {}", seed.title, step.status.name());

        div()
            .look(segment_look())
            .children(fill.into_iter().map(|kind| {
                div()
                    .id(kind.key())
                    .look(fill_look_of(kind, step.status, seed.expected_ms))
            }))
            .child(div().look(Look::new().sr_only()).child(label))
    }
}

fn is_step_waiting(run: &RunSnapshot, step: &PlanStep) -> bool {
    let owner_id = plan_seed_of(&step.id).owner_id;
    let is_owner_waiting = is_agent_waiting(run, owner_id.value());
    let is_running = step.status == StepStatus::Running;
    is_owner_waiting && is_running
}

struct TimeStrip {
    key: Key,
    run: RunSnapshot,
}

component!(TimeStrip);

impl TimeStrip {
    #[track_caller]
    pub fn new(run: RunSnapshot) -> Self {
        Self {
            key: Key::here(),
            run,
        }
    }
}

impl RenderOnce for TimeStrip {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { run, .. } = self;

        let is_empty = run.plan.is_empty();

        div().look(Look::new().flex().flex_col().gap_1p5()).child(
            div()
                .look(Look::new().flex().gap_1())
                .role(Role::List)
                .aria_label("Steps of the plan")
                .children(run.plan.iter().map(|step| {
                    Segment::new(step.clone())
                        .key(step.id.clone())
                        .is_waiting(is_step_waiting(&run, step))
                }))
                .when(is_empty, |parent| {
                    parent.child(
                        div()
                            .look(
                                Look::new()
                                    .bg(theme().foreground.opacity(0.1))
                                    .h_1p5()
                                    .flex_1()
                                    .rounded_full(),
                            )
                            .child(div().look(Look::new().sr_only()).child("No plan yet")),
                    )
                }),
        )
    }
}

struct MonitorBody {
    key: Key,
    run: RunSnapshot,
    agent: RunAgent,
}

component!(MonitorBody);

impl MonitorBody {
    #[track_caller]
    pub fn new(run: RunSnapshot, agent: RunAgent) -> Self {
        Self {
            key: Key::here(),
            run,
            agent,
        }
    }
}

impl RenderOnce for MonitorBody {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { run, agent, .. } = self;

        let task = task_of(&agent);
        let step_text = step_text_of(&run, &agent);
        let cost = agent.cost_usd.unwrap_or(0.0);
        let model = agent.model.clone().unwrap_or_default();
        let word = agent_status_word_of(agent.status);

        div()
            .look(Look::new().flex().flex_col().gap_4())
            .child(
                div()
                    .look(Look::new().flex().items_center().gap_2p5())
                    .child(AgentTile::new(agent.series).name(agent.name.clone()))
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .flex()
                                    .min_w_0()
                                    .flex_1()
                                    .flex_col()
                                    .line_height(relative(1.25)),
                            )
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .truncate()
                                            .text_size(px(13.0))
                                            .font_weight(FontWeight::MEDIUM),
                                    )
                                    .child(agent.name.clone()),
                            )
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .text_color(theme().muted_foreground)
                                            .truncate()
                                            .text_xs()
                                            .line_height(rems(1.0)),
                                    )
                                    .child(model),
                            ),
                    )
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .flex()
                                    .flex_shrink_0()
                                    .items_center()
                                    .gap_1p5()
                                    .text_xs()
                                    .line_height(rems(1.0)),
                            )
                            .child(StatusDot::new(agent.status))
                            .child(WordRoll::new().text(word).labels(agent_status_words())),
                    ),
            )
            .child(
                div()
                    .look(
                        Look::new()
                            .bg(theme().foreground.opacity(0.04))
                            .flex()
                            .flex_col()
                            .gap_1p5()
                            .rounded(theme().radius_lg)
                            .p_3(),
                    )
                    .children([task].into_iter().map(|shown_task| {
                        div()
                            .id(shown_task.clone())
                            .look(
                                Look::new()
                                    .min_h_5()
                                    .text_size(px(13.0))
                                    .line_height(rems(1.25))
                                    .font_weight(FontWeight::MEDIUM)
                                    .transition(Moves::OPACITY, 300, Curve::Default)
                                    .starting(|look| look.opacity(0.0)),
                            )
                            .child(shown_task)
                    }))
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .text_color(theme().muted_foreground)
                                    .flex()
                                    .items_center()
                                    .justify_between()
                                    .gap_3()
                                    .text_xs()
                                    .line_height(rems(1.0)),
                            )
                            .child(
                                div()
                                    .look(Look::new().min_w_0().truncate())
                                    .child(step_text),
                            )
                            .child(
                                div()
                                    .look(Look::new().w_10().flex_shrink_0().text_right())
                                    .child(AgentClock::new(agent.status, agent.timespan())),
                            ),
                    ),
            )
            .child(TimeStrip::new(run.clone()))
            .child(
                div()
                    .look(Look::new().flex().items_end().justify_between().gap_3())
                    .child(
                        div()
                            .look(Look::new().flex().min_w_0().flex_col().gap_0p5())
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .text_color(theme().muted_foreground)
                                            .text_xs()
                                            .line_height(rems(1.0)),
                                    )
                                    .child(format!("Spent by {}", agent.name)),
                            )
                            .child(
                                CostFigure::new()
                                    .look(
                                        Look::new()
                                            .text_2xl()
                                            .line_height(rems(2.0))
                                            .font_weight(FontWeight::SEMIBOLD),
                                    )
                                    .usd(cost),
                            ),
                    ),
            )
    }
}

pub struct Monitor {
    key: Key,
    run: RunSnapshot,
    focus_agent_id: Option<String>,
    pressed: Option<&'static str>,
    on_decide: EventHandler<ApprovalDecision>,
    look: Look,
}

component!(Monitor);

#[allow(dead_code)]
impl Monitor {
    #[track_caller]
    pub fn new(run: RunSnapshot) -> Self {
        Self {
            key: Key::here(),
            run,
            focus_agent_id: None,
            pressed: None,
            on_decide: Callback::new(|_| {}),
            look: Look::new(),
        }
    }

    pub fn focus_agent_id(mut self, focus_agent_id: Option<String>) -> Self {
        self.focus_agent_id = focus_agent_id;
        self
    }

    pub fn pressed(mut self, pressed: Option<&'static str>) -> Self {
        self.pressed = pressed;
        self
    }

    pub fn on_decide(mut self, on_decide: impl Fn(ApprovalDecision) + 'static) -> Self {
        self.on_decide = Callback::new(on_decide);
        self
    }

    pub fn look(mut self, look: Look) -> Self {
        self.look = look;
        self
    }
}

impl RenderOnce for Monitor {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            run,
            focus_agent_id,
            pressed,
            on_decide,
            look,
            ..
        } = self;

        let is_folded = use_signal(window, cx, || false);
        let body_id = use_id(window, cx);
        let agent = monitored_agent_of(&run, focus_agent_id.as_deref()).cloned();
        let hue = wash_hue_of(run.status);
        let is_wash_shown = hue.is_some();
        let color = hue.unwrap_or(theme().info);
        let is_open = !is_folded();
        let own_chevron_look = cn([chevron_look(), chevron_turn_of(is_open)]);

        Panel::new()
            .look(look)
            .panel("monitor")
            .title("Monitor")
            .wash(
                Wash::new()
                    .color(color)
                    .is_shown(is_wash_shown)
                    .into_any_element(),
            )
            .meta(
                Button::new()
                    .look(Look::new().text_color(theme().muted_foreground).mr_neg_1())
                    .r#type("button")
                    .variant(ButtonVariant::Ghost)
                    .size(ButtonSize::IconSm)
                    .aria_expanded(is_open)
                    .aria_label("Fold the monitor")
                    .on_click(move |_| is_folded.toggle())
                    .child(ChevronDownIcon::new().look(own_chevron_look))
                    .into_any_element(),
            )
            .child(
                Fold::new()
                    .open(is_open)
                    .id(body_id.clone())
                    .when_some(agent, |parent, agent| {
                        parent.child(MonitorBody::new(run.clone(), agent))
                    }),
            )
            .child(
                ApprovalBlock::new(run.clone())
                    .pressed(pressed)
                    .on_decide(move |event| on_decide.call(event)),
            )
    }
}
