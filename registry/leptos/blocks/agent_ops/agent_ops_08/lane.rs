use leptos::prelude::*;
use ndekoui_leptos::cn;
use ndekoui_leptos::dnd::{use_draggable, use_droppable};
use ndekoui_leptos::motion::{LayoutSlide, TravelGroup, use_position_travel};
use ndekoui_leptos::use_prefers_reduced_motion;

use crate::components::core::motion_number::MotionNumber;
use crate::components::lib::motion_presets::spring_of;

use super::data::{Lane, LaneId};
use super::session::{BoardState, Task, task_by_id, tasks_in};
use super::task_card::{TaskCardBody, card_class_of};

const LANE: &str =
    "flex flex-col gap-2 rounded-xl transition-[background-color,box-shadow] duration-150 @3xl:p-2";

const DOT: &str = "size-2 shrink-0 rounded-full";

const COUNT: &str = "bg-foreground/[0.06] text-muted-foreground inline-flex h-5 min-w-5 items-center justify-center rounded-sm px-1.5 text-xs";

const EMPTY_SLOT: &str = "hairline-border text-muted-foreground flex min-h-16 items-center justify-center rounded-lg border-dashed px-3 py-2 text-center text-xs transition-colors duration-150";

const CARD_GRAB: &str = "cursor-grab touch-manipulation select-none active:cursor-grabbing";

fn dot_class_of(lane: LaneId) -> &'static str {
    match lane {
        LaneId::Running => "bg-info",
        LaneId::Review => "bg-warning",
        LaneId::Done => "bg-success",
    }
}

fn tasks_word_of(count: usize) -> &'static str {
    if count == 1 {
        return "task";
    }
    "tasks"
}

/// The ring shows the target at every width; the tray only exists side by
/// side.
fn lane_tone_of(is_target: bool) -> &'static str {
    if is_target {
        return "ring-primary/25 ring-2 @3xl:bg-primary/[0.06]";
    }
    "ring-0 ring-transparent @3xl:bg-foreground/[0.03]"
}

fn slot_tone_of(is_target: bool) -> &'static str {
    if is_target {
        return "border-primary/40";
    }
    "border-foreground/20"
}

/// A card that changes lane keeps its layout id, so it travels to its new
/// place. A card a person dropped takes a new one: it is already where it
/// was let go.
#[component]
fn DraggableCard(
    task: Task,
    #[prop(into)] board: Signal<BoardState>,
    group: TravelGroup,
    #[prop(into)] pressed: Signal<Option<&'static str>>,
    on_approve: Callback<&'static str>,
    on_send_back: Callback<(&'static str, String)>,
    on_move: Callback<(&'static str, LaneId)>,
) -> impl IntoView {
    let should_reduce_motion = use_prefers_reduced_motion();
    let travel = Signal::derive(move || spring_of(should_reduce_motion.get()));
    let id = task.id;
    let layout_id = format!("{id}:{}", task.drops);
    let card_group = group.part(&layout_id);
    let moved = use_position_travel(card_group, travel);
    let draggable = use_draggable(id.to_string());
    let last = StoredValue::new(task);
    // The board's copy of the task, so a cost that rises shows; the last
    // one once the task left the lane.
    let live = Signal::derive(move || {
        let found = board.with(|board| task_by_id(board, id).cloned());
        let Some(found) = found else {
            return last.get_value();
        };
        found
    });
    let card_class = move || {
        let is_dragging = draggable.is_dragging();
        let look = card_class_of(is_dragging);
        cn(&[CARD_GRAB, &look])
    };
    view! {
        <li node_ref=moved.node() class="relative">
            <div
                data-ndekoui-dnd=move || draggable.mark()
                data-ndekoui-dnd-handle=move || draggable.handle_mark()
                class=card_class
            >
                <TaskCardBody
                    task=live
                    pressed=pressed
                    on_approve=on_approve
                    on_send_back=on_send_back
                    on_move=on_move
                />
            </div>
        </li>
    }
}

/// A lane takes a drop anywhere, even when it is empty. On a phone the
/// lanes stack and lose their tray.
#[component]
pub fn BoardLane(
    lane: &'static Lane,
    #[prop(into)] board: Signal<BoardState>,
    /// Slides the cards and the header when the tasks change places.
    slide: LayoutSlide,
    group: TravelGroup,
    #[prop(into)] pressed: Signal<Option<&'static str>>,
    on_approve: Callback<&'static str>,
    on_send_back: Callback<(&'static str, String)>,
    on_move: Callback<(&'static str, LaneId)>,
) -> impl IntoView {
    let lane_id = lane.id.value();
    let droppable = use_droppable(lane_id.to_string());
    let tasks = Memo::new(move |_| board.with(|board| tasks_in(board, lane.id)));
    let count = Signal::derive(move || tasks.with(Vec::len));
    let count_value = Signal::derive(move || count.get() as f64);
    let is_empty = move || count.get() == 0;
    let tasks_word = move || tasks_word_of(count.get());
    let lane_class = move || {
        let is_target = droppable.is_over();
        cn(&[LANE, lane_tone_of(is_target)])
    };
    let slot_class = move || {
        let is_target = droppable.is_over();
        cn(&[EMPTY_SLOT, slot_tone_of(is_target)])
    };
    let dot_class = cn(&[DOT, dot_class_of(lane.id)]);
    view! {
        <section
            data-ndekoui-dnd=move || droppable.mark()
            aria-label=lane.label
            class=lane_class
        >
            <header node_ref=slide.item() class="flex h-8 items-center gap-2 @3xl:px-1">
                <span aria-hidden="true" class=dot_class></span>
                <h2 class="text-[13px] font-medium">{lane.label}</h2>
                <span class=COUNT>
                    <MotionNumber value=count_value />
                    <span class="sr-only">" " {tasks_word}</span>
                </span>
            </header>
            <ul node_ref=slide.node() class="flex flex-col gap-2">
                <For each=move || tasks.get() key=|task| task.id let:task>
                    <DraggableCard
                        task=task
                        board=board
                        group=group
                        pressed=pressed
                        on_approve=on_approve
                        on_send_back=on_send_back
                        on_move=on_move
                    />
                </For>
            </ul>
            <Show when=is_empty>
                <p class=slot_class>{lane.empty_line}</p>
            </Show>
        </section>
    }
}
