use dioxus::prelude::*;
use ndekoui_dioxus::motion::{
    TravelGroup, use_layout_slide, use_position_travel, use_travel_group,
};
use ndekoui_dioxus::{cn, use_prefers_reduced_motion};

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

const LANE: &str =
    "bg-foreground/[0.03] dark:bg-foreground/[0.05] flex min-w-0 flex-col gap-1.5 rounded-lg p-1.5";

const LANE_TITLE: &str =
    "text-muted-foreground flex h-6 items-center gap-1.5 px-1.5 text-xs font-medium";

const CARD: &str = "bg-card hairline-ring ring-border dark:bg-foreground/[0.06] flex flex-col gap-2 rounded-lg p-2.5 shadow-[0_1px_2px_rgb(0_0_0/0.04)] transition-opacity duration-200";

const TITLE: &str = "text-[13px] leading-snug font-medium";

#[derive(PartialEq)]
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

fn dim_of(is_dimmed: bool) -> &'static str {
    if is_dimmed {
        return "opacity-40";
    }
    ""
}

fn is_dimmed_by(focus: Option<&str>, id: &str) -> bool {
    let Some(focus) = focus else {
        return false;
    };
    focus != id
}

fn skipped_tone_of(is_skipped: bool) -> &'static str {
    if is_skipped {
        return "text-muted-foreground line-through";
    }
    ""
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

#[component]
fn TaskClock(lane: LaneId, timespan: Timespan) -> Element {
    if lane == LaneId::Running {
        return rsx! {
            LiveDuration {
                item: timespan,
                is_running: true,
                class: "text-muted-foreground text-xs",
            }
        };
    }
    if lane == LaneId::Done {
        let text = done_text_of(timespan);
        return rsx! {
            span { class: "text-muted-foreground text-xs tabular-nums", "{text}" }
        };
    }
    rsx! {}
}

/// A card keeps its layout id when it changes lane, so it travels from
/// where it was drawn to its new place.
#[component]
fn TaskCard(
    task: BoardTask,
    owner: RunAgent,
    timespan: Timespan,
    is_dimmed: bool,
    group: TravelGroup,
    on_review: EventHandler<()>,
) -> Element {
    let should_reduce_motion = use_prefers_reduced_motion();
    let reduce = should_reduce_motion();
    let travel = spring_of(reduce);
    let card_group = group.part(&task.id);
    let moved = use_position_travel(card_group, travel);
    let is_skipped = task.status == StepStatus::Skipped;
    let is_needs = task.lane == LaneId::Needs;
    let title_class = cn(&[TITLE, skipped_tone_of(is_skipped)]);
    let card_class = cn(&[CARD, dim_of(is_dimmed)]);

    rsx! {
        li {
            "data-ndekoui-travel": moved.mark(),
            onmounted: move |event| moved.on_mounted(event),
            div { class: card_class,
                p { class: title_class, "{task.title}" }
                div { class: "flex items-center gap-2 text-xs",
                    AgentTile {
                        name: owner.name.clone(),
                        series: owner.series,
                        size: MeshTileSize::Sm,
                    }
                    span { class: "text-muted-foreground min-w-0 flex-1 truncate", "{owner.name}" }
                    TaskClock { lane: task.lane, timespan }
                    if is_skipped {
                        Badge { variant: BadgeVariant::Secondary, "Skipped" }
                    }
                }
                if is_needs {
                    div { class: "flex items-center gap-2",
                        Badge { variant: BadgeVariant::Warning, "Waiting on you" }
                        Button {
                            r#type: "button",
                            size: ButtonSize::Sm,
                            variant: ButtonVariant::Outline,
                            onclick: move |_| on_review.call(()),
                            class: "ms-auto",
                            "Review"
                        }
                    }
                }
            }
        }
    }
}

#[component]
fn LaneColumn(
    lane: &'static Lane,
    tasks: Vec<BoardTask>,
    /// Where every task sits: the cards that stay in the lane slide when it
    /// changes.
    placement: String,
    group: TravelGroup,
    run: RunSnapshot,
    #[props(!optional)] focus_agent_id: Option<String>,
    on_review: EventHandler<()>,
) -> Element {
    let should_reduce_motion = use_prefers_reduced_motion();
    let reduce = should_reduce_motion();
    let travel = spring_of(reduce);
    let slide = use_layout_slide();
    slide.follow(&placement, &travel, reduce);
    let count = tasks.len();
    let is_empty = count == 0;
    let focus = focus_agent_id.as_deref();

    rsx! {
        section { class: LANE,
            h3 { class: LANE_TITLE,
                "{lane.label}"
                MotionNumber { value: count as f64 }
            }
            ul {
                "data-ndekoui-slide": slide.mark(),
                onmounted: move |event| slide.on_mounted(event),
                class: "flex flex-col gap-1.5",
                for task in tasks.iter() {
                    TaskCard {
                        key: "{task.id}",
                        task: task.clone(),
                        owner: owner_of(&run, task),
                        timespan: step_timespan_of(&run, &task.id),
                        is_dimmed: is_dimmed_by(focus, task.owner_id.value()),
                        group,
                        on_review,
                    }
                }
            }
            if is_empty {
                p { class: "text-muted-foreground px-1.5 pb-1 text-xs", "{lane.empty_line}" }
            }
        }
    }
}

/// The plan as a board: each step in the lane of where it stands, and a
/// card that changes lane travels there.
#[component]
pub fn Board(
    run: RunSnapshot,
    #[props(!optional)] focus_agent_id: Option<String>,
    on_review: EventHandler<()>,
    class: &'static str,
) -> Element {
    let group = use_travel_group();
    let tasks = board_of(&run);
    let placement = placement_of(&tasks);
    let is_empty = tasks.is_empty();
    let panel_class = cn(&["@container", class]);

    rsx! {
        Panel { panel: "board", title: "Board", class: panel_class,
            if is_empty {
                p { class: "text-muted-foreground py-6 text-center text-xs",
                    "The plan shows here as soon as the coordinator has made it."
                }
            }
            if !is_empty {
                div { class: "grid grid-cols-1 gap-2 @lg:grid-cols-2 @3xl:grid-cols-4",
                    for lane in LANES.iter() {
                        LaneColumn {
                            key: "{lane.label}",
                            lane,
                            tasks: tasks_in(&tasks, lane.id),
                            placement: placement.clone(),
                            group,
                            run: run.clone(),
                            focus_agent_id: focus_agent_id.clone(),
                            on_review,
                        }
                    }
                }
            }
        }
    }
}
