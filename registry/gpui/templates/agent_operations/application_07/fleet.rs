use gpui::Role;
use ndekoui_gpui::html;
use ndekoui_gpui::prelude::*;

use crate::components::core::word_roll::WordRoll;
use crate::components::lib::agent_run::{
    AgentStatus, RunAgent, RunSnapshot, Timespan, elapsed_of, format_duration,
};
use crate::components::lib::demonstration::pressed_quiet_of;
use crate::components::lib::words::count_of;
use crate::components::ui::live_duration::LiveDuration;

use super::agent_parts::{
    AgentTile, CostFigure, StatusDot, agent_status_word_of, agent_status_words,
};
use super::panel::Panel;

const MAX_PULSING: usize = 3;

fn row_look() -> Look {
    Look::new()
        .flex()
        .w_full()
        .cursor_pointer()
        .items_center()
        .gap_3()
        .rounded(theme().radius_lg)
        .px_2()
        .py_2()
        .text_left()
        .transition(
            Moves::COLORS | Moves::OPACITY | Moves::MOVE,
            150,
            Curve::Default,
        )
        .focus_visible(|look| look.ring(px(3.0), theme().ring.opacity(0.25)))
}

const NOT_STARTED: &str = "Not started";

fn is_running(agent: &&RunAgent) -> bool {
    agent.status == AgentStatus::Running
}

fn is_pulsing_in(run: &RunSnapshot, id: &str) -> bool {
    let running = run.agents.iter().filter(is_running);
    let mut pulsing = running.take(MAX_PULSING);
    pulsing.any(|agent| agent.id == id)
}

fn working_count_of(run: &RunSnapshot) -> usize {
    let working = run.agents.iter().filter(is_running);
    working.count()
}

fn row_tone_of(is_picked: bool) -> Look {
    if is_picked {
        return Look::new().bg(theme().foreground.opacity(0.07));
    }
    Look::new().hover(|look| look.bg(theme().foreground.opacity(0.04)))
}

fn dim_of(is_dimmed: bool) -> Look {
    if is_dimmed {
        return Look::new().opacity(0.4);
    }
    Look::new()
}

fn is_dimmed_by(focus: Option<&str>, id: &str) -> bool {
    let Some(focus) = focus else {
        return false;
    };
    focus != id
}

fn task_of(agent: &RunAgent) -> String {
    let task = agent.task.as_deref();
    task.unwrap_or(NOT_STARTED).to_string()
}

fn done_text_of(timespan: Timespan) -> String {
    let ended_at = timespan.ended_at.unwrap_or(0.0);
    let elapsed = elapsed_of(timespan, ended_at);
    format_duration(elapsed)
}

fn is_pressed_row(pressed: Option<&str>, id: &str) -> bool {
    let press_name = format!("fleet-{id}");
    pressed == Some(press_name.as_str())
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
                .look(Look::new().w_10().text_right())
                .item(timespan)
                .is_running(true)
                .into_any_element();
        }
        if status == AgentStatus::Done {
            let text = done_text_of(timespan);
            return div()
                .look(Look::new().w_10().text_right().tabular())
                .child(text)
                .into_any_element();
        }
        div().look(Look::new().w_10()).into_any_element()
    }
}

struct FleetRow {
    key: Key,
    agent: RunAgent,
    is_picked: bool,
    is_dimmed: bool,
    is_pulsing: bool,
    is_pressed: bool,
    on_pick: EventHandler<String>,
}

component!(FleetRow);

impl FleetRow {
    #[track_caller]
    pub fn new(agent: RunAgent) -> Self {
        Self {
            key: Key::here(),
            agent,
            is_picked: false,
            is_dimmed: false,
            is_pulsing: false,
            is_pressed: false,
            on_pick: Callback::new(|_| {}),
        }
    }

    pub fn is_picked(mut self, is_picked: bool) -> Self {
        self.is_picked = is_picked;
        self
    }

    pub fn is_dimmed(mut self, is_dimmed: bool) -> Self {
        self.is_dimmed = is_dimmed;
        self
    }

    pub fn is_pulsing(mut self, is_pulsing: bool) -> Self {
        self.is_pulsing = is_pulsing;
        self
    }

    pub fn is_pressed(mut self, is_pressed: bool) -> Self {
        self.is_pressed = is_pressed;
        self
    }

    pub fn on_pick(mut self, on_pick: impl Fn(String) + 'static) -> Self {
        self.on_pick = Callback::new(on_pick);
        self
    }
}

impl RenderOnce for FleetRow {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self {
            agent,
            is_picked,
            is_dimmed,
            is_pulsing,
            is_pressed,
            on_pick,
            ..
        } = self;

        let task = task_of(&agent);
        let role = agent.role.clone().unwrap_or_default();
        let word = agent_status_word_of(agent.status);
        let cost = agent.cost_usd.unwrap_or(0.0);
        let tone = row_tone_of(is_picked);
        let look = cn([
            row_look(),
            tone,
            dim_of(is_dimmed),
            pressed_quiet_of(is_pressed),
        ]);
        let picked_id = agent.id.clone();

        div().child(
            html::button()
                .look(look)
                .aria_pressed(is_picked)
                .on_click(move |_| on_pick.call(picked_id.clone()))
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
                                        .flex()
                                        .min_w_0()
                                        .items_baseline()
                                        .gap_1p5()
                                        .text_size(px(13.0)),
                                )
                                .child(
                                    div()
                                        .look(
                                            Look::new().truncate().font_weight(FontWeight::MEDIUM),
                                        )
                                        .child(agent.name.clone()),
                                )
                                .child(
                                    div()
                                        .look(
                                            Look::new()
                                                .text_color(theme().muted_foreground)
                                                .hidden()
                                                .truncate()
                                                .text_xs()
                                                .line_height(rems(1.0))
                                                .at_container(px(448.0), |look| look.block()),
                                        )
                                        .child(role),
                                ),
                        )
                        .children([task].into_iter().map(|shown_task| {
                            div()
                                .id(shown_task.clone())
                                .look(
                                    Look::new()
                                        .text_color(theme().muted_foreground)
                                        .truncate()
                                        .text_xs()
                                        .line_height(rems(1.0))
                                        .transition(Moves::OPACITY, 300, Curve::Default)
                                        .starting(|look| look.opacity(0.0)),
                                )
                                .child(shown_task)
                        })),
                )
                .child(
                    div()
                        .look(
                            Look::new()
                                .flex()
                                .flex_shrink_0()
                                .flex_col()
                                .items_end()
                                .gap_0p5()
                                .text_xs()
                                .line_height(rems(1.0)),
                        )
                        .child(
                            div()
                                .look(Look::new().flex().items_center().gap_1p5())
                                .child(StatusDot::new(agent.status).is_pulsing(is_pulsing))
                                .child(WordRoll::new().text(word).labels(agent_status_words())),
                        )
                        .child(
                            div()
                                .look(
                                    Look::new()
                                        .text_color(theme().muted_foreground)
                                        .flex()
                                        .items_center()
                                        .gap_1p5()
                                        .tabular(),
                                )
                                .child(AgentClock::new(agent.status, agent.timespan()))
                                .child(CostFigure::new().usd(cost)),
                        ),
                ),
        )
    }
}

pub struct Fleet {
    key: Key,
    run: RunSnapshot,
    focus_agent_id: Option<String>,
    pressed: Option<&'static str>,
    on_focus_agent: EventHandler<String>,
    look: Look,
}

component!(Fleet);

#[allow(dead_code)]
impl Fleet {
    #[track_caller]
    pub fn new(run: RunSnapshot) -> Self {
        Self {
            key: Key::here(),
            run,
            focus_agent_id: None,
            pressed: None,
            on_focus_agent: Callback::new(|_| {}),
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

    pub fn on_focus_agent(mut self, on_focus_agent: impl Fn(String) + 'static) -> Self {
        self.on_focus_agent = Callback::new(on_focus_agent);
        self
    }

    pub fn look(mut self, look: Look) -> Self {
        self.look = look;
        self
    }
}

impl RenderOnce for Fleet {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self {
            run,
            focus_agent_id,
            pressed,
            on_focus_agent,
            look,
            ..
        } = self;

        let agents = count_of(run.agents.len(), "agent", None);
        let working = working_count_of(&run);
        let panel_look = cn([Look::new().container(), look]);
        let focus = focus_agent_id.as_deref();

        Panel::new()
            .look(panel_look)
            .panel("fleet")
            .title("Fleet")
            .meta(
                div()
                    .look(
                        Look::new()
                            .text_color(theme().muted_foreground)
                            .text_xs()
                            .line_height(rems(1.0))
                            .tabular(),
                    )
                    .child(format!("{agents}, {working} at work"))
                    .into_any_element(),
            )
            .child(
                div()
                    .look(Look::new().mx_neg_2().flex().flex_col())
                    .role(Role::List)
                    .aria_label("Agents of this run")
                    .children(run.agents.iter().map(|agent| {
                        FleetRow::new(agent.clone())
                            .key(agent.id.clone())
                            .is_picked(focus == Some(agent.id.as_str()))
                            .is_dimmed(is_dimmed_by(focus, &agent.id))
                            .is_pulsing(is_pulsing_in(&run, &agent.id))
                            .is_pressed(is_pressed_row(pressed, &agent.id))
                            .on_pick({
                                let on_focus_agent = on_focus_agent.clone();
                                move |event| on_focus_agent.call(event)
                            })
                    })),
            )
    }
}
