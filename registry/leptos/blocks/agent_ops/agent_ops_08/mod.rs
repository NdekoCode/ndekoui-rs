pub mod data;
pub mod lane;
pub mod session;
pub mod task_card;

use leptos::html::Div;
use leptos::prelude::*;
use leptos::wasm_bindgen::JsCast;
use leptos::web_sys::HtmlElement;
use ndekoui_leptos::cn;
use ndekoui_leptos::dnd::{
    Activation, CollisionArgs, DEFAULT_DROP_ANIMATION, DndContext, DragEvent, DragOverlay,
    DropAnimation, Sensors, pointer_within,
};
use ndekoui_leptos::motion::{LayoutSlide, use_layout_slide, use_travel_group};
use ndekoui_leptos::{use_id, use_prefers_reduced_motion};

use crate::components::hooks::use_session::use_session;
use crate::components::hooks::use_timeouts::use_timeouts;
use crate::components::lib::agent_run::format_cost;
use crate::components::lib::demonstration::spoken_unless;
use crate::components::lib::motion_presets::spring_of;
use crate::components::ui::badge::{Badge, BadgeVariant};
use crate::components::ui::live_duration::ClockGate;
use crate::components::ui::live_region::LiveRegion;
use crate::components::ui::replay_button::ReplayButton;

use self::data::{LANES, LaneId, RUN_TITLE, lane_id_of, lane_label_of, task_id_of};
use self::lane::BoardLane;
use self::session::{
    BoardAction, BoardState, LastMove, REWORK_MS, REWORK_USD, placement_of, session, task_by_id,
};
use self::task_card::{CARD_SURFACE, TaskCardBody};

const SENSORS: Sensors = Sensors {
    mouse: Activation::Distance(4.0),
    touch: Activation::Delay {
        delay_ms: 180,
        tolerance: 6.0,
    },
    keyboard: None,
};

const GRID: &str = "grid grid-cols-1 gap-6 @3xl:min-h-[30rem] @3xl:grid-cols-3 @3xl:gap-3";

fn total_cost_of(state: &BoardState) -> f64 {
    let mut total = 0.0;
    for task in &state.tasks {
        total += task.cost_usd;
    }
    total
}

fn tasks_word_of(count: usize) -> String {
    if count == 1 {
        return "1 task".to_string();
    }
    format!("{count} tasks")
}

fn meta_of(state: &BoardState) -> String {
    let tasks_word = tasks_word_of(state.tasks.len());
    let total = total_cost_of(state);
    let total_cost = format_cost(total);
    format!("{tasks_word} · {total_cost} so far")
}

fn move_line_of(last_move: Option<LastMove>) -> String {
    let Some(last_move) = last_move else {
        return String::new();
    };
    let label = lane_label_of(last_move.lane);
    format!("{} moved to {label}", last_move.title)
}

/// The drop glides the card to its new place; reduced motion puts it there
/// at once.
fn drop_animation_of(should_reduce_motion: bool) -> Option<DropAnimation> {
    if should_reduce_motion {
        return None;
    }
    Some(DEFAULT_DROP_ANIMATION)
}

fn focus_in(root: NodeRef<Div>, selector: &str) {
    let Some(root) = root.get_untracked() else {
        return;
    };
    let Ok(Some(target)) = root.query_selector(selector) else {
        return;
    };
    let Ok(target) = target.dyn_into::<HtmlElement>() else {
        return;
    };
    let _ = target.focus();
}

/// Focuses the element `selector` finds in the block, once the page has
/// drawn the change.
fn focus_later(root: NodeRef<Div>, selector: String) {
    request_animation_frame(move || focus_in(root, &selector));
}

/// The copy of the dragged card that follows the pointer.
fn overlay_of(board: RwSignal<BoardState>, id: &str) -> Option<AnyView> {
    let task = board.with_untracked(|board| task_by_id(board, id).cloned());
    let task = task?;
    let class = cn(&[CARD_SURFACE, "cursor-grabbing"]);
    let card = view! {
        <div class=class>
            <TaskCardBody task=task is_overlay=true />
        </div>
    };
    Some(card.into_any())
}

/// A board of an agent run: tasks wait in Running, Needs review and Done.
/// A person approves or sends back a task, drags a card to another lane or
/// moves it from its menu, and an agent reworks a task sent back.
#[component]
pub fn AgentOps08() -> impl IntoView {
    let session = use_session::<Div, _, _>(session());
    let state = session.state;
    let act = session.act;
    let pressed = session.pressed;
    let is_autoplaying = session.is_autoplaying;
    let is_finished = session.is_finished;
    let root = session.node_ref;
    let timeouts = use_timeouts();
    let should_reduce_motion = use_prefers_reduced_motion();
    let group = use_travel_group();
    let dnd_id = use_id();
    let slides: [LayoutSlide; 3] = std::array::from_fn(|_| use_layout_slide());
    let board = RwSignal::new(state.get_untracked());
    let first_placement = board.with_untracked(placement_of);
    let drawn_placement = StoredValue::new(first_placement);
    // Effects run after mount, and never on the server. When the tasks
    // change places, the lanes are measured before the page shows it, then
    // the cards and headers slide there.
    Effect::new(move |_| {
        let next = state.get();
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
        board.set(next);
    });
    let meta = move || board.with(meta_of);
    let message = Signal::derive(move || {
        let line = board.with(|board| move_line_of(board.last_move));
        spoken_unless(is_autoplaying.get(), &line).to_string()
    });
    let can_replay = Signal::derive(move || {
        let has_finished = is_finished.get();
        let is_demonstrating = is_autoplaying.get();
        has_finished && !is_demonstrating
    });
    let drop_animation = Signal::derive(move || {
        let reduce = should_reduce_motion.get();
        drop_animation_of(reduce)
    });
    // An agent takes a task that came back to Running, reworks it and asks
    // again.
    let rework_if_running = move |id: &'static str, lane: LaneId| {
        if lane != LaneId::Running {
            return;
        }
        let resubmit = move || act.run(BoardAction::Submitted(id, REWORK_USD));
        timeouts.schedule(resubmit, REWORK_MS);
    };
    let approve = Callback::new(move |id: &'static str| act.run(BoardAction::Approved(id)));
    let send_back = Callback::new(move |(id, note): (&'static str, String)| {
        act.run(BoardAction::SentBack(id, note));
        rework_if_running(id, LaneId::Running);
    });
    let move_task = Callback::new(move |(id, to): (&'static str, LaneId)| {
        act.run(BoardAction::Moved(id, to));
        rework_if_running(id, to);
        let selector = format!("[data-card-menu=\"{id}\"]");
        focus_later(root, selector);
    });
    let end_drag = move |event: DragEvent| {
        let Some(over) = event.over else {
            return;
        };
        let Some(to) = lane_id_of(&over.id) else {
            return;
        };
        let Some(id) = task_id_of(&event.active) else {
            return;
        };
        act.run(BoardAction::Dropped(id, to));
        rework_if_running(id, to);
    };
    let collision = Callback::new(|args: CollisionArgs| pointer_within(&args));
    let lanes = move || {
        let lanes = LANES.iter().zip(slides);
        let lanes = lanes.map(|(lane, slide)| {
            view! {
                <BoardLane
                    lane=lane
                    board=board
                    slide=slide
                    group=group
                    pressed=pressed
                    on_approve=approve
                    on_send_back=send_back
                    on_move=move_task
                />
            }
        });
        lanes.collect_view()
    };

    view! {
        <ClockGate is_active=session.is_in_view>
            <div node_ref=root class="bg-background text-foreground @container min-h-dvh w-full">
                <div class="mx-auto flex max-w-5xl flex-col gap-4 p-4 @3xl:gap-5 @3xl:p-8">
                    <header class="flex flex-wrap items-center gap-x-3 gap-y-2">
                        <div class="flex min-w-0 flex-1 flex-col gap-0.5">
                            <h1 class="text-lg font-semibold text-balance">{RUN_TITLE}</h1>
                            <p class="text-muted-foreground flex flex-wrap items-center gap-x-2 gap-y-1 text-xs tabular-nums">
                                {meta}
                                <Badge variant=BadgeVariant::Secondary>"Illustrative"</Badge>
                            </p>
                        </div>
                        <ReplayButton
                            is_shown=can_replay
                            on_replay=session.restart
                            label="Replay the run"
                        />
                    </header>

                    <DndContext
                        id=dnd_id
                        sensors=SENSORS
                        collision=collision
                        on_drag_end=end_drag
                    >
                        <div class=GRID>{lanes}</div>
                        <DragOverlay drop_animation=drop_animation let:id>
                            {overlay_of(board, &id)}
                        </DragOverlay>
                    </DndContext>
                </div>
                <LiveRegion message=message />
            </div>
        </ClockGate>
    }
}
