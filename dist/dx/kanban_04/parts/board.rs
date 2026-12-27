use dioxus::prelude::*;
use ndekoui_dioxus::dnd::{
    Activation, Announcements, Collision, CollisionArgs, DndContext, DragEvent, DragOverlay,
    DropAnimation, Sensors, SortTransition, SortableContext, SortingStrategy,
    sortable_keyboard_coordinates, use_droppable, use_sortable,
};
use ndekoui_dioxus::time::Frames;
use ndekoui_dioxus::{cn, use_id, use_prefers_reduced_motion};

use super::moves::{
    Zone, cards_in, carried_across, detect_collision, reordered, zone_aimed, zone_holding,
};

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

const INSTRUCTIONS: &str = "Press Space or Enter to pick up a card, the arrow keys to move it between places and columns, Space or Enter to drop it, Escape to cancel.";

pub const LANES: &str = "flex items-start gap-3 overflow-x-auto overscroll-x-contain p-1 max-md:snap-x max-md:snap-proximity";

pub const LANE: &str = "min-w-60 flex-1 snap-start";

const ZONE: &str =
    "flex min-w-0 flex-col gap-2 rounded-xl p-2 transition-[background-color] duration-150";

const CARD: &str =
    "bg-card hairline-ring ring-border relative rounded-lg shadow-[0_1px_2px_rgb(0_0_0/0.04)]";

const FACE: &str = "focus-visible:ring-ring/25 cursor-grab touch-manipulation rounded-lg p-2.5 text-[13px] outline-none select-none focus-visible:ring-[3px] active:cursor-grabbing";

const LIFTED: &str = "surface-raised relative cursor-grabbing rounded-lg p-2.5 text-[13px]";

const STACK: &str = "bg-primary text-primary-foreground absolute -end-2 -top-2 flex h-5 min-w-5 items-center justify-center rounded-full px-1.5 text-xs font-medium tabular-nums";

const EMPTY: &str = "hairline-border text-muted-foreground flex min-h-16 items-center justify-center rounded-lg border-dashed px-3 text-center text-xs transition-colors duration-150";

#[derive(Clone, Debug, PartialEq)]
pub struct Landing {
    pub card: String,
    pub to: String,
    pub before: Vec<Zone>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum ZoneMood {
    Calm,
    Aimed,
    Refusing,
}

impl ZoneMood {
    fn tint(self) -> &'static str {
        match self {
            Self::Calm => "bg-foreground/[0.03]",
            Self::Aimed => "bg-primary/[0.08]",
            Self::Refusing => "bg-destructive/[0.08]",
        }
    }

    fn edge(self) -> &'static str {
        match self {
            Self::Calm => "border-foreground/20",
            Self::Aimed => "border-primary/50",
            Self::Refusing => "border-destructive/50",
        }
    }
}

fn mood_of(id: &str, target: Option<String>, refused: Option<String>) -> ZoneMood {
    if refused.as_deref() == Some(id) {
        return ZoneMood::Refusing;
    }
    if target.as_deref() == Some(id) {
        return ZoneMood::Aimed;
    }
    ZoneMood::Calm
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

fn dimmed_of(is_dragging: bool) -> &'static str {
    if is_dragging {
        return "opacity-40";
    }
    ""
}

fn shift_style_of(transform: Option<String>, transition: Option<String>) -> Option<String> {
    let transform = transform.map(|transform| format!("transform:{transform}"));
    let transition = transition.map(|transition| format!("transition:{transition}"));
    let parts: Vec<String> = transform.into_iter().chain(transition).collect();
    let is_still = parts.is_empty();
    (!is_still).then(|| parts.join(";"))
}

fn zone_id_at(zones: &[Zone], index: Option<usize>) -> Option<String> {
    index.map(|index| zones[index].id.clone())
}

#[derive(Clone, Copy)]
struct BoardContext {
    zones: Signal<Vec<Zone>>,
    target: Signal<Option<String>>,
    refused: Signal<Option<String>>,
    label_of: Callback<String, String>,
    zone_label_of: Callback<String, String>,
    face: Callback<String, Element>,
    tools: Option<Callback<String, Element>>,
}

async fn settle(mut has_crossed: CopyValue<bool>) {
    let mut frames = Frames::start();
    frames.next().await;
    has_crossed.set(false);
}

#[component]
pub fn KanbanBoard(
    zones: Signal<Vec<Zone>>,
    label_of: Callback<String, String>,
    zone_label_of: Callback<String, String>,
    face: Callback<String, Element>,
    tools: Option<Callback<String, Element>>,
    stack_of: Option<Callback<String, usize>>,
    accepts: Option<Callback<(String, String), bool>>,
    on_target: Option<Callback<String>>,
    on_refuse: Option<Callback<(String, String)>>,
    on_drop: Option<Callback<Landing>>,
    children: Element,
) -> Element {
    let mut zones = zones;
    let mut target = use_signal(|| None::<String>);
    let mut refused = use_signal(|| None::<String>);
    let mut before = use_hook(|| CopyValue::new(None::<Vec<Zone>>));
    let mut last_over = use_hook(|| CopyValue::new(None::<String>));
    let mut has_crossed = use_hook(|| CopyValue::new(false));
    let reduces_motion = use_prefers_reduced_motion();
    let dnd_id = use_id();
    use_context_provider(|| BoardContext {
        zones,
        target,
        refused,
        label_of,
        zone_label_of,
        face,
        tools,
    });
    let is_welcome = move |card: &str, zone: &str| {
        let Some(accepts) = accepts else {
            return true;
        };
        accepts.call((card.to_string(), zone.to_string()))
    };
    let collision = use_callback(move |args: CollisionArgs| {
        let hits = detect_collision(&args, &zones.peek());
        if let Some(first) = hits.first() {
            last_over.set(Some(first.id.clone()));
            return hits;
        }
        if has_crossed.cloned() {
            last_over.set(Some(args.active.clone()));
        }
        let Some(id) = last_over.cloned() else {
            return Vec::new();
        };
        vec![Collision { id, value: 0.0 }]
    });
    let held_label_of = move |card: &str| {
        let zones = zones.peek();
        let held = zone_id_at(&zones, zone_holding(&zones, card));
        held.map(|id| zone_label_of.call(id)).unwrap_or_default()
    };
    let spoken_start = use_callback(move |event: DragEvent| {
        let zone = held_label_of(&event.active);
        let card = label_of.call(event.active);
        format!("Picked up {card} in {zone}")
    });
    let spoken_over = use_callback(move |event: DragEvent| {
        let card = label_of.call(event.active.clone());
        let zones = zones.peek();
        let aimed = event.over.and_then(|over| zone_aimed(&zones, &over.id));
        let held = zone_holding(&zones, &event.active);
        let Some(id) = zone_id_at(&zones, aimed) else {
            return format!("{card} is not over a column");
        };
        let is_allowed = aimed == held || is_welcome(&event.active, &id);
        let zone = zone_label_of.call(id);
        if !is_allowed {
            return format!("{zone} cannot take {card}");
        }
        format!("{card} is over {zone}")
    });
    let spoken_end = use_callback(move |event: DragEvent| {
        let zone = held_label_of(&event.active);
        let card = label_of.call(event.active);
        format!("{card} dropped in {zone}")
    });
    let spoken_cancel = use_callback(move |event: DragEvent| {
        let card = label_of.call(event.active);
        format!("{card} went back to its place")
    });
    let announcements = Announcements {
        on_drag_start: spoken_start,
        on_drag_over: spoken_over,
        on_drag_end: spoken_end,
        on_drag_cancel: spoken_cancel,
    };
    let start = move |event: DragEvent| {
        let current = zones.cloned();
        let held = zone_holding(&current, &event.active);
        target.set(zone_id_at(&current, held));
        before.set(Some(current));
    };
    let hover = move |event: DragEvent| {
        let Some(over) = &event.over else {
            return;
        };
        let current = zones.cloned();
        let held = zone_holding(&current, &event.active);
        let aimed = zone_aimed(&current, &over.id);
        let Some(id) = zone_id_at(&current, aimed) else {
            return;
        };
        let is_allowed = aimed == held || is_welcome(&event.active, &id);
        if !is_allowed {
            target.set(None);
            refused.set(Some(id));
            return;
        }
        refused.set(None);
        target.set(Some(id.clone()));
        if aimed == held {
            return;
        }
        has_crossed.set(true);
        zones.set(carried_across(&current, &event, over));
        if let Some(on_target) = on_target {
            on_target.call(id);
        }
        spawn(settle(has_crossed));
    };
    let finish = move |event: DragEvent| {
        target.set(None);
        refused.set(None);
        let Some(before) = before.take() else {
            return;
        };
        let mut next = zones.cloned();
        let mut aimed = None;
        if let Some(over) = &event.over {
            next = reordered(&next, &event.active, &over.id);
            aimed = zone_aimed(&next, &over.id);
        }
        let held = zone_holding(&next, &event.active);
        zones.set(next.clone());
        let is_refused = aimed.is_some() && aimed != held;
        if let (true, Some(on_refuse), Some(id)) = (is_refused, on_refuse, zone_id_at(&next, aimed))
        {
            on_refuse.call((event.active.clone(), id));
        }
        if next == before {
            return;
        }
        let to = zone_id_at(&next, held).unwrap_or_default();
        if let Some(on_drop) = on_drop {
            on_drop.call(Landing {
                card: event.active,
                to,
                before,
            });
        }
    };
    let cancel = move |_: DragEvent| {
        target.set(None);
        refused.set(None);
        if let Some(before) = before.take() {
            zones.set(before);
        }
    };
    let overlay = use_callback(move |id: String| {
        let count = stack_of.map(|stack_of| stack_of.call(id.clone()));
        let stack = count.filter(|count| *count > 1);
        rsx! {
            div { class: LIFTED,
                {face.call(id)}
                if let Some(stack) = stack {
                    span { class: STACK, "{stack}" }
                }
            }
        }
    });
    rsx! {
        div { "data-slot": "kanban", class: "min-w-0",
            DndContext {
                id: dnd_id,
                sensors: SENSORS,
                collision,
                announcements,
                instructions: INSTRUCTIONS,
                on_drag_start: start,
                on_drag_over: hover,
                on_drag_end: finish,
                on_drag_cancel: cancel,
                {children}
                DragOverlay {
                    drop_animation: drop_animation_of(reduces_motion()),
                    render: overlay,
                }
            }
        }
    }
}

#[component]
fn KanbanCard(id: String) -> Element {
    let board = use_context::<BoardContext>();
    let reduces_motion = use_prefers_reduced_motion();
    let sortable = use_sortable(id.clone(), sort_transition_of(reduces_motion()));
    let style = shift_style_of(sortable.transform(), sortable.transition());
    let classes = cn(&[CARD, dimmed_of(sortable.is_dragging())]);
    let label = board.label_of.call(id.clone());
    let tools = board.tools.map(|tools| tools.call(id.clone()));
    rsx! {
        li { "data-ndekoui-dnd": sortable.mark(), style, class: classes,
            div {
                role: "button",
                tabindex: "0",
                "aria-pressed": sortable.aria_pressed(),
                "aria-roledescription": "sortable",
                "aria-describedby": sortable.described_by(),
                "data-ndekoui-dnd-handle": sortable.handle_mark(),
                aria_label: label,
                class: FACE,
                {board.face.call(id)}
            }
            {tools}
        }
    }
}

#[component]
pub fn KanbanZone(
    #[props(into)] id: String,
    #[props(into)] empty: String,
    cards: Option<Vec<String>>,
    #[props(default)] is_folded: bool,
    #[props(into)] class: Option<String>,
    header: Option<Element>,
    children: Element,
) -> Element {
    let board = use_context::<BoardContext>();
    let droppable = use_droppable(id.clone());
    let mood = mood_of(&id, (board.target)(), (board.refused)());
    let caller_classes = class.unwrap_or_default();
    let classes = cn(&[ZONE, mood.tint(), &caller_classes]);
    let shown = cards.unwrap_or_else(|| cards_in(&board.zones.read(), &id));
    let is_empty = shown.is_empty();
    let label = board.zone_label_of.call(id);
    rsx! {
        section { "data-ndekoui-dnd": droppable.mark(), aria_label: label, class: classes,
            {header}
            if !is_folded {
                SortableContext { items: shown.clone(), strategy: SortingStrategy::VerticalList,
                    ul { class: "flex flex-col gap-2 empty:hidden",
                        for card in shown {
                            KanbanCard { key: "{card}", id: card }
                        }
                    }
                }
                if is_empty {
                    p { class: cn(&[EMPTY, mood.edge()]), "{empty}" }
                }
                {children}
            }
        }
    }
}
