use leptos::context::Provider;
use leptos::prelude::*;
use ndekoui_leptos::dnd::{
    Activation, Announcements, Collision, CollisionArgs, DndContext, DragEvent, DragOverlay,
    DropAnimation, Sensors, SortTransition, SortableContext, SortingStrategy,
    sortable_keyboard_coordinates, use_droppable, use_sortable,
};
use ndekoui_leptos::{cn, use_id, use_prefers_reduced_motion};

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
    zones: RwSignal<Vec<Zone>>,
    target: RwSignal<Option<String>>,
    refused: RwSignal<Option<String>>,
    label_of: Callback<String, String>,
    zone_label_of: Callback<String, String>,
    face: Callback<String, AnyView>,
    tools: Option<Callback<String, AnyView>>,
}

#[component]
pub fn KanbanBoard(
    zones: RwSignal<Vec<Zone>>,
    #[prop(into)] label_of: Callback<String, String>,
    #[prop(into)] zone_label_of: Callback<String, String>,
    #[prop(into)] face: Callback<String, AnyView>,
    #[prop(into, optional)] tools: Option<Callback<String, AnyView>>,
    #[prop(into, optional)] stack_of: Option<Callback<String, usize>>,
    #[prop(into, optional)] accepts: Option<Callback<(String, String), bool>>,
    #[prop(into, optional)] on_target: Option<Callback<String>>,
    #[prop(into, optional)] on_refuse: Option<Callback<(String, String)>>,
    #[prop(into, optional)] on_drop: Option<Callback<Landing>>,
    children: Children,
) -> impl IntoView {
    let target = RwSignal::new(None::<String>);
    let refused = RwSignal::new(None::<String>);
    let before = StoredValue::new(None::<Vec<Zone>>);
    let last_over = StoredValue::new(None::<String>);
    let has_crossed = StoredValue::new(false);
    let reduces_motion = use_prefers_reduced_motion();
    let dnd_id = use_id();
    let context = BoardContext {
        zones,
        target,
        refused,
        label_of,
        zone_label_of,
        face,
        tools,
    };
    let is_welcome = move |card: &str, zone: &str| {
        let Some(accepts) = accepts else {
            return true;
        };
        accepts.run((card.to_string(), zone.to_string()))
    };
    let collision = Callback::new(move |args: CollisionArgs| {
        let hits = zones.with_untracked(|zones| detect_collision(&args, zones));
        if let Some(first) = hits.first() {
            last_over.set_value(Some(first.id.clone()));
            return hits;
        }
        if has_crossed.get_value() {
            last_over.set_value(Some(args.active.clone()));
        }
        let Some(id) = last_over.get_value() else {
            return Vec::new();
        };
        vec![Collision { id, value: 0.0 }]
    });
    let held_label_of = move |card: &str| {
        let zones = zones.get_untracked();
        let held = zone_id_at(&zones, zone_holding(&zones, card));
        held.map(|id| zone_label_of.run(id)).unwrap_or_default()
    };
    let spoken_start = Callback::new(move |event: DragEvent| {
        let zone = held_label_of(&event.active);
        let card = label_of.run(event.active);
        format!("Picked up {card} in {zone}")
    });
    let spoken_over = Callback::new(move |event: DragEvent| {
        let card = label_of.run(event.active.clone());
        let zones = zones.get_untracked();
        let aimed = event.over.and_then(|over| zone_aimed(&zones, &over.id));
        let held = zone_holding(&zones, &event.active);
        let Some(id) = zone_id_at(&zones, aimed) else {
            return format!("{card} is not over a column");
        };
        let is_allowed = aimed == held || is_welcome(&event.active, &id);
        let zone = zone_label_of.run(id);
        if !is_allowed {
            return format!("{zone} cannot take {card}");
        }
        format!("{card} is over {zone}")
    });
    let spoken_end = Callback::new(move |event: DragEvent| {
        let zone = held_label_of(&event.active);
        let card = label_of.run(event.active);
        format!("{card} dropped in {zone}")
    });
    let spoken_cancel = Callback::new(move |event: DragEvent| {
        let card = label_of.run(event.active);
        format!("{card} went back to its place")
    });
    let announcements = Announcements {
        on_drag_start: spoken_start,
        on_drag_over: spoken_over,
        on_drag_end: spoken_end,
        on_drag_cancel: spoken_cancel,
    };
    let start = move |event: DragEvent| {
        let current = zones.get_untracked();
        let held = zone_holding(&current, &event.active);
        target.set(zone_id_at(&current, held));
        before.set_value(Some(current));
    };
    let hover = move |event: DragEvent| {
        let Some(over) = &event.over else {
            return;
        };
        let current = zones.get_untracked();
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
        has_crossed.set_value(true);
        zones.set(carried_across(&current, &event, over));
        if let Some(on_target) = on_target {
            on_target.run(id);
        }
        request_animation_frame(move || has_crossed.set_value(false));
    };
    let finish = move |event: DragEvent| {
        target.set(None);
        refused.set(None);
        let saved = before.get_value();
        before.set_value(None);
        let Some(saved) = saved else {
            return;
        };
        let mut next = zones.get_untracked();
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
            on_refuse.run((event.active.clone(), id));
        }
        if next == saved {
            return;
        }
        let to = zone_id_at(&next, held).unwrap_or_default();
        if let Some(on_drop) = on_drop {
            on_drop.run(Landing {
                card: event.active,
                to,
                before: saved,
            });
        }
    };
    let cancel = move |_: DragEvent| {
        target.set(None);
        refused.set(None);
        let saved = before.get_value();
        before.set_value(None);
        if let Some(saved) = saved {
            zones.set(saved);
        }
    };
    let overlay = move |id: String| {
        let count = stack_of.map(|stack_of| stack_of.run(id.clone()));
        let stack = count.filter(|count| *count > 1);
        let stack = stack.map(|stack| view! { <span class=STACK>{stack}</span> });
        view! {
            <div class=LIFTED>
                {face.run(id)} {stack}
            </div>
        }
    };
    let drop_animation = Signal::derive(move || drop_animation_of(reduces_motion.get()));
    view! {
        <div data-slot="kanban" class="min-w-0">
            <DndContext
                id=dnd_id
                sensors=SENSORS
                collision=collision
                announcements=announcements
                instructions=INSTRUCTIONS
                on_drag_start=start
                on_drag_over=hover
                on_drag_end=finish
                on_drag_cancel=cancel
            >
                <Provider value=context>{children()}</Provider>
                <DragOverlay drop_animation=drop_animation let:id>
                    {overlay(id)}
                </DragOverlay>
            </DndContext>
        </div>
    }
}

#[component]
fn KanbanCard(id: String) -> impl IntoView {
    let board = expect_context::<BoardContext>();
    let reduces_motion = use_prefers_reduced_motion();
    let transition = Signal::derive(move || sort_transition_of(reduces_motion.get()));
    let sortable = use_sortable(id.clone(), transition);
    let style = move || shift_style_of(sortable.transform(), sortable.transition());
    let classes = move || cn(&[CARD, dimmed_of(sortable.is_dragging())]);
    let own_id = StoredValue::new(id.clone());
    let label = move || board.label_of.run(own_id.get_value());
    let tools = board.tools.map(|tools| tools.run(id.clone()));
    view! {
        <li data-ndekoui-dnd=move || sortable.mark() style=style class=classes>
            <div
                role="button"
                tabindex="0"
                aria-pressed=move || sortable.aria_pressed()
                aria-roledescription="sortable"
                aria-describedby=sortable.described_by()
                data-ndekoui-dnd-handle=move || sortable.handle_mark()
                aria-label=label
                class=FACE
            >
                {board.face.run(id)}
            </div>
            {tools}
        </li>
    }
}

#[component]
pub fn KanbanZone(
    #[prop(into)] id: String,
    #[prop(into)] empty: Signal<String>,
    #[prop(into, optional)] cards: MaybeProp<Vec<String>>,
    #[prop(into, optional)] is_folded: Signal<bool>,
    #[prop(into, optional)] class: MaybeProp<String>,
    #[prop(into, optional)] header: Option<ViewFn>,
    #[prop(optional)] children: Option<ChildrenFn>,
) -> impl IntoView {
    let board = expect_context::<BoardContext>();
    let droppable = use_droppable(id.clone());
    let own_id = StoredValue::new(id);
    let children = StoredValue::new(children);
    let mood = Memo::new(move |_| {
        let target = board.target.get();
        let refused = board.refused.get();
        own_id.with_value(|id| mood_of(id, target, refused))
    });
    let classes = move || {
        let caller_classes = class.get().unwrap_or_default();
        cn(&[ZONE, mood.get().tint(), &caller_classes])
    };
    let shown = Memo::new(move |_| {
        if let Some(cards) = cards.get() {
            return cards;
        }
        own_id.with_value(|id| board.zones.with(|zones| cards_in(zones, id)))
    });
    let label = move || board.zone_label_of.run(own_id.get_value());
    view! {
        <section
            data-ndekoui-dnd=move || droppable.mark()
            aria-label=label
            class=classes
        >
            {header.map(|header| header.run())}
            <Show when=move || !is_folded.get()>
                <SortableContext items=shown strategy=SortingStrategy::VerticalList>
                    <ul class="flex flex-col gap-2 empty:hidden">
                        <For
                            each=move || shown.get()
                            key=|card| card.clone()
                            children=|card| view! { <KanbanCard id=card /> }
                        />
                    </ul>
                </SortableContext>
                <Show when=move || shown.with(Vec::is_empty)>
                    <p class=move || {
                        cn(&[EMPTY, mood.get().edge()])
                    }>{move || empty.get()}</p>
                </Show>
                {children.with_value(|children| children.as_ref().map(|children| children()))}
            </Show>
        </section>
    }
}
