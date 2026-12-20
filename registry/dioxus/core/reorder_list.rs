use std::rc::Rc;

use dioxus::prelude::*;
use ndekoui_dioxus::icons::{ChevronDownIcon, ChevronUpIcon, GripVerticalIcon};
use ndekoui_dioxus::motion::{
    DragArea, DragAxis, DragDirection, DragElastic, DragLimits, DragOptions, PanInfo, Point,
    ReorderKeyAction, ReorderKeyPress, Transition, reorder_key_action, use_drag, use_drag_area,
    use_layout_slide,
};
use ndekoui_dioxus::{cn, use_id, use_prefers_reduced_motion};

use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};

/// How a row settles in its place.
const SETTLE: Transition = Transition::spring(0.3, 0.0);

/// How much of a pull past the list a row follows.
const DRAG_ELASTIC: f64 = 0.08;

/// A row lifts a little while it is held.
const LIFTED: &str = "scale(1.02)";

const AT_REST: &str = "none";

/// The list runs down the page, where the writing direction turns no arrow
/// round.
const IS_RIGHT_TO_LEFT: bool = false;

const LIST: &str = "flex flex-col gap-2";

const ROW: &str = "relative flex items-center gap-1 rounded-xl bg-card p-1.5 text-card-foreground hairline-ring ring-border shadow-[0_1px_2px_rgb(0_0_0/0.04)] outline-none focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-ring";

const HANDLE: &str = "grid size-7 shrink-0 cursor-grab touch-none place-items-center rounded-md text-muted-foreground transition-colors hover:bg-foreground/5 hover:text-foreground active:cursor-grabbing";

const HINT: &str = "Drag the handle, use the move buttons, or press Space to pick up the row, the arrow keys to move it and Space to drop it.";

fn move_item<T: Clone>(items: &[T], from: usize, to: usize) -> Vec<T> {
    let mut next = items.to_vec();
    let moved = next.remove(from);
    next.insert(to, moved);
    next
}

fn lift_of(is_held: bool, reduces_motion: bool) -> &'static str {
    let is_lifted = is_held && !reduces_motion;
    if is_lifted {
        return LIFTED;
    }
    AT_REST
}

/// The row's `transition`, once it has been held: the server writes none.
fn lift_settle_of(has_lifted: bool) -> Vec<Attribute> {
    if !has_lifted {
        return Vec::new();
    }
    let transition = SETTLE.css_timing().transition("transform");
    let settle = Attribute::new("transition", transition, Some("style"), false);
    vec![settle]
}

/// A dragged row stays above the others until it is back in its place, as
/// `Reorder.Item` raises it.
fn z_index_of(offset: Point) -> &'static str {
    let is_away = offset != Point { x: 0.0, y: 0.0 };
    if is_away {
        return "1";
    }
    "unset"
}

fn tab_index_of(is_tab_stop: bool) -> &'static str {
    if is_tab_stop {
        return "0";
    }
    "-1"
}

/// The row the tab key stops on: the one focused last, or the first one
/// while none was, as `Reorder.Group` keeps it.
fn tab_stop_of(keys: &[String], active: Option<String>) -> Option<String> {
    let focused = active.filter(|key| keys.contains(key));
    focused.or_else(|| keys.first().cloned())
}

/// What the list shares with its rows.
#[derive(Clone, Copy, PartialEq)]
struct ListContext {
    /// The rows' keys, in order, as of the last render.
    keys: CopyValue<Vec<String>>,
    /// The key of the row focused last.
    active: Signal<Option<String>>,
    /// The key of the row that takes the focus once the page has the order.
    row_focus: Signal<Option<String>>,
    area: DragArea,
    /// Moves a row by its buttons, which announces the move.
    on_move: Callback<(usize, usize)>,
    /// Moves a row by a drag or its keys.
    on_reorder: Callback<(usize, usize)>,
    on_press: Callback<()>,
    on_drag_end: Callback<PanInfo>,
}

#[component]
fn ReorderRow(
    list: ListContext,
    item_key: String,
    label: String,
    index: usize,
    count: usize,
    is_tab_stop: bool,
    hint_id: String,
    children: Element,
) -> Element {
    let should_reduce_motion = use_prefers_reduced_motion();
    let mut active = list.active;
    let mut row_focus = list.row_focus;
    let mut row = use_signal(|| None::<Rc<MountedData>>);
    let mut has_lifted = use_signal(|| false);
    // Where the row stood when Space picked it up, for Escape to put it
    // back.
    let mut grabbed_at = use_signal(|| None::<usize>);
    // Whether the row itself has the focus: its own keys answer only then.
    let mut is_row_focused = use_hook(|| CopyValue::new(false));
    // A row that changes place leaves the page for a moment: that blur
    // keeps it picked up.
    let mut is_moving = use_hook(|| CopyValue::new(false));
    let lift = use_callback(move |_: PanInfo| has_lifted.set(true));
    let drag = use_drag(DragOptions {
        limits: DragLimits::Inside(list.area),
        elastic: DragElastic::Uniform(DRAG_ELASTIC),
        snaps_to_origin: true,
        listens: false,
        on_start: Some(lift),
        on_end: Some(list.on_drag_end),
        reorders: true,
        on_reorder: Some(list.on_reorder),
        ..DragOptions::new(Some(DragDirection::Y))
    });
    let focused_key = item_key.clone();
    // Focuses the row itself when its keys asked for it.
    use_effect(move || {
        let wanted = row_focus();
        let is_this_row = wanted.as_ref() == Some(&focused_key);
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
    let own_key = item_key.clone();
    let press_key = move |event: KeyboardEvent| {
        let is_on_row = *is_row_focused.peek();
        if !is_on_row {
            return;
        }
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
        let action = reorder_key_action(press, DragAxis::Y, index, count);
        let mut move_row = |target: usize| {
            is_moving.set(true);
            list.on_reorder.call((index, target));
            row_focus.set(Some(own_key.clone()));
        };
        match action {
            ReorderKeyAction::Pass => return,
            ReorderKeyAction::Hold => {}
            ReorderKeyAction::Grab => {
                has_lifted.set(true);
                grabbed_at.set(Some(index));
            }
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
                let neighbour = list.keys.peek().get(target).cloned();
                row_focus.set(neighbour);
            }
        }
        event.prevent_default();
    };
    let is_grabbed = grabbed_at().is_some();
    let is_held = drag.is_dragging() || is_grabbed;
    let is_first = index == 0;
    let is_last = index + 1 == count;
    let up_label = format!("Move {label} up");
    let down_label = format!("Move {label} down");
    let settle = lift_settle_of(has_lifted());
    rsx! {
        li {
            class: ROW,
            z_index: z_index_of(drag.offset()),
            transform: lift_of(is_held, should_reduce_motion()),
            tabindex: tab_index_of(is_tab_stop),
            "aria-describedby": hint_id,
            "data-ndekoui-drag": drag.mark(),
            onmounted: move |event: MountedEvent| {
                row.set(Some(event.data()));
                drag.on_mounted(event);
            },
            onkeydown: press_key,
            onfocus: move |_| is_row_focused.set(true),
            onblur: move |_| is_row_focused.set(false),
            onfocusin: move |_| active.set(Some(item_key.clone())),
            onfocusout: move |_| {
                let is_kept = *is_moving.peek();
                if is_kept {
                    return;
                }
                grabbed_at.set(None);
            },
            ..settle,
            span {
                "aria-hidden": "true",
                class: HANDLE,
                onpointerdown: move |event: PointerEvent| {
                    list.on_press.call(());
                    let data = event.data();
                    drag.start(&data);
                },
                GripVerticalIcon { class: "size-4" }
            }
            div { class: "min-w-0 flex-1 px-1", {children} }
            Button {
                r#type: "button",
                variant: ButtonVariant::Ghost,
                size: ButtonSize::IconSm,
                class: "text-muted-foreground",
                aria_label: up_label,
                disabled: is_first,
                focusable_when_disabled: true,
                onclick: move |_| list.on_move.call((index, index - 1)),
                ChevronUpIcon {}
            }
            Button {
                r#type: "button",
                variant: ButtonVariant::Ghost,
                size: ButtonSize::IconSm,
                class: "text-muted-foreground",
                aria_label: down_label,
                disabled: is_last,
                focusable_when_disabled: true,
                onclick: move |_| list.on_move.call((index, index + 1)),
                ChevronDownIcon {}
            }
        }
    }
}

/// A list put in order by dragging its rows by their handle, with the move
/// buttons, or from the keyboard. The caller holds the items. The other
/// rows slide out of the way; under reduced motion they change place at
/// once.
#[component]
pub fn ReorderList<T: Clone + PartialEq + 'static>(
    /// The items, in order.
    items: Vec<T>,
    /// Runs with the items in their new order.
    on_reorder: EventHandler<Vec<T>>,
    /// What tells an item from the others.
    get_key: Callback<T, String>,
    /// The name of an item for screen readers.
    get_label: Callback<T, String>,
    /// What the row of an item shows.
    render_item: Callback<T, Element>,
    /// Classes for the list.
    #[props(into)]
    class: Option<String>,
    /// The name of the list for screen readers.
    #[props(into)]
    aria_label: Option<String>,
) -> Element {
    let should_reduce_motion = use_prefers_reduced_motion();
    let slide = use_layout_slide();
    let area = use_drag_area();
    let hint_id = use_id();
    let mut announcement = use_signal(String::new);
    let active = use_signal(|| None::<String>);
    let row_focus = use_signal(|| None::<String>);
    let mut is_pointer_dragging = use_hook(|| CopyValue::new(false));
    let mut dragged_key = use_hook(|| CopyValue::new(None::<String>));
    let mut latest_items = use_hook(|| CopyValue::new(Vec::<T>::new()));
    let mut latest_keys = use_hook(|| CopyValue::new(Vec::<String>::new()));
    let keys: Vec<String> = items
        .iter()
        .map(|item| get_key.call(item.clone()))
        .collect();
    latest_items.set(items.clone());
    latest_keys.set(keys.clone());
    // Before the render changes the page, the rows measure where they stand.
    slide.follow(&keys.join(" "), &SETTLE, should_reduce_motion());
    let mut announce = move |item: T, index: usize, count: usize| {
        let label = get_label.call(item);
        let position = index + 1;
        announcement.set(format!("{label} moved to position {position} of {count}"));
    };
    let on_move = use_callback(move |(from, to): (usize, usize)| {
        let current = latest_items.cloned();
        on_reorder.call(move_item(&current, from, to));
        announce(current[from].clone(), to, current.len());
    });
    let on_list_reorder = use_callback(move |(from, to): (usize, usize)| {
        let current = latest_items.cloned();
        on_reorder.call(move_item(&current, from, to));
        let moved = current[from].clone();
        let key = get_key.call(moved.clone());
        dragged_key.set(Some(key));
        let is_dragging = *is_pointer_dragging.peek();
        if !is_dragging {
            announce(moved, to, current.len());
        }
    });
    let on_press = use_callback(move |()| {
        is_pointer_dragging.set(true);
        dragged_key.set(None);
    });
    let on_drag_end = use_callback(move |_: PanInfo| {
        is_pointer_dragging.set(false);
        let Some(moved) = dragged_key.cloned() else {
            return;
        };
        let current = latest_items.cloned();
        let index = latest_keys.peek().iter().position(|key| *key == moved);
        if let Some(index) = index {
            announce(current[index].clone(), index, current.len());
        }
    });
    let list = ListContext {
        keys: latest_keys,
        active,
        row_focus,
        area,
        on_move,
        on_reorder: on_list_reorder,
        on_press,
        on_drag_end,
    };
    let count = items.len();
    let tab_stop = tab_stop_of(&keys, active());
    let caller_class = class.unwrap_or_default();
    let classes = cn(&[LIST, &caller_class]);
    let rows = items.into_iter().zip(keys).enumerate();
    rsx! {
        ul {
            "aria-label": aria_label,
            class: classes,
            style: "overflow-anchor:none",
            "data-ndekoui-slide": slide.mark(),
            "data-ndekoui-drag-area": area.mark(),
            onmounted: move |event: MountedEvent| {
                slide.on_mounted(event.clone());
                area.on_mounted(event);
            },
            for (index, (item, item_key)) in rows {
                ReorderRow {
                    key: "{item_key}",
                    list,
                    label: get_label.call(item.clone()),
                    index,
                    count,
                    is_tab_stop: tab_stop.as_ref() == Some(&item_key),
                    hint_id: hint_id.clone(),
                    item_key,
                    {render_item.call(item)}
                }
            }
        }
        p { id: hint_id.clone(), class: "sr-only", {HINT} }
        p { "aria-live": "polite", class: "sr-only", "{announcement}" }
    }
}
