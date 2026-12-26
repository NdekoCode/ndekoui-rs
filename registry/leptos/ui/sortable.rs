#![allow(dead_code, reason = "a project uses only some of the parts")]

use leptos::prelude::*;
use ndekoui_leptos::dnd::{
    Activation, Announcements, CollisionArgs, DndContext, DragEvent, DragOverlay, DropAnimation,
    Sensors, SortTransition, SortableContext, SortingStrategy, array_move, closest_center,
    sortable_keyboard_coordinates, use_sortable,
};
use ndekoui_leptos::icons::GripVerticalIcon;
use ndekoui_leptos::motion::{Transition, use_layout_slide};
use ndekoui_leptos::{cn, use_id, use_prefers_reduced_motion};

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
    #[prop(into)] label: Signal<String>,
    layout: SortableLayout,
    has_handle: bool,
    active: RwSignal<Option<String>>,
    keys: Memo<Vec<String>>,
    #[prop(into)] class: Signal<String>,
    children: Children,
) -> impl IntoView {
    let reduces_motion = use_prefers_reduced_motion();
    let transition = Signal::derive(move || sort_transition_of(reduces_motion.get()));
    let sortable = use_sortable(item_key.clone(), transition);
    let own_key = StoredValue::new(item_key);
    let style = move || shift_style_of(layout, sortable.transform(), sortable.transition());
    let marker = move || {
        let is_grid = layout == SortableLayout::Grid;
        let is_marked = is_grid && sortable.is_over() && !sortable.is_dragging();
        let active = active.get();
        let side = keys.with(|keys| {
            let active_index = active.and_then(|active| position_of(keys, &active));
            let own_index = position_of(keys, &own_key.get_value());
            marker_side_of(is_marked, active_index, own_index)
        })?;
        let bar = view! { <span aria-hidden="true" class=cn(&[MARKER, side])></span> };
        Some(bar)
    };
    if has_handle {
        let classes = move || {
            let dimmed = dimmed_of(sortable.is_dragging());
            cn(&[ITEM, "flex items-center gap-1 p-1.5", &class.get(), dimmed])
        };
        return view! {
            <li data-ndekoui-dnd=move || sortable.mark() style=style class=classes>
                <span
                    role="button"
                    tabindex="0"
                    aria-pressed=move || sortable.aria_pressed()
                    aria-roledescription="sortable"
                    aria-describedby=sortable.described_by()
                    data-ndekoui-dnd-handle=move || sortable.handle_mark()
                    aria-label=move || format!("Move {}", label.get())
                    class=HANDLE
                >
                    <GripVerticalIcon class="size-4" />
                </span>
                <div class="min-w-0 flex-1">{children()}</div>
                {marker}
            </li>
        }
        .into_any();
    }
    let classes = move || {
        let dimmed = dimmed_of(sortable.is_dragging());
        cn(&[ITEM, GRAB, &class.get(), dimmed])
    };
    view! {
        <li class="relative min-w-0">
            <div
                data-ndekoui-dnd=move || sortable.mark()
                style=style
                role="button"
                tabindex="0"
                aria-pressed=move || sortable.aria_pressed()
                aria-roledescription="sortable"
                aria-describedby=sortable.described_by()
                data-ndekoui-dnd-handle=move || sortable.handle_mark()
                aria-label=move || label.get()
                class=classes
            >
                {children()}
            </div>
            {marker}
        </li>
    }
    .into_any()
}

#[component]
pub fn Sortable<T>(
    #[prop(into)] items: Signal<Vec<T>>,
    #[prop(into)] on_reorder: Callback<Vec<T>>,
    #[prop(into)] get_key: Callback<T, String>,
    #[prop(into)] get_label: Callback<T, String>,
    #[prop(into)] render_item: Callback<T, AnyView>,
    #[prop(optional)] layout: SortableLayout,
    #[prop(optional)] has_handle: bool,
    #[prop(into)] aria_label: String,
    #[prop(into, optional)] class: MaybeProp<String>,
    #[prop(into, optional)] item_class: Signal<String>,
) -> impl IntoView
where
    T: Clone + PartialEq + Send + Sync + 'static,
{
    let dnd_id = use_id();
    let reduces_motion = use_prefers_reduced_motion();
    let slide = use_layout_slide();
    let active = RwSignal::new(None::<String>);
    let keys = Memo::new(move |_| {
        let keys = items.get().into_iter().map(|item| get_key.run(item));
        keys.collect::<Vec<String>>()
    });
    let item_of = move |key: &str| {
        let index = keys.with_untracked(|keys| position_of(keys, key))?;
        items.with_untracked(|items| items.get(index).cloned())
    };
    let label_of = move |key: &str| {
        let item = item_of(key);
        item.map(|item| get_label.run(item)).unwrap_or_default()
    };
    let collision = Callback::new(move |args: CollisionArgs| closest_center(&args));
    let spoken_place = Callback::new(move |event: DragEvent| {
        let label = label_of(&event.active);
        let keys = keys.get_untracked();
        let position = event.over.and_then(|over| position_of(&keys, &over.id));
        moved_text_of(&label, position, keys.len())
    });
    let spoken_start = Callback::new(move |event: DragEvent| {
        let label = label_of(&event.active);
        format!("Picked up {label}")
    });
    let spoken_cancel = Callback::new(move |event: DragEvent| {
        let label = label_of(&event.active);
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
        let keys = keys.get_untracked();
        let from = position_of(&keys, &event.active);
        let to = position_of(&keys, &over.id);
        let (Some(from), Some(to)) = (from, to) else {
            return;
        };
        if from == to {
            return;
        }
        let next = items.with_untracked(|items| array_move(items, from, to));
        let is_grid = layout == SortableLayout::Grid;
        if is_grid {
            slide.slide_on_change(SETTLE, reduces_motion.get_untracked());
        }
        on_reorder.run(next);
    };
    let cancel = move |_: DragEvent| active.set(None);
    let drop_animation = Signal::derive(move || drop_animation_of(reduces_motion.get()));
    let overlay = move |key: String| {
        let content = item_of(&key).map(|item| render_item.run(item));
        if !has_handle {
            return view! { <div class=LIFTED>{content}</div> }.into_any();
        }
        view! {
            <div class=LIFTED>
                <div class="flex items-center gap-1 p-1.5">
                    <span class="text-foreground flex size-7 shrink-0 items-center justify-center">
                        <GripVerticalIcon class="size-4" />
                    </span>
                    <div class="min-w-0 flex-1">{content}</div>
                </div>
            </div>
        }
        .into_any()
    };
    let classes = move || {
        let caller_classes = class.get().unwrap_or_default();
        cn(&[layout.class(), &caller_classes])
    };
    let row = move |first: T| {
        let key = get_key.run(first.clone());
        let own_key = key.clone();
        let item = Memo::new(move |_| {
            let index = keys.with(|keys| position_of(keys, &own_key));
            let found = index.and_then(|index| items.with(|items| items.get(index).cloned()));
            found.unwrap_or_else(|| first.clone())
        });
        let label = Signal::derive(move || get_label.run(item.get()));
        view! {
            <SortableRow
                item_key=key
                label=label
                layout=layout
                has_handle=has_handle
                active=active
                keys=keys
                class=item_class
            >
                {move || render_item.run(item.get())}
            </SortableRow>
        }
    };
    view! {
        <div data-slot="sortable">
            <DndContext
                id=dnd_id
                sensors=SENSORS
                collision=collision
                announcements=announcements
                instructions=INSTRUCTIONS
                on_drag_start=start
                on_drag_end=finish
                on_drag_cancel=cancel
            >
                <SortableContext items=keys strategy=SortingStrategy::VerticalList>
                    <ul node_ref=slide.node() aria-label=aria_label class=classes>
                        <For
                            each=move || items.get()
                            key=move |item| get_key.run(item.clone())
                            children=row
                        />
                    </ul>
                </SortableContext>
                <DragOverlay drop_animation=drop_animation let:id>
                    {overlay(id)}
                </DragOverlay>
            </DndContext>
        </div>
    }
}
