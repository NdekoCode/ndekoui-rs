use std::rc::Rc;

use dioxus::prelude::*;
use ndekoui_dioxus::icons::{ChevronDownIcon, ChevronUpIcon, GripVerticalIcon};
use ndekoui_dioxus::motion::{
    DragAxis, DragDirection, DragOptions, Point, ReorderKeyAction, ReorderKeyPress, Transition,
    reorder_key_action, use_drag, use_layout_slide,
};
use ndekoui_dioxus::{cn, use_prefers_reduced_motion};

use self::parts::people::person_of;
use self::parts::subtask_data::{Subtask, first_subtasks, key_of};
use self::parts::subtask_parts::{PersonAvatar, StatusGlyph};

const FIRST_COUNT: usize = 5;

const ROW_TRANSITION: Transition = Transition::spring(0.3, 0.0);

const NO_TRANSITION: Transition = Transition::Instant;

const STEP_BUTTON: &str = "text-muted-foreground hover:bg-foreground/5 hover:text-foreground focus-visible:ring-ring/25 inline-flex size-6 cursor-pointer items-center justify-center rounded-md outline-none focus-visible:ring-[3px] disabled:pointer-events-none disabled:opacity-30";

const GRIP_BUTTON: &str = "text-muted-foreground hover:bg-foreground/5 hover:text-foreground focus-visible:ring-ring/25 inline-flex h-7 w-5 shrink-0 cursor-grab touch-none items-center justify-center rounded-md outline-none focus-visible:ring-[3px] active:cursor-grabbing";

const ROW: &str = "group/row bg-card relative flex h-10 items-center gap-2 rounded-lg ps-1 pe-1.5";

const DRAGGED_ROW: &str = "surface-raised z-10";

/// A row at rest has no transform; the drag draws its offset there.
const AT_REST: &str = "none";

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

fn step_of_key(key: &Key) -> isize {
    match key {
        Key::ArrowUp => -1,
        Key::ArrowDown => 1,
        _ => 0,
    }
}

fn index_of(subtasks: &[Subtask], id: &str) -> Option<usize> {
    subtasks.iter().position(|subtask| subtask.id == id)
}

/// The order of the rows, which the slide follows.
fn order_of(subtasks: &[Subtask]) -> String {
    let ids: Vec<&str> = subtasks.iter().map(|subtask| subtask.id.as_str()).collect();
    ids.join(" ")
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

fn dragged_class_of(is_dragging: bool) -> &'static str {
    if is_dragging {
        return DRAGGED_ROW;
    }
    ""
}

/// The button a move asks to focus: the grip when the wanted one is
/// disabled at the row's new place.
fn focused_control_of(control: Control, index: usize, total: usize) -> Control {
    let is_first = index == 0;
    let is_last = index + 1 == total;
    let is_up_disabled = control == Control::Up && is_first;
    let is_down_disabled = control == Control::Down && is_last;
    let is_disabled = is_up_disabled || is_down_disabled;
    if is_disabled {
        return Control::Grip;
    }
    control
}

#[component]
fn ReorderRow(
    subtask: Subtask,
    index: usize,
    total: usize,
    subtasks: Signal<Vec<Subtask>>,
    focus_target: Signal<Option<FocusTarget>>,
    mut active: Signal<Option<String>>,
    mut row_focus: Signal<Option<String>>,
    tab_stop: Option<String>,
    on_move: Callback<(String, isize, Control)>,
    on_reorder: Callback<(usize, usize)>,
) -> Element {
    let drag = use_drag(DragOptions {
        snaps_to_origin: true,
        listens: false,
        reorders: true,
        on_reorder: Some(on_reorder),
        ..DragOptions::new(Some(DragDirection::Y))
    });
    let mut grip = use_signal(|| None::<Rc<MountedData>>);
    let mut up = use_signal(|| None::<Rc<MountedData>>);
    let mut down = use_signal(|| None::<Rc<MountedData>>);
    let mut row = use_signal(|| None::<Rc<MountedData>>);
    // Where the row stood when Space grabbed it, for Escape to put it back.
    let mut grabbed_at = use_hook(|| CopyValue::new(None::<usize>));
    // A row moved by its keys leaves the page for a moment: that blur
    // keeps it grabbed.
    let mut is_moving = use_hook(|| CopyValue::new(false));
    let focused_id = subtask.id.clone();
    // Focuses the row itself when its keys asked for it.
    use_effect(move || {
        let Some(wanted) = row_focus() else {
            return;
        };
        let is_this_row = wanted == focused_id;
        if !is_this_row {
            return;
        }
        let Some(element) = row.peek().clone() else {
            return;
        };
        spawn(async move {
            let _ = element.set_focus(true).await;
            is_moving.set(false);
        });
    });
    let row_id = subtask.id.clone();
    // Runs after each move, as the order changes the buttons' places.
    use_effect(move || {
        let all = subtasks.read();
        let Some(target) = focus_target() else {
            return;
        };
        let is_this_row = target.id == row_id;
        if !is_this_row {
            return;
        }
        let row_index = index_of(&all, &row_id).unwrap_or_default();
        let control = focused_control_of(target.control, row_index, all.len());
        let wanted = match control {
            Control::Grip => grip,
            Control::Up => up,
            Control::Down => down,
        };
        let Some(button) = wanted.peek().clone() else {
            return;
        };
        spawn(async move {
            let _ = button.set_focus(true).await;
        });
    });
    let is_first = index == 0;
    let is_last = index + 1 == total;
    let position = index + 1;
    let title = subtask.title.clone();
    let grip_label =
        format!("Reorder {title}, position {position} of {total}. Use the up and down arrow keys");
    let up_label = format!("Move {title} up");
    let down_label = format!("Move {title} down");
    let class = cn(&[ROW, dragged_class_of(drag.is_dragging())]);
    let assignee = subtask.assignee_id.map(person_of);
    let key_id = subtask.id.clone();
    let handle_row_key_down = move |event: KeyboardEvent| {
        let key = event.key().to_string();
        let modifiers = event.modifiers();
        let is_alt = modifiers.alt();
        let is_control = modifiers.ctrl();
        let is_meta = modifiers.meta();
        let has_modifier = is_alt || is_control || is_meta;
        let grabbed = *grabbed_at.peek();
        let press = ReorderKeyPress {
            key: &key,
            has_modifier,
            is_repeat: event.is_auto_repeating(),
            is_grabbed: grabbed.is_some(),
            is_right_to_left: IS_RIGHT_TO_LEFT,
        };
        let action = reorder_key_action(press, DragAxis::Y, index, total);
        let mut move_row = |target: usize| {
            is_moving.set(true);
            on_reorder.call((index, target));
            row_focus.set(Some(key_id.clone()));
        };
        match action {
            ReorderKeyAction::Pass => return,
            ReorderKeyAction::Hold => {}
            ReorderKeyAction::Grab => grabbed_at.set(Some(index)),
            ReorderKeyAction::Drop => grabbed_at.set(None),
            ReorderKeyAction::Restore => {
                grabbed_at.set(None);
                let from = grabbed.unwrap_or(index);
                let has_moved = from != index;
                if has_moved {
                    move_row(from);
                }
            }
            ReorderKeyAction::Move(target) => move_row(target),
            ReorderKeyAction::Focus(target) => {
                let all = subtasks.peek();
                let neighbour = all.get(target);
                let neighbour_id = neighbour.map(|item| item.id.clone());
                row_focus.set(neighbour_id);
            }
        }
        event.prevent_default();
    };
    let focus_id = subtask.id.clone();
    let is_tab_stop = tab_stop.as_deref() == Some(subtask.id.as_str());
    let grip_id = subtask.id.clone();
    let up_id = subtask.id.clone();
    let down_id = subtask.id.clone();
    rsx! {
        li {
            class,
            z_index: z_index_of(drag.offset()),
            transform: AT_REST,
            tabindex: tab_index_of(is_tab_stop),
            "data-ndekoui-drag": drag.mark(),
            onmounted: move |event: MountedEvent| {
                row.set(Some(event.data()));
                drag.on_mounted(event);
            },
            onkeydown: handle_row_key_down,
            onfocusin: move |_| active.set(Some(focus_id.clone())),
            onfocusout: move |_| {
                let is_held = *is_moving.peek();
                if is_held {
                    return;
                }
                grabbed_at.set(None);
            },
            button {
                r#type: "button",
                onmounted: move |event: MountedEvent| grip.set(Some(event.data())),
                onpointerdown: move |event: PointerEvent| {
                    let data = event.data();
                    drag.start(&data);
                },
                onkeydown: move |event: KeyboardEvent| {
                    // The row's own keys answer only presses on the row.
                    event.stop_propagation();
                    let key = event.key();
                    let step = step_of_key(&key);
                    let is_other_key = step == 0;
                    if is_other_key {
                        return;
                    }
                    event.prevent_default();
                    on_move.call((grip_id.clone(), step, Control::Grip));
                },
                aria_label: grip_label,
                class: GRIP_BUTTON,
                GripVerticalIcon { class: "size-4" }
            }
            StatusGlyph { status: subtask.status }
            span { class: "text-muted-foreground w-16 shrink-0 text-xs tabular-nums",
                {key_of(subtask.number)}
            }
            span { class: "min-w-0 flex-1 truncate text-[13px]", "{title}" }
            span { class: "flex shrink-0 items-center opacity-0 transition-opacity group-focus-within/row:opacity-100 group-hover/row:opacity-100 pointer-coarse:opacity-100",
                button {
                    r#type: "button",
                    onmounted: move |event: MountedEvent| up.set(Some(event.data())),
                    onkeydown: move |event: KeyboardEvent| event.stop_propagation(),
                    disabled: is_first,
                    onclick: move |_| on_move.call((up_id.clone(), -1, Control::Up)),
                    aria_label: up_label,
                    class: STEP_BUTTON,
                    ChevronUpIcon { class: "size-3.5" }
                }
                button {
                    r#type: "button",
                    onmounted: move |event: MountedEvent| down.set(Some(event.data())),
                    onkeydown: move |event: KeyboardEvent| event.stop_propagation(),
                    disabled: is_last,
                    onclick: move |_| on_move.call((down_id.clone(), 1, Control::Down)),
                    aria_label: down_label,
                    class: STEP_BUTTON,
                    ChevronDownIcon { class: "size-3.5" }
                }
            }
            if let Some(person) = assignee {
                PersonAvatar { person }
            }
        }
    }
}

/// Sub-tasks put in order by dragging their handle, or with its arrow
/// keys and the step buttons; the others slide out of the way.
#[component]
pub fn Subtask03() -> Element {
    let should_reduce_motion = use_prefers_reduced_motion();
    let mut subtasks = use_signal(|| first_subtasks(FIRST_COUNT));
    let mut announcement = use_signal(String::new);
    let mut focus_target = use_signal(|| None::<FocusTarget>);
    let active = use_signal(|| None::<String>);
    let row_focus = use_signal(|| None::<String>);
    let slide = use_layout_slide();
    let reduce = should_reduce_motion();
    let transition = row_transition_of(reduce);
    let order = order_of(&subtasks.read());
    // Before the render changes the page, the rows measure where they stand.
    slide.follow(&order, &transition, reduce);
    let reorder = use_callback(move |(index, target): (usize, usize)| {
        let next = moved(&subtasks.peek(), index, target);
        subtasks.set(next);
    });
    let move_by_step = use_callback(move |(id, step, control): (String, isize, Control)| {
        let found = index_of(&subtasks.peek(), &id);
        let Some(index) = found else {
            return;
        };
        let length = subtasks.peek().len();
        let Some(target) = target_of(index, step, length) else {
            return;
        };
        let title = subtasks.peek()[index].title.clone();
        reorder.call((index, target));
        let position = target + 1;
        focus_target.set(Some(FocusTarget { id, control }));
        announcement.set(format!("{title} moved to position {position} of {length}"));
    });
    let rows = subtasks();
    let total = rows.len();
    let focused = active();
    let tab_stop = tab_stop_of(&rows, focused.as_deref());
    rsx! {
        section { aria_label: "Sub-tasks in order", class: "w-full max-w-md",
            header { class: "flex items-baseline justify-between gap-3 px-2",
                h3 { class: "text-sm font-medium", "Sub-tasks" }
                p { class: "text-muted-foreground text-xs", "Drag the handle or use its arrow keys" }
            }
            ul {
                class: "mt-2 flex flex-col gap-0.5",
                style: "overflow-anchor:none",
                "data-ndekoui-slide": slide.mark(),
                onmounted: move |event| slide.on_mounted(event),
                for (index, subtask) in rows.into_iter().enumerate() {
                    ReorderRow {
                        key: "{subtask.id}",
                        subtask,
                        index,
                        total,
                        subtasks,
                        focus_target,
                        active,
                        row_focus,
                        tab_stop: tab_stop.clone(),
                        on_move: move_by_step,
                        on_reorder: reorder,
                    }
                }
            }
            p { "aria-live": "polite", class: "sr-only", "{announcement}" }
        }
    }
}

/// The parts this component shares with others of its category.
pub mod parts;
