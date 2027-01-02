use gpui::{Empty, Role};
use ndekoui_gpui::motion::{TravelGroup, use_layout_slide, use_position_travel, use_travel_group};
use ndekoui_gpui::prelude::*;

use crate::components::core::motion_number::MotionNumber;
use crate::components::lib::agent_run::{
    PlanStep, RunAgent, RunSnapshot, StepStatus, Timespan, elapsed_of, format_duration,
};
use crate::components::lib::motion_presets::spring_of;
use crate::components::ui::badge::{Badge, BadgeVariant};
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::live_duration::LiveDuration;
use crate::components::ui::mesh_tile::MeshTileSize;

use super::agent_parts::AgentTile;
use super::model::{BoardTask, LaneId, agent_of, board_of, placement_of};
use super::panel::Panel;

fn lane_look() -> Look {
    Look::new()
        .bg(theme().foreground.opacity(0.03))
        .flex()
        .min_w_0()
        .flex_col()
        .gap_1p5()
        .rounded(theme().radius_lg)
        .p_1p5()
        .dark(|look| look.bg(theme().foreground.opacity(0.05)))
}

fn lane_title_look() -> Look {
    Look::new()
        .text_color(theme().muted_foreground)
        .flex()
        .h_6()
        .items_center()
        .gap_1p5()
        .px_1p5()
        .text_xs()
        .line_height(rems(1.0))
        .font_weight(FontWeight::MEDIUM)
}

fn card_look() -> Look {
    Look::new()
        .bg(theme().card)
        .ring(theme().hairline, theme().border)
        .flex()
        .flex_col()
        .gap_2()
        .rounded(theme().radius_lg)
        .p_2p5()
        .shadow_css(&[BoxShadow::new(px(0.0), px(1.0), black().opacity(0.04)).blur_radius(px(2.0))])
        .transition(Moves::OPACITY, 200, Curve::Default)
        .dark(|look| look.bg(theme().foreground.opacity(0.06)))
}

fn title_look() -> Look {
    Look::new()
        .text_size(px(13.0))
        .line_height(relative(1.375))
        .font_weight(FontWeight::MEDIUM)
}

#[derive(PartialEq, Clone)]
struct Lane {
    id: LaneId,
    label: &'static str,
    empty_line: &'static str,
}

static LANES: [Lane; 4] = [
    Lane {
        id: LaneId::Queued,
        label: "Queued",
        empty_line: "Nothing waits",
    },
    Lane {
        id: LaneId::Running,
        label: "Running",
        empty_line: "Nothing runs",
    },
    Lane {
        id: LaneId::Needs,
        label: "Needs you",
        empty_line: "Nothing needs you",
    },
    Lane {
        id: LaneId::Done,
        label: "Done",
        empty_line: "Nothing is done yet",
    },
];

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

fn skipped_tone_of(is_skipped: bool) -> Look {
    if is_skipped {
        return Look::new()
            .text_color(theme().muted_foreground)
            .line_through();
    }
    Look::new()
}

fn tasks_in(tasks: &[BoardTask], lane: LaneId) -> Vec<BoardTask> {
    let in_lane = tasks.iter().filter(|task| task.lane == lane);
    in_lane.cloned().collect()
}

fn step_timespan_of(run: &RunSnapshot, id: &str) -> Timespan {
    let step = run.plan.iter().find(|step| step.id == id);
    let timespan = step.map(PlanStep::timespan);
    timespan.unwrap_or_default()
}

fn owner_of(run: &RunSnapshot, task: &BoardTask) -> RunAgent {
    let found = agent_of(run, task.owner_id.value());
    found.cloned().unwrap_or_default()
}

fn done_text_of(timespan: Timespan) -> String {
    let ended_at = timespan.ended_at.unwrap_or(0.0);
    let elapsed = elapsed_of(timespan, ended_at);
    format_duration(elapsed)
}

struct TaskClock {
    key: Key,
    lane: LaneId,
    timespan: Timespan,
}

component!(TaskClock);

impl TaskClock {
    #[track_caller]
    pub fn new(lane: LaneId, timespan: Timespan) -> Self {
        Self {
            key: Key::here(),
            lane,
            timespan,
        }
    }
}

impl RenderOnce for TaskClock {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { lane, timespan, .. } = self;

        if lane == LaneId::Running {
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
        if lane == LaneId::Done {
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

struct TaskCard {
    key: Key,
    task: BoardTask,
    owner: RunAgent,
    timespan: Timespan,
    is_dimmed: bool,
    group: TravelGroup,
    on_review: EventHandler<()>,
}

component!(TaskCard);

impl TaskCard {
    #[track_caller]
    pub fn new(task: BoardTask, owner: RunAgent, timespan: Timespan, group: TravelGroup) -> Self {
        Self {
            key: Key::here(),
            task,
            owner,
            timespan,
            is_dimmed: false,
            group,
            on_review: Callback::new(|_| {}),
        }
    }

    pub fn is_dimmed(mut self, is_dimmed: bool) -> Self {
        self.is_dimmed = is_dimmed;
        self
    }

    pub fn on_review(mut self, on_review: impl Fn(()) + 'static) -> Self {
        self.on_review = Callback::new(on_review);
        self
    }
}

impl RenderOnce for TaskCard {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            task,
            owner,
            timespan,
            is_dimmed,
            group,
            on_review,
            ..
        } = self;

        let should_reduce_motion = use_prefers_reduced_motion(window, cx);
        let reduce = should_reduce_motion();
        let travel = spring_of(reduce);
        let card_group = group.part(&task.id);
        let moved = use_position_travel(window, cx, card_group, travel);
        let is_skipped = task.status == StepStatus::Skipped;
        let is_needs = task.lane == LaneId::Needs;
        let own_title_look = cn([title_look(), skipped_tone_of(is_skipped)]);
        let own_card_look = cn([card_look(), dim_of(is_dimmed)]);

        div()
            .child(
                div()
                    .look(own_card_look)
                    .child(div().look(own_title_look).child(task.title.clone()))
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .flex()
                                    .items_center()
                                    .gap_2()
                                    .text_xs()
                                    .line_height(rems(1.0)),
                            )
                            .child(
                                AgentTile::new(owner.series)
                                    .name(owner.name.clone())
                                    .size(MeshTileSize::Sm),
                            )
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .text_color(theme().muted_foreground)
                                            .min_w_0()
                                            .flex_1()
                                            .truncate(),
                                    )
                                    .child(owner.name.clone()),
                            )
                            .child(TaskClock::new(task.lane, timespan))
                            .when(is_skipped, |parent| {
                                parent.child(
                                    Badge::new()
                                        .variant(BadgeVariant::Secondary)
                                        .child("Skipped"),
                                )
                            }),
                    )
                    .when(is_needs, |parent| {
                        parent.child(
                            div()
                                .look(Look::new().flex().items_center().gap_2())
                                .child(
                                    Badge::new()
                                        .variant(BadgeVariant::Warning)
                                        .child("Waiting on you"),
                                )
                                .child(
                                    Button::new()
                                        .look(Look::new().ml_auto())
                                        .r#type("button")
                                        .size(ButtonSize::Sm)
                                        .variant(ButtonVariant::Outline)
                                        .on_click(move |_| on_review.call(()))
                                        .child("Review"),
                                ),
                        )
                    }),
            )
            .carried(moved)
    }
}

struct LaneColumn {
    key: Key,
    lane: &'static Lane,
    tasks: Vec<BoardTask>,
    placement: String,
    group: TravelGroup,
    run: RunSnapshot,
    focus_agent_id: Option<String>,
    on_review: EventHandler<()>,
}

component!(LaneColumn);

impl LaneColumn {
    #[track_caller]
    pub fn new(
        lane: &'static Lane,
        tasks: Vec<BoardTask>,
        group: TravelGroup,
        run: RunSnapshot,
    ) -> Self {
        Self {
            key: Key::here(),
            lane,
            tasks,
            placement: String::new(),
            group,
            run,
            focus_agent_id: None,
            on_review: Callback::new(|_| {}),
        }
    }

    pub fn placement(mut self, placement: impl Into<String>) -> Self {
        self.placement = placement.into();
        self
    }

    pub fn focus_agent_id(mut self, focus_agent_id: Option<String>) -> Self {
        self.focus_agent_id = focus_agent_id;
        self
    }

    pub fn on_review(mut self, on_review: impl Fn(()) + 'static) -> Self {
        self.on_review = Callback::new(on_review);
        self
    }
}

impl RenderOnce for LaneColumn {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            lane,
            tasks,
            placement,
            group,
            run,
            focus_agent_id,
            on_review,
            ..
        } = self;

        let should_reduce_motion = use_prefers_reduced_motion(window, cx);
        let reduce = should_reduce_motion();
        let travel = spring_of(reduce);
        let slide = use_layout_slide(window, cx);
        slide.follow(&placement, &travel, reduce);
        let count = tasks.len();
        let is_empty = count == 0;
        let focus = focus_agent_id.as_deref();

        div()
            .look(lane_look())
            .child(
                div()
                    .look(lane_title_look())
                    .child(lane.label)
                    .child(MotionNumber::new().value(count as f64)),
            )
            .child(
                div()
                    .look(Look::new().flex().flex_col().gap_1p5())
                    .role(Role::List)
                    .children(tasks.iter().map(|task| {
                        TaskCard::new(
                            task.clone(),
                            owner_of(&run, task),
                            step_timespan_of(&run, &task.id),
                            group,
                        )
                        .key(task.id.clone())
                        .is_dimmed(is_dimmed_by(focus, task.owner_id.value()))
                        .on_review({
                            let on_review = on_review.clone();
                            move |event| on_review.call(event)
                        })
                    })),
            )
            .when(is_empty, |parent| {
                parent.child(
                    div()
                        .look(
                            Look::new()
                                .text_color(theme().muted_foreground)
                                .px_1p5()
                                .pb_1()
                                .text_xs()
                                .line_height(rems(1.0)),
                        )
                        .child(lane.empty_line),
                )
            })
    }
}

pub struct Board {
    key: Key,
    run: RunSnapshot,
    focus_agent_id: Option<String>,
    on_review: EventHandler<()>,
    look: Look,
}

component!(Board);

#[allow(dead_code)]
impl Board {
    #[track_caller]
    pub fn new(run: RunSnapshot) -> Self {
        Self {
            key: Key::here(),
            run,
            focus_agent_id: None,
            on_review: Callback::new(|_| {}),
            look: Look::new(),
        }
    }

    pub fn focus_agent_id(mut self, focus_agent_id: Option<String>) -> Self {
        self.focus_agent_id = focus_agent_id;
        self
    }

    pub fn on_review(mut self, on_review: impl Fn(()) + 'static) -> Self {
        self.on_review = Callback::new(on_review);
        self
    }

    pub fn look(mut self, look: Look) -> Self {
        self.look = look;
        self
    }
}

impl RenderOnce for Board {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            run,
            focus_agent_id,
            on_review,
            look,
            ..
        } = self;

        let group = use_travel_group(window, cx);
        let tasks = board_of(&run);
        let placement = placement_of(&tasks);
        let is_empty = tasks.is_empty();
        let panel_look = cn([Look::new().container(), look]);

        Panel::new()
            .look(panel_look)
            .panel("board")
            .title("Board")
            .when(is_empty, |parent| {
                parent.child(
                    div()
                        .look(
                            Look::new()
                                .text_color(theme().muted_foreground)
                                .py_6()
                                .text_center()
                                .text_xs()
                                .line_height(rems(1.0)),
                        )
                        .child("The plan shows here as soon as the coordinator has made it."),
                )
            })
            .when(!is_empty, |parent| {
                parent.child(
                    div()
                        .look(
                            Look::new()
                                .grid()
                                .grid_cols(1)
                                .gap_2()
                                .at_container(px(512.0), |look| look.grid_cols(2))
                                .at_container(px(768.0), |look| look.grid_cols(4)),
                        )
                        .children(LANES.iter().map(|lane| {
                            LaneColumn::new(lane, tasks_in(&tasks, lane.id), group, run.clone())
                                .key(lane.label)
                                .placement(placement.clone())
                                .focus_agent_id(focus_agent_id.clone())
                                .on_review({
                                    let on_review = on_review.clone();
                                    move |event| on_review.call(event)
                                })
                        })),
                )
            })
    }
}
