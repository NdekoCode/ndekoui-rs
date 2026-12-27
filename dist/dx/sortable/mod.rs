#![allow(dead_code, reason = "a project uses only some of the parts")]

use dioxus::prelude::*;
use ndekoui_dioxus::dnd::{
    Activation, Announcements, CollisionArgs, DndContext, DragEvent, DragOverlay, DropAnimation,
    Sensors, SortTransition, SortableContext, SortingStrategy, array_move, closest_center,
    sortable_keyboard_coordinates, use_sortable,
};
use ndekoui_dioxus::icons::GripVerticalIcon;
use ndekoui_dioxus::motion::{Transition, use_layout_slide};
use ndekoui_dioxus::{cn, use_id, use_prefers_reduced_motion};

const SETTLE: Transition = Transition::spring(0.3, 0.0);

const DROP_ANIMATION: DropAnimation = DropAnimation {
    duration_ms: 220,
    easing: "cubic-bezier(0.23, 1, 0.32, 1)",
    active_opacity: "0.4",
};

const SORT_TRANSITION: SortTransition = SortTransition {
    duration_ms: 220,
    easing: "cubic-bezier(0.23, 1, 0.32, 1)",
};

const SENSORS: Sensors = Sensors {
    mouse: Activation::Distance(4.0),
    touch: Activation::Delay {
        delay_ms: 180,
        tolerance: 6.0,
    },
    keyboard: Some(sortable_keyboard_coordinates),
};

const INSTRUCTIONS: &str = "Press Space or Enter to pick up an item, the arrow keys to move it, Space or Enter to drop it, Escape to cancel.";

const LIST: &str = "flex flex-col gap-2";

const GRID: &str = "grid gap-3";

const ITEM: &str =
    "bg-card hairline-ring ring-border relative rounded-xl shadow-[0_1px_2px_rgb(0_0_0/0.04)]";

const GRAB: &str = "focus-visible:ring-ring/25 cursor-grab touch-manipulation outline-none select-none focus-visible:ring-[3px] active:cursor-grabbing";

const HANDLE: &str = "text-muted-foreground hover:bg-foreground/5 hover:text-foreground focus-visible:ring-ring/25 flex size-7 shrink-0 cursor-grab touch-manipulation items-center justify-center rounded-md transition-colors duration-150 outline-none select-none focus-visible:ring-[3px] active:cursor-grabbing";

const LIFTED: &str = "surface-raised cursor-grabbing rounded-xl";

const MARKER: &str = "bg-primary pointer-events-none absolute inset-y-1 w-0.5 rounded-full";

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum SortableLayout {
    #[default]
    List,
    Grid,
}

impl SortableLayout {
    fn class(self) -> &'static str {
        match self {
            Self::List => LIST,
            Self::Grid => GRID,
        }
    }
}

fn drop_animation_of(reduces_motion: bool) -> Option<DropAnimation> {
    if reduces_motion {
        return None;
    }
    Some(DROP_ANIMATION)
}

fn sort_transition_of(reduces_motion: bool) -> Option<SortTransition> {
    if reduces_motion {
        return None;
    }
    Some(SORT_TRANSITION)
}

fn position_of(keys: &[String], key: &str) -> Option<usize> {
    keys.iter().position(|listed| listed == key)
}

fn dimmed_of(is_dragging: bool) -> &'static str {
    if is_dragging {
        return "opacity-40";
    }
    ""
}

fn shift_style_of(
    layout: SortableLayout,
    transform: Option<String>,
    transition: Option<String>,
) -> Option<String> {
    if layout == SortableLayout::Grid {
        return None;
    }
    let transform = transform.map(|transform| format!("transform:{transform}"));
    let transition = transition.map(|transition| format!("transition:{transition}"));
    let parts: Vec<String> = transform.into_iter().chain(transition).collect();
    let is_still = parts.is_empty();
    (!is_still).then(|| parts.join(";"))
}

fn marker_side_of(
    is_marked: bool,
    active: Option<usize>,
    own: Option<usize>,
) -> Option<&'static str> {
    if !is_marked {
        return None;
    }
    let moves_later = active < own;
    if moves_later {
        return Some("-right-2");
    }
    Some("-left-2")
}

fn moved_text_of(label: &str, position: Option<usize>, count: usize) -> String {
    let Some(position) = position else {
        return format!("{label} is not over a place");
    };
    let place = position + 1;
    format!("{label} is at place {place} of {count}")
}

#[component]
fn SortableRow(
    item_key: String,
    label: String,
    layout: SortableLayout,
    has_handle: bool,
    active: Signal<Option<String>>,
    keys: CopyValue<Vec<String>>,
    class: String,
    children: Element,
) -> Element {
    let reduces_motion = use_prefers_reduced_motion();
    let sortable = use_sortable(item_key.clone(), sort_transition_of(reduces_motion()));
    let is_dragging = sortable.is_dragging();
    let style = shift_style_of(layout, sortable.transform(), sortable.transition());
    let is_grid = layout == SortableLayout::Grid;
    let is_marked = is_grid && sortable.is_over() && !is_dragging;
    let active_index = active().and_then(|active| position_of(&keys.peek(), &active));
    let own_index = position_of(&keys.peek(), &item_key);
    let marker = marker_side_of(is_marked, active_index, own_index);
    let marker = marker.map(|side| cn(&[MARKER, side]));
    let dimmed = dimmed_of(is_dragging);
    if has_handle {
        let classes = cn(&[ITEM, "flex items-center gap-1 p-1.5", &class, dimmed]);
        return rsx! {
            li { "data-ndekoui-dnd": sortable.mark(), style, class: classes,
                span {
                    role: "button",
                    tabindex: "0",
                    "aria-pressed": sortable.aria_pressed(),
                    "aria-roledescription": "sortable",
                    "aria-describedby": sortable.described_by(),
                    "data-ndekoui-dnd-handle": sortable.handle_mark(),
                    aria_label: "Move {label}",
                    class: HANDLE,
                    GripVerticalIcon { class: "size-4" }
                }
                div { class: "min-w-0 flex-1", {children} }
                if let Some(marker) = marker {
                    span { "aria-hidden": "true", class: marker }
                }
            }
        };
    }
    let classes = cn(&[ITEM, GRAB, &class, dimmed]);
    rsx! {
        li { class: "relative min-w-0",
            div {
                "data-ndekoui-dnd": sortable.mark(),
                style,
                role: "button",
                tabindex: "0",
                "aria-pressed": sortable.aria_pressed(),
                "aria-roledescription": "sortable",
                "aria-describedby": sortable.described_by(),
                "data-ndekoui-dnd-handle": sortable.handle_mark(),
                aria_label: label,
                class: classes,
                {children}
            }
            if let Some(marker) = marker {
                span { "aria-hidden": "true", class: marker }
            }
        }
    }
}

#[component]
pub fn Sortable<T: Clone + PartialEq + 'static>(
    items: Vec<T>,
    on_reorder: EventHandler<Vec<T>>,
    get_key: Callback<T, String>,
    get_label: Callback<T, String>,
    render_item: Callback<T, Element>,
    #[props(default)] layout: SortableLayout,
    #[props(default)] has_handle: bool,
    #[props(into)] aria_label: String,
    #[props(into)] class: Option<String>,
    #[props(into, default)] item_class: String,
) -> Element {
    let dnd_id = use_id();
    let reduces_motion = use_prefers_reduced_motion();
    let slide = use_layout_slide();
    let mut active = use_signal(|| None::<String>);
    let mut latest_items = use_hook(|| CopyValue::new(Vec::<T>::new()));
    let mut latest_keys = use_hook(|| CopyValue::new(Vec::<String>::new()));
    let keys = items.iter().map(|item| get_key.call(item.clone()));
    let keys: Vec<String> = keys.collect();
    latest_items.set(items.clone());
    latest_keys.set(keys.clone());
    let is_grid = layout == SortableLayout::Grid;
    let is_still = reduces_motion() || !is_grid;
    slide.follow(&keys.join(" "), &SETTLE, is_still);
    let collision = use_callback(move |args: CollisionArgs| closest_center(&args));
    let label_of = use_callback(move |key: String| {
        let index = position_of(&latest_keys.peek(), &key);
        let item = index.map(|index| latest_items.peek()[index].clone());
        item.map(|item| get_label.call(item)).unwrap_or_default()
    });
    let spoken_place = use_callback(move |event: DragEvent| {
        let label = label_of.call(event.active);
        let keys = latest_keys.cloned();
        let position = event.over.and_then(|over| position_of(&keys, &over.id));
        moved_text_of(&label, position, keys.len())
    });
    let spoken_start = use_callback(move |event: DragEvent| {
        let label = label_of.call(event.active);
        format!("Picked up {label}")
    });
    let spoken_cancel = use_callback(move |event: DragEvent| {
        let label = label_of.call(event.active);
        format!("{label} went back to its place")
    });
    let announcements = Announcements {
        on_drag_start: spoken_start,
        on_drag_over: spoken_place,
        on_drag_end: spoken_place,
        on_drag_cancel: spoken_cancel,
    };
    let start = move |event: DragEvent| active.set(Some(event.active));
    let finish = move |event: DragEvent| {
        active.set(None);
        let Some(over) = event.over else {
            return;
        };
        let keys = latest_keys.cloned();
        let from = position_of(&keys, &event.active);
        let to = position_of(&keys, &over.id);
        let (Some(from), Some(to)) = (from, to) else {
            return;
        };
        if from == to {
            return;
        }
        let items = latest_items.cloned();
        let next = array_move(&items, from, to);
        on_reorder.call(next);
    };
    let overlay = use_callback(move |key: String| {
        let index = position_of(&latest_keys.peek(), &key);
        let item = index.map(|index| latest_items.peek()[index].clone());
        let content = item.map(|item| render_item.call(item));
        rsx! {
            div { class: LIFTED,
                if has_handle {
                    div { class: "flex items-center gap-1 p-1.5",
                        span { class: "text-foreground flex size-7 shrink-0 items-center justify-center",
                            GripVerticalIcon { class: "size-4" }
                        }
                        div { class: "min-w-0 flex-1", {content} }
                    }
                } else {
                    {content}
                }
            }
        }
    });
    let caller_classes = class.unwrap_or_default();
    let classes = cn(&[layout.class(), &caller_classes]);
    let rows = items.into_iter().zip(keys.clone());
    rsx! {
        div { "data-slot": "sortable",
            DndContext {
                id: dnd_id,
                sensors: SENSORS,
                collision,
                announcements,
                instructions: INSTRUCTIONS,
                on_drag_start: start,
                on_drag_end: finish,
                on_drag_cancel: move |_: DragEvent| active.set(None),
                SortableContext { items: keys, strategy: SortingStrategy::VerticalList,
                    ul {
                        aria_label,
                        class: classes,
                        "data-ndekoui-slide": slide.mark(),
                        onmounted: move |event| slide.on_mounted(event),
                        for (item , item_key) in rows {
                            SortableRow {
                                key: "{item_key}",
                                label: get_label.call(item.clone()),
                                item_key,
                                layout,
                                has_handle,
                                active,
                                keys: latest_keys,
                                class: item_class.clone(),
                                {render_item.call(item)}
                            }
                        }
                    }
                }
                DragOverlay {
                    drop_animation: drop_animation_of(reduces_motion()),
                    render: overlay,
                }
            }
        }
    }
}
