use leptos::ev;
use leptos::html::Button;
use leptos::prelude::*;
use leptos::wasm_bindgen::JsCast;
use leptos::web_sys::{Element, HtmlElement};
use ndekoui_leptos::icons::{ChevronDownIcon, ChevronUpIcon, GripVerticalIcon};
use ndekoui_leptos::motion::{
    DragAxis, DragDirection, DragOptions, Point, ReorderKeyAction, ReorderKeyPress, Transition,
    reorder_key_action, use_drag, use_layout_slide,
};
use ndekoui_leptos::{cn, use_prefers_reduced_motion};

use super::parts::people::person_of;
use super::parts::subtask_data::{Subtask, first_subtasks, key_of};
use super::parts::subtask_parts::{PersonAvatar, StatusGlyph, spoken_text_of};

const FIRST_COUNT: usize = 5;

const ROW_TRANSITION: Transition = Transition::spring(0.3, 0.0);

const NO_TRANSITION: Transition = Transition::Instant;

const STEP_BUTTON: &str = "text-muted-foreground hover:bg-foreground/5 hover:text-foreground focus-visible:ring-ring/25 inline-flex size-6 cursor-pointer items-center justify-center rounded-md outline-none focus-visible:ring-[3px] disabled:pointer-events-none disabled:opacity-30";

const GRIP_BUTTON: &str = "text-muted-foreground hover:bg-foreground/5 hover:text-foreground focus-visible:ring-ring/25 inline-flex h-7 w-5 shrink-0 cursor-grab touch-none items-center justify-center rounded-md outline-none focus-visible:ring-[3px] active:cursor-grabbing";

const ROW: &str = "group/row bg-card relative flex h-10 items-center gap-2 rounded-lg ps-1 pe-1.5";

const DRAGGED_ROW: &str = "surface-raised z-10";

/// The list runs down the page, where the writing direction turns no
/// arrow round.
const IS_RIGHT_TO_LEFT: bool = false;

/// The button of a row that keeps the focus after a move.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Control {
    Grip,
    Up,
    Down,
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct FocusTarget {
    id: String,
    control: Control,
}

fn row_transition_of(should_reduce_motion: bool) -> Transition {
    if should_reduce_motion {
        return NO_TRANSITION;
    }
    ROW_TRANSITION
}

/// The list with the item at `index` moved to `target`.
fn moved(subtasks: &[Subtask], index: usize, target: usize) -> Vec<Subtask> {
    let mut next = subtasks.to_vec();
    let item = next.remove(index);
    next.insert(target, item);
    next
}

/// Where the item at `index` goes one `step` on, inside the list.
fn target_of(index: usize, step: isize, length: usize) -> Option<usize> {
    let target = index.checked_add_signed(step)?;
    let is_inside = target < length;
    is_inside.then_some(target)
}

fn step_of_key(key: &str) -> isize {
    match key {
        "ArrowUp" => -1,
        "ArrowDown" => 1,
        _ => 0,
    }
}

fn index_of(subtasks: &[Subtask], id: &str) -> Option<usize> {
    subtasks.iter().position(|subtask| subtask.id == id)
}

/// Where the row stands, from 0.
fn position_of(subtasks: &[Subtask], id: &str) -> usize {
    let found = index_of(subtasks, id);
    found.unwrap_or_default()
}

/// A dragged item stays above the others until it is back in its place,
/// as `Reorder.Item` raises it.
fn z_index_of(offset: Point) -> &'static str {
    let is_away = offset != Point { x: 0.0, y: 0.0 };
    if is_away {
        return "1";
    }
    "unset"
}

/// The row the tab key stops on: the one focused last, or the first one
/// while none was, as `Reorder.Group` keeps it.
fn tab_stop_of(subtasks: &[Subtask], active: Option<&str>) -> Option<String> {
    let is_listed = |id: &&str| index_of(subtasks, id).is_some();
    let focused = active.filter(is_listed);
    let first = subtasks.first().map(|subtask| subtask.id.as_str());
    let stop = focused.or(first);
    stop.map(str::to_owned)
}

fn tab_index_of(is_tab_stop: bool) -> &'static str {
    if is_tab_stop {
        return "0";
    }
    "-1"
}

/// The row a key was pressed on.
fn row_of(event: &ev::KeyboardEvent) -> Option<HtmlElement> {
    let target = event.current_target()?;
    target.dyn_into::<HtmlElement>().ok()
}

fn sibling_of(row: &HtmlElement, is_before: bool) -> Option<Element> {
    if is_before {
        return row.previous_element_sibling();
    }
    row.next_element_sibling()
}

/// Carries the focus to the row next to `row` that stands at `target`.
fn focus_neighbour(row: &HtmlElement, index: usize, target: usize) {
    let is_before = target < index;
    let Some(neighbour) = sibling_of(row, is_before) else {
        return;
    };
    let Ok(neighbour) = neighbour.dyn_into::<HtmlElement>() else {
        return;
    };
    let _ = neighbour.focus();
}

fn dragged_class_of(is_dragging: bool) -> &'static str {
    if is_dragging {
        return DRAGGED_ROW;
    }
    ""
}

/// Focuses the wanted button of a row, or its grip when the wanted one is
/// disabled.
fn focus_control(wanted: NodeRef<Button>, grip: NodeRef<Button>) {
    let button = wanted.get_untracked();
    let enabled = button.filter(|button| !button.disabled());
    if let Some(button) = enabled {
        let _ = button.focus();
        return;
    }
    let Some(grip) = grip.get_untracked() else {
        return;
    };
    let _ = grip.focus();
}

#[component]
fn ReorderRow(
    subtask: Subtask,
    subtasks: RwSignal<Vec<Subtask>>,
    focus_target: RwSignal<Option<FocusTarget>>,
    active: RwSignal<Option<String>>,
    tab_stop: Memo<Option<String>>,
    on_move: Callback<(isize, Control)>,
    on_reorder: Callback<(usize, usize)>,
) -> impl IntoView {
    let id = subtask.id.clone();
    let title = subtask.title.clone();
    let index = Memo::new(move |_| subtasks.with(|all| position_of(all, &id)));
    let total = Memo::new(move |_| subtasks.with(Vec::len));
    let is_first = move || index.get() == 0;
    let is_last = move || index.get() + 1 == total.get();
    let drag = use_drag(DragOptions {
        snaps_to_origin: true,
        listens: false,
        reorders: true,
        on_reorder: Some(on_reorder),
        ..DragOptions::new(Some(DragDirection::Y))
    });
    let grip_ref = NodeRef::<Button>::new();
    let up_ref = NodeRef::<Button>::new();
    let down_ref = NodeRef::<Button>::new();
    let row_id = subtask.id.clone();
    // Runs after each move, as the order changes the buttons' places.
    Effect::new(move |_| {
        subtasks.track();
        let Some(target) = focus_target.get() else {
            return;
        };
        let is_this_row = target.id == row_id;
        if !is_this_row {
            return;
        }
        let wanted = match target.control {
            Control::Grip => grip_ref,
            Control::Up => up_ref,
            Control::Down => down_ref,
        };
        request_animation_frame(move || focus_control(wanted, grip_ref));
    });
    let handle_grip_key_down = move |event: ev::KeyboardEvent| {
        let key = event.key();
        let step = step_of_key(&key);
        let is_other_key = step == 0;
        if is_other_key {
            return;
        }
        event.prevent_default();
        on_move.run((step, Control::Grip));
    };
    // Where the row stood when Space grabbed it, for Escape to put it back.
    let grabbed_at = StoredValue::new(None::<usize>);
    // A row moved by its keys leaves the page for a moment: that blur
    // keeps it grabbed.
    let is_moving = StoredValue::new(false);
    let move_row = move |row: HtmlElement, at: usize, target: usize| {
        is_moving.set_value(true);
        on_reorder.run((at, target));
        request_animation_frame(move || {
            let _ = row.focus();
            is_moving.set_value(false);
        });
    };
    let handle_row_key_down = move |event: ev::KeyboardEvent| {
        let is_on_row = event.target() == event.current_target();
        let is_taken = event.default_prevented();
        let is_left_alone = !is_on_row || is_taken;
        if is_left_alone {
            return;
        }
        let Some(row) = row_of(&event) else {
            return;
        };
        let key = event.key();
        let is_alt = event.alt_key();
        let is_control = event.ctrl_key();
        let is_meta = event.meta_key();
        let has_modifier = is_alt || is_control || is_meta;
        let grabbed = grabbed_at.get_value();
        let press = ReorderKeyPress {
            key: &key,
            has_modifier,
            is_repeat: event.repeat(),
            is_grabbed: grabbed.is_some(),
            is_right_to_left: IS_RIGHT_TO_LEFT,
        };
        let at = index.get_untracked();
        let length = total.get_untracked();
        let action = reorder_key_action(press, DragAxis::Y, at, length);
        match action {
            ReorderKeyAction::Pass => return,
            ReorderKeyAction::Hold => {}
            ReorderKeyAction::Grab => grabbed_at.set_value(Some(at)),
            ReorderKeyAction::Drop => grabbed_at.set_value(None),
            ReorderKeyAction::Restore => {
                grabbed_at.set_value(None);
                let from = grabbed.unwrap_or(at);
                let has_moved = from != at;
                if has_moved {
                    move_row(row, at, from);
                }
            }
            ReorderKeyAction::Move(target) => move_row(row, at, target),
            ReorderKeyAction::Focus(target) => focus_neighbour(&row, at, target),
        }
        event.prevent_default();
    };
    let focus_id = subtask.id.clone();
    let handle_focus_in = move |_: ev::FocusEvent| active.set(Some(focus_id.clone()));
    let handle_focus_out = move |_: ev::FocusEvent| {
        let is_held = is_moving.get_value();
        if is_held {
            return;
        }
        grabbed_at.set_value(None);
    };
    let stop_id = subtask.id.clone();
    let tab_index = move || {
        let is_tab_stop = tab_stop.with(|stop| stop.as_deref() == Some(stop_id.as_str()));
        tab_index_of(is_tab_stop)
    };
    let grip_title = title.clone();
    let grip_label = move || {
        let position = index.get() + 1;
        let count = total.get();
        format!(
            "Reorder {grip_title}, position {position} of {count}. Use the up and down arrow keys"
        )
    };
    let up_label = format!("Move {title} up");
    let down_label = format!("Move {title} down");
    let class = move || cn(&[ROW, dragged_class_of(drag.is_dragging())]);
    let assignee = subtask.assignee_id.map(person_of);
    view! {
        <li
            node_ref=drag.node()
            class=class
            style:z-index=move || z_index_of(drag.offset())
            style:transform="none"
            tabindex=tab_index
            on:keydown=handle_row_key_down
            on:focusin=handle_focus_in
            on:focusout=handle_focus_out
        >
            <button
                type="button"
                node_ref=grip_ref
                on:pointerdown=move |event: ev::PointerEvent| drag.start(&event)
                on:keydown=handle_grip_key_down
                aria-label=grip_label
                class=GRIP_BUTTON
            >
                <GripVerticalIcon class="size-4" />
            </button>
            <StatusGlyph status=subtask.status />
            <span class="text-muted-foreground w-16 shrink-0 text-xs tabular-nums">
                {key_of(subtask.number)}
            </span>
            <span class="min-w-0 flex-1 truncate text-[13px]">{subtask.title.clone()}</span>
            <span class="flex shrink-0 items-center opacity-0 transition-opacity group-focus-within/row:opacity-100 group-hover/row:opacity-100 pointer-coarse:opacity-100">
                <button
                    type="button"
                    node_ref=up_ref
                    disabled=is_first
                    on:click=move |_| on_move.run((-1, Control::Up))
                    aria-label=up_label
                    class=STEP_BUTTON
                >
                    <ChevronUpIcon class="size-3.5" />
                </button>
                <button
                    type="button"
                    node_ref=down_ref
                    disabled=is_last
                    on:click=move |_| on_move.run((1, Control::Down))
                    aria-label=down_label
                    class=STEP_BUTTON
                >
                    <ChevronDownIcon class="size-3.5" />
                </button>
            </span>
            {assignee.map(|person| view! { <PersonAvatar person=person /> })}
        </li>
    }
}

/// Sub-tasks put in order by dragging their handle, or with its arrow
/// keys and the step buttons; the others slide out of the way.
#[component]
pub fn Subtask03() -> impl IntoView {
    let should_reduce_motion = use_prefers_reduced_motion();
    let subtasks = RwSignal::new(first_subtasks(FIRST_COUNT));
    let announcement = RwSignal::new(String::new());
    let focus_target = RwSignal::new(None::<FocusTarget>);
    let active = RwSignal::new(None::<String>);
    let tab_stop = Memo::new(move |_| {
        let focused = active.get();
        subtasks.with(|all| tab_stop_of(all, focused.as_deref()))
    });
    let slide = use_layout_slide();
    // The rows measure where they stand before the order changes.
    let reorder = Callback::new(move |(index, target): (usize, usize)| {
        let reduce = should_reduce_motion.get_untracked();
        let transition = row_transition_of(reduce);
        slide.slide_on_change(transition, reduce);
        subtasks.update(|current| *current = moved(current, index, target));
    });
    let move_by_step = move |id: String, step: isize, control: Control| {
        let found = subtasks.with_untracked(|all| index_of(all, &id));
        let Some(index) = found else {
            return;
        };
        let length = subtasks.with_untracked(Vec::len);
        let Some(target) = target_of(index, step, length) else {
            return;
        };
        let title = subtasks.with_untracked(|all| all[index].title.clone());
        reorder.run((index, target));
        let position = target + 1;
        focus_target.set(Some(FocusTarget { id, control }));
        announcement.set(format!("{title} moved to position {position} of {length}"));
    };
    view! {
        <section aria-label="Sub-tasks in order" class="w-full max-w-md">
            <header class="flex items-baseline justify-between gap-3 px-2">
                <h3 class="text-sm font-medium">"Sub-tasks"</h3>
                <p class="text-muted-foreground text-xs">"Drag the handle or use its arrow keys"</p>
            </header>
            <ul node_ref=slide.node() class="mt-2 flex flex-col gap-0.5" style="overflow-anchor:none">
                <For
                    each=move || subtasks.get()
                    key=|subtask| subtask.id.clone()
                    children=move |subtask| {
                        let id = subtask.id.clone();
                        let on_move = Callback::new(move |(step, control): (isize, Control)| {
                            move_by_step(id.clone(), step, control);
                        });
                        view! {
                            <ReorderRow
                                subtask=subtask
                                subtasks=subtasks
                                focus_target=focus_target
                                active=active
                                tab_stop=tab_stop
                                on_move=on_move
                                on_reorder=reorder
                            />
                        }
                    }
                />
            </ul>
            <p aria-live="polite" class="sr-only">
                {move || spoken_text_of(announcement.get())}
            </p>
        </section>
    }
}
