use leptos::ev::MouseEvent;
use leptos::prelude::*;
use ndekoui_leptos::motion::{
    LayoutSlide, TravelGroup, use_layout_slide, use_position_travel, use_travel_group,
};
use ndekoui_leptos::{cn, use_prefers_reduced_motion};

use crate::components::core::motion_number::MotionNumber;
use crate::components::lib::agent_run::{
    PlanStep, RunSnapshot, StepStatus, Timespan, elapsed_of, format_duration,
};
use crate::components::lib::motion_presets::spring_of;
use crate::components::ui::badge::{Badge, BadgeVariant};
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::live_duration::LiveDuration;
use crate::components::ui::mesh_tile::MeshTileSize;

use super::agent_parts::AgentTile;
use super::model::{BoardTask, LaneId, agent_copy_of, board_of, placement_of};
use super::panel::Panel;

const LANE: &str =
    "bg-foreground/[0.03] dark:bg-foreground/[0.05] flex min-w-0 flex-col gap-1.5 rounded-lg p-1.5";

const LANE_TITLE: &str =
    "text-muted-foreground flex h-6 items-center gap-1.5 px-1.5 text-xs font-medium";

const CARD: &str = "bg-card hairline-ring ring-border dark:bg-foreground/[0.06] flex flex-col gap-2 rounded-lg p-2.5 shadow-[0_1px_2px_rgb(0_0_0/0.04)] transition-opacity duration-200";

const TITLE: &str = "text-[13px] leading-snug font-medium";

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

fn done_text_of(timespan: Timespan) -> String {
    let ended_at = timespan.ended_at.unwrap_or(0.0);
    let elapsed = elapsed_of(timespan, ended_at);
    format_duration(elapsed)
}

fn task_clock_of(lane: LaneId, timespan: Signal<Timespan>) -> AnyView {
    if lane == LaneId::Running {
        return view! {
            <LiveDuration item=timespan is_running=true class="text-muted-foreground text-xs" />
        }
        .into_any();
    }
    if lane == LaneId::Done {
        let text = move || done_text_of(timespan.get());
        return view! { <span class="text-muted-foreground text-xs tabular-nums">{text}</span> }
            .into_any();
    }
    ().into_any()
}

/// A card keeps its layout id when it changes lane, so it travels from
/// where it was drawn to its new place.
#[component]
fn TaskCard(
    task: BoardTask,
    run: Signal<RunSnapshot>,
    focus_agent_id: Signal<Option<String>>,
    group: TravelGroup,
    on_review: Callback<()>,
) -> impl IntoView {
    let should_reduce_motion = use_prefers_reduced_motion();
    let travel = Signal::derive(move || spring_of(should_reduce_motion.get()));
    let card_group = group.part(&task.id);
    let moved = use_position_travel(card_group, travel);
    let owner_id = task.owner_id;
    let owner = Memo::new(move |_| run.with(|run| agent_copy_of(run, owner_id)));
    let name = Memo::new(move |_| owner.with(|owner| owner.name.clone()));
    let series = Memo::new(move |_| owner.with(|owner| owner.series));
    let step_id = task.id.clone();
    let timespan = Signal::derive(move || run.with(|run| step_timespan_of(run, &step_id)));
    let is_skipped = task.status == StepStatus::Skipped;
    let is_needs = task.lane == LaneId::Needs;
    let title_class = cn(&[TITLE, skipped_tone_of(is_skipped)]);
    let card_class = move || {
        let is_dimmed =
            focus_agent_id.with(|focus| is_dimmed_by(focus.as_deref(), owner_id.value()));
        cn(&[CARD, dim_of(is_dimmed)])
    };
    let clock = task_clock_of(task.lane, timespan);
    let review = move |_: MouseEvent| on_review.run(());
    let skipped_badge = is_skipped.then(|| {
        view! { <Badge variant=BadgeVariant::Secondary>"Skipped"</Badge> }
    });
    let needs_row = is_needs.then(|| {
        view! {
            <div class="flex items-center gap-2">
                <Badge variant=BadgeVariant::Warning>"Waiting on you"</Badge>
                <Button
                    r#type="button"
                    size=ButtonSize::Sm
                    variant=ButtonVariant::Outline
                    on_click=review
                    class="ms-auto"
                >
                    "Review"
                </Button>
            </div>
        }
    });

    view! {
        <li node_ref=moved.node()>
            <div class=card_class>
                <p class=title_class>{task.title}</p>
                <div class="flex items-center gap-2 text-xs">
                    <AgentTile name=name series=series size=MeshTileSize::Sm />
                    <span class="text-muted-foreground min-w-0 flex-1 truncate">
                        {move || name.get()}
                    </span>
                    {clock}
                    {skipped_badge}
                </div>
                {needs_row}
            </div>
        </li>
    }
}

#[component]
fn LaneColumn(
    lane: &'static Lane,
    tasks: Signal<Vec<BoardTask>>,
    /// Slides the cards that stay in the lane when the tasks change places.
    slide: LayoutSlide,
    group: TravelGroup,
    run: Signal<RunSnapshot>,
    focus_agent_id: Signal<Option<String>>,
    on_review: Callback<()>,
) -> impl IntoView {
    let in_lane = Memo::new(move |_| tasks.with(|tasks| tasks_in(tasks, lane.id)));
    let count = Memo::new(move |_| in_lane.with(Vec::len));
    let count_value = Signal::derive(move || count.get() as f64);
    let is_empty = move || count.get() == 0;

    view! {
        <section class=LANE>
            <h3 class=LANE_TITLE>{lane.label} <MotionNumber value=count_value /></h3>
            <ul node_ref=slide.node() class="flex flex-col gap-1.5">
                <For each=move || in_lane.get() key=|task| task.id.clone() let:task>
                    <TaskCard
                        task=task
                        run=run
                        focus_agent_id=focus_agent_id
                        group=group
                        on_review=on_review
                    />
                </For>
            </ul>
            <Show when=is_empty>
                <p class="text-muted-foreground px-1.5 pb-1 text-xs">{lane.empty_line}</p>
            </Show>
        </section>
    }
}

fn lane_columns_of(
    tasks: Signal<Vec<BoardTask>>,
    slides: [LayoutSlide; 4],
    group: TravelGroup,
    run: Signal<RunSnapshot>,
    focus_agent_id: Signal<Option<String>>,
    on_review: Callback<()>,
) -> Vec<AnyView> {
    let mut columns = Vec::new();
    for (lane, slide) in LANES.iter().zip(slides) {
        let column = view! {
            <LaneColumn
                lane=lane
                tasks=tasks
                slide=slide
                group=group
                run=run
                focus_agent_id=focus_agent_id
                on_review=on_review
            />
        };
        columns.push(column.into_any());
    }
    columns
}

/// The plan as a board: each step in the lane of where it stands, and a
/// card that changes lane travels there.
#[component]
pub fn Board(
    #[prop(into)] run: Signal<RunSnapshot>,
    #[prop(into)] focus_agent_id: Signal<Option<String>>,
    on_review: Callback<()>,
    class: &'static str,
) -> impl IntoView {
    let should_reduce_motion = use_prefers_reduced_motion();
    let group = use_travel_group();
    let slides: [LayoutSlide; 4] = std::array::from_fn(|_| use_layout_slide());
    let first = run.with_untracked(board_of);
    let first_placement = placement_of(&first);
    let tasks = RwSignal::new(first);
    let drawn_placement = StoredValue::new(first_placement);
    // Effects run after mount, and never on the server. When the tasks
    // change places, the lanes are measured before the page shows it, then
    // the cards that stay slide there.
    Effect::new(move |_| {
        let next = run.with(board_of);
        let next_placement = placement_of(&next);
        let is_new_placement = drawn_placement.with_value(|drawn| *drawn != next_placement);
        if is_new_placement {
            let reduce = should_reduce_motion.get_untracked();
            let spring = spring_of(reduce);
            for slide in slides {
                slide.slide_on_change(spring, reduce);
            }
            drawn_placement.set_value(next_placement);
        }
        tasks.set(next);
    });
    let tasks: Signal<Vec<BoardTask>> = Signal::from(tasks);
    let has_tasks = move || tasks.with(|tasks| !tasks.is_empty());
    let panel_class = cn(&["@container", class]);
    let no_plan = || {
        view! {
            <p class="text-muted-foreground py-6 text-center text-xs">
                "The plan shows here as soon as the coordinator has made it."
            </p>
        }
    };

    view! {
        <Panel panel="board" title="Board" class=panel_class>
            <Show when=has_tasks fallback=no_plan>
                <div class="grid grid-cols-1 gap-2 @lg:grid-cols-2 @3xl:grid-cols-4">
                    {lane_columns_of(tasks, slides, group, run, focus_agent_id, on_review)}
                </div>
            </Show>
        </Panel>
    }
}
