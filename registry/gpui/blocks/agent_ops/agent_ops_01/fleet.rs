use gpui::Role;
use ndekoui_gpui::icons::{CheckIcon, ChevronDownIcon, XIcon};
use ndekoui_gpui::number_format::{Currency, NumberFormatOptions, NumberStyle};
use ndekoui_gpui::prelude::*;

use crate::components::core::motion_number::MotionNumber;
use crate::components::core::word_roll::WordRoll;
use crate::components::lib::agent_run::{AgentStatus, series_color_of};
use crate::components::ui::brand_tile::{BrandTile, BrandTileSize};
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::chat_motion::Fold;
use crate::components::ui::live_duration::LiveDuration;
use crate::components::ui::mesh_tile::{MeshTile, MeshTileSize};

use super::data::{AGENT_COUNT, Agent, AgentId, ModelId, main_agents, model_of, sub_agents_of};
use super::session::{AgentLive, Decision};

const STATUS_ORDER: [AgentStatus; 5] = [
    AgentStatus::Idle,
    AgentStatus::Running,
    AgentStatus::Waiting,
    AgentStatus::Failed,
    AgentStatus::Done,
];

const SMALL_COST: NumberFormatOptions = NumberFormatOptions {
    style: NumberStyle::Currency(Currency::Usd),
    minimum_fraction_digits: Some(3),
    maximum_fraction_digits: Some(3),
    ..NumberFormatOptions::new()
};

const LARGE_COST: NumberFormatOptions = NumberFormatOptions {
    style: NumberStyle::Currency(Currency::Usd),
    minimum_fraction_digits: Some(2),
    maximum_fraction_digits: Some(2),
    ..NumberFormatOptions::new()
};

fn card_look() -> Look {
    Look::new()
        .bg(theme().card)
        .ring(theme().hairline, theme().border)
        .flex()
        .flex_col()
        .rounded(theme().radius_xl)
        .p_1()
        .shadow_css(&[BoxShadow::new(px(0.0), px(1.0), black().opacity(0.04)).blur_radius(px(2.0))])
        .dark(|look| look.bg(theme().foreground.opacity(0.03)))
}

fn status_word_look() -> Look {
    Look::new()
        .flex()
        .items_center()
        .gap_1p5()
        .text_xs()
        .line_height(rems(1.0))
        .transition(Moves::COLORS, 200, Curve::Default)
}

fn status_dot_look() -> Look {
    Look::new()
        .size_2()
        .flex_shrink_0()
        .rounded_full()
        .transition(Moves::COLORS, 200, Curve::Default)
}

fn chevron_look() -> Look {
    Look::new().transition(Moves::MOVE, 200, Curve::OutStrong)
}

fn sub_agent_row_look() -> Look {
    Look::new()
        .bg(theme().foreground.opacity(0.03))
        .flex()
        .items_start()
        .gap_2p5()
        .rounded(theme().radius_lg)
        .px_2p5()
        .py_2()
        .dark(|look| look.bg(theme().foreground.opacity(0.05)))
}

fn status_word_of(status: AgentStatus) -> &'static str {
    match status {
        AgentStatus::Idle => "Stopped",
        AgentStatus::Running => "Running",
        AgentStatus::Waiting => "Waiting on you",
        AgentStatus::Failed => "Failed",
        AgentStatus::Done => "Done",
    }
}

fn status_words() -> Vec<String> {
    let words = STATUS_ORDER.iter();
    let words = words.map(|status| status_word_of(*status).to_string());
    words.collect()
}

fn dot_tone_of(status: AgentStatus) -> Look {
    match status {
        AgentStatus::Idle => Look::new().bg(theme().muted_foreground.opacity(0.45)),
        AgentStatus::Running => Look::new().bg(theme().info),
        AgentStatus::Waiting => Look::new().bg(theme().warning),
        AgentStatus::Failed => Look::new().bg(theme().destructive),
        AgentStatus::Done => Look::new().bg(theme().success),
    }
}

fn word_tone_of(status: AgentStatus) -> Look {
    match status {
        AgentStatus::Idle => Look::new().text_color(theme().muted_foreground),
        AgentStatus::Running => Look::new().text_color(theme().foreground),
        AgentStatus::Waiting => Look::new().text_color(theme().warning_foreground),
        AgentStatus::Failed => Look::new().text_color(theme().destructive_ink),
        AgentStatus::Done => Look::new().text_color(theme().muted_foreground),
    }
}

fn decision_word_of(decision: Decision) -> &'static str {
    match decision {
        Decision::Approved => "Approved by you",
        Decision::Denied => "Denied by you",
    }
}

fn cost_format_of(usd: f64) -> NumberFormatOptions {
    if usd < 1.0 {
        return SMALL_COST;
    }
    LARGE_COST
}

fn is_live(status: AgentStatus) -> bool {
    let is_running = status == AgentStatus::Running;
    let is_waiting = status == AgentStatus::Waiting;
    is_running || is_waiting
}

fn chevron_turn_of(is_open: bool) -> Look {
    if is_open {
        return Look::new().rotate(180.0);
    }
    Look::new().rotate(0.0)
}

fn pressed_quiet_of(is_pressed: bool) -> Look {
    if is_pressed {
        return Look::new()
            .scale(0.94)
            .bg(theme().foreground.opacity(0.07))
            .text_color(theme().foreground);
    }
    Look::new()
}

fn sub_agents_word_of(count: usize) -> String {
    if count == 1 {
        return "1 sub-agent".to_string();
    }
    format!("{count} sub-agents")
}

fn toggle_label_of(agent: &Agent, count: usize, is_open: bool) -> String {
    let sub_agents = sub_agents_word_of(count);
    if is_open {
        return format!("Hide the {sub_agents} of {}", agent.name);
    }
    format!("Show the {sub_agents} of {}", agent.name)
}

fn live_of(agents: &[AgentLive; AGENT_COUNT], id: AgentId) -> AgentLive {
    agents[id.index()]
}

fn is_toggle_pressed_of(pressed: Option<&'static str>, id: AgentId) -> bool {
    let toggle_control = format!("toggle-{}", id.value());
    pressed.is_some_and(|control| control == toggle_control)
}

struct StatusWord {
    key: Key,
    status: AgentStatus,
}

component!(StatusWord);

impl StatusWord {
    #[track_caller]
    pub fn new(status: AgentStatus) -> Self {
        Self {
            key: Key::here(),
            status,
        }
    }
}

impl RenderOnce for StatusWord {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { status, .. } = self;

        let word_look = cn([status_word_look(), word_tone_of(status)]);
        let dot_look = cn([status_dot_look(), dot_tone_of(status)]);

        div()
            .look(word_look)
            .child(div().look(dot_look).data("aria-hidden", true))
            .child(
                WordRoll::new()
                    .text(status_word_of(status))
                    .labels(status_words()),
            )
    }
}

struct ModelMark {
    key: Key,
    model_id: ModelId,
}

component!(ModelMark);

impl ModelMark {
    #[track_caller]
    pub fn new(model_id: ModelId) -> Self {
        Self {
            key: Key::here(),
            model_id,
        }
    }
}

impl RenderOnce for ModelMark {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { model_id, .. } = self;

        let model = model_of(model_id);
        let color = series_color_of(model.series);
        let dot_style = Look::new().bg(color);

        div()
            .look(
                Look::new()
                    .text_color(theme().muted_foreground)
                    .flex()
                    .min_w_0()
                    .items_center()
                    .gap_1p5()
                    .text_xs()
                    .line_height(rems(1.0)),
            )
            .child(
                div()
                    .look(cn([
                        dot_style,
                        Look::new().size_2().flex_shrink_0().rounded_full(),
                    ]))
                    .data("aria-hidden", true),
            )
            .child(BrandTile::new().brand(model.brand).size(BrandTileSize::Sm))
            .child(div().look(Look::new().truncate()).child(model.name))
    }
}

struct DecisionTrace {
    key: Key,
    decision: Decision,
}

component!(DecisionTrace);

impl DecisionTrace {
    #[track_caller]
    pub fn new(decision: Decision) -> Self {
        Self {
            key: Key::here(),
            decision,
        }
    }
}

impl RenderOnce for DecisionTrace {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { decision, .. } = self;

        let is_approved = decision == Decision::Approved;
        let word = decision_word_of(decision);

        div()
            .look(
                Look::new()
                    .text_color(theme().muted_foreground)
                    .flex()
                    .items_center()
                    .gap_1p5()
                    .text_xs()
                    .line_height(rems(1.0))
                    .transition(Moves::OPACITY, 300, Curve::Default)
                    .starting(|look| look.opacity(0.0)),
            )
            .when(is_approved, |parent| {
                parent.child(
                    CheckIcon::new().look(
                        Look::new()
                            .text_color(theme().success_foreground)
                            .size_3p5()
                            .flex_shrink_0(),
                    ),
                )
            })
            .when(!is_approved, |parent| {
                parent.child(
                    XIcon::new().look(
                        Look::new()
                            .text_color(theme().destructive_ink)
                            .size_3p5()
                            .flex_shrink_0(),
                    ),
                )
            })
            .child(word)
    }
}

struct Figures {
    key: Key,
    live: AgentLive,
}

component!(Figures);

impl Figures {
    #[track_caller]
    pub fn new(live: AgentLive) -> Self {
        Self {
            key: Key::here(),
            live,
        }
    }
}

impl RenderOnce for Figures {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { live, .. } = self;

        let cost_format = cost_format_of(live.cost_usd);
        let is_running = is_live(live.status);

        div()
            .look(
                Look::new()
                    .flex()
                    .flex_shrink_0()
                    .flex_col()
                    .items_end()
                    .w_16(),
            )
            .child(
                MotionNumber::new()
                    .look(
                        Look::new()
                            .text_size(px(13.0))
                            .line_height(rems(1.25))
                            .font_weight(FontWeight::MEDIUM),
                    )
                    .value(live.cost_usd)
                    .format(cost_format),
            )
            .child(
                LiveDuration::new()
                    .look(
                        Look::new()
                            .text_color(theme().muted_foreground)
                            .text_xs()
                            .line_height(rems(1.25)),
                    )
                    .item(live.timespan)
                    .is_running(is_running),
            )
    }
}

struct SubAgentRow {
    key: Key,
    agent: &'static Agent,
    live: AgentLive,
}

component!(SubAgentRow);

impl SubAgentRow {
    #[track_caller]
    pub fn new(agent: &'static Agent, live: AgentLive) -> Self {
        Self {
            key: Key::here(),
            agent,
            live,
        }
    }
}

impl RenderOnce for SubAgentRow {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { agent, live, .. } = self;

        div()
            .look(sub_agent_row_look())
            .child(MeshTile::new().look(Look::new().mt_px()).seed(agent.name))
            .child(
                div()
                    .look(Look::new().flex().min_w_0().flex_1().flex_col())
                    .child(
                        div()
                            .look(Look::new().flex().flex_wrap().items_center().gap_x_2())
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .text_size(px(13.0))
                                            .line_height(rems(1.25))
                                            .font_weight(FontWeight::MEDIUM),
                                    )
                                    .child(agent.name),
                            )
                            .child(StatusWord::new(live.status)),
                    )
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .text_color(theme().muted_foreground)
                                    .truncate()
                                    .text_xs()
                                    .line_height(rems(1.25)),
                            )
                            .child(live.task),
                    ),
            )
            .child(Figures::new(live))
    }
}

struct FleetRow {
    key: Key,
    agent: &'static Agent,
    agents: [AgentLive; AGENT_COUNT],
    is_open: bool,
    is_toggle_pressed: bool,
    on_toggle: EventHandler<AgentId>,
}

component!(FleetRow);

impl FleetRow {
    #[track_caller]
    pub fn new(agent: &'static Agent, agents: [AgentLive; AGENT_COUNT]) -> Self {
        Self {
            key: Key::here(),
            agent,
            agents,
            is_open: false,
            is_toggle_pressed: false,
            on_toggle: Callback::new(|_| {}),
        }
    }

    pub fn is_open(mut self, is_open: bool) -> Self {
        self.is_open = is_open;
        self
    }

    pub fn is_toggle_pressed(mut self, is_toggle_pressed: bool) -> Self {
        self.is_toggle_pressed = is_toggle_pressed;
        self
    }

    pub fn on_toggle(mut self, on_toggle: impl Fn(AgentId) + 'static) -> Self {
        self.on_toggle = Callback::new(on_toggle);
        self
    }
}

impl RenderOnce for FleetRow {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            agent,
            agents,
            is_open,
            is_toggle_pressed,
            on_toggle,
            ..
        } = self;

        let panel_id = use_id(window, cx);
        let live = live_of(&agents, agent.id);
        let sub_agents = sub_agents_of(agent.id);
        let sub_agent_count = sub_agents.len();
        let has_sub_agents = sub_agent_count > 0;
        let toggle_label = toggle_label_of(agent, sub_agent_count, is_open);
        let pressed_look = pressed_quiet_of(is_toggle_pressed);
        let toggle_look = cn([
            Look::new().text_color(theme().muted_foreground),
            pressed_look,
        ]);
        let own_chevron_look = cn([chevron_look(), chevron_turn_of(is_open)]);
        let sub_list_label = format!("Sub-agents of {}", agent.name);
        let agent_id = agent.id;

        div()
            .look(Look::new().flex().flex_col().px_2().py_2())
            .child(
                div()
                    .look(Look::new().flex().items_start().gap_3())
                    .child(MeshTile::new().seed(agent.name).size(MeshTileSize::Lg))
                    .child(
                        div()
                            .look(Look::new().flex().min_w_0().flex_1().flex_col().gap_0p5())
                            .child(
                                div()
                                    .look(Look::new().flex().flex_wrap().items_center().gap_x_2p5())
                                    .child(
                                        div()
                                            .look(
                                                Look::new()
                                                    .text_size(px(13.0))
                                                    .line_height(rems(1.25))
                                                    .font_weight(FontWeight::MEDIUM),
                                            )
                                            .child(agent.name),
                                    )
                                    .child(StatusWord::new(live.status)),
                            )
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .text_color(theme().foreground.opacity(0.85))
                                            .truncate()
                                            .text_xs()
                                            .line_height(rems(1.25)),
                                    )
                                    .child(live.task),
                            )
                            .when_some(live.decision, |parent, decision| {
                                parent.child(DecisionTrace::new(decision))
                            })
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .pt_0p5()
                                            .at_container(px(672.0), |look| look.hidden()),
                                    )
                                    .child(ModelMark::new(agent.model)),
                            ),
                    )
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .hidden()
                                    .w(rems(9.0))
                                    .flex_shrink_0()
                                    .pt_0p5()
                                    .at_container(px(672.0), |look| look.block()),
                            )
                            .child(ModelMark::new(agent.model)),
                    )
                    .child(Figures::new(live))
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .flex()
                                    .size_7()
                                    .flex_shrink_0()
                                    .items_center()
                                    .justify_center(),
                            )
                            .when(has_sub_agents, |parent| {
                                parent.child(
                                    Button::new()
                                        .look(toggle_look)
                                        .r#type("button")
                                        .variant(ButtonVariant::Ghost)
                                        .size(ButtonSize::IconSm)
                                        .aria_expanded(is_open)
                                        .aria_label(toggle_label)
                                        .on_click(move |_| on_toggle.call(agent_id))
                                        .child(ChevronDownIcon::new().look(own_chevron_look)),
                                )
                            }),
                    ),
            )
            .when(has_sub_agents, |parent| {
                parent.child(
                    Fold::new()
                        .look(Look::new().pl_10())
                        .open(is_open)
                        .id(panel_id.clone())
                        .child(
                            div()
                                .look(Look::new().flex().flex_col().gap_1().pt_2())
                                .role(Role::List)
                                .aria_label(sub_list_label)
                                .children(sub_agents.into_iter().map(|sub_agent| {
                                    SubAgentRow::new(sub_agent, live_of(&agents, sub_agent.id))
                                        .key(sub_agent.id.value())
                                })),
                        ),
                )
            })
    }
}

pub struct Fleet {
    key: Key,
    agents: [AgentLive; AGENT_COUNT],
    running_count: usize,
    open_id: Option<AgentId>,
    pressed: Option<&'static str>,
    on_toggle: EventHandler<AgentId>,
}

component!(Fleet);

#[allow(dead_code)]
impl Fleet {
    #[track_caller]
    pub fn new(agents: [AgentLive; AGENT_COUNT]) -> Self {
        Self {
            key: Key::here(),
            agents,
            running_count: 0,
            open_id: None,
            pressed: None,
            on_toggle: Callback::new(|_| {}),
        }
    }

    pub fn running_count(mut self, running_count: usize) -> Self {
        self.running_count = running_count;
        self
    }

    pub fn open_id(mut self, open_id: Option<AgentId>) -> Self {
        self.open_id = open_id;
        self
    }

    pub fn pressed(mut self, pressed: Option<&'static str>) -> Self {
        self.pressed = pressed;
        self
    }

    pub fn on_toggle(mut self, on_toggle: impl Fn(AgentId) + 'static) -> Self {
        self.on_toggle = Callback::new(on_toggle);
        self
    }
}

impl RenderOnce for Fleet {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self {
            agents,
            running_count,
            open_id,
            pressed,
            on_toggle,
            ..
        } = self;

        let is_any_running = running_count > 0;
        let running_value = running_count as f64;

        div()
            .look(card_look())
            .role(Role::Region)
            .aria_label("Fleet")
            .child(
                div()
                    .look(Look::new().flex().h_9().items_center().gap_2().px_3())
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .text_sm()
                                    .line_height(rems(1.25))
                                    .font_weight(FontWeight::MEDIUM),
                            )
                            .child("Fleet"),
                    )
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .text_color(theme().muted_foreground)
                                    .flex()
                                    .items_center()
                                    .gap_1p5()
                                    .text_xs()
                                    .line_height(rems(1.0)),
                            )
                            .when(is_any_running, |parent| {
                                parent.child(
                                    div()
                                        .look(
                                            Look::new()
                                                .bg(theme().info)
                                                .size_1p5()
                                                .animate(Animation::Pulse)
                                                .rounded_full(),
                                        )
                                        .data("aria-hidden", true),
                                )
                            })
                            .child(MotionNumber::new().value(running_value))
                            .child("running"),
                    ),
            )
            .child(
                div()
                    .look(Look::new().flex().flex_col())
                    .role(Role::List)
                    .children(main_agents().into_iter().map(|agent| {
                        FleetRow::new(agent, agents)
                            .key(agent.id.value())
                            .is_open(open_id == Some(agent.id))
                            .is_toggle_pressed(is_toggle_pressed_of(pressed, agent.id))
                            .on_toggle({
                                let on_toggle = on_toggle.clone();
                                move |event| on_toggle.call(event)
                            })
                    })),
            )
    }
}
