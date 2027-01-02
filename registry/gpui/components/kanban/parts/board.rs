use gpui::Role;
use ndekoui_gpui::dnd::{
    Activation, Announcements, Collision, CollisionArgs, DndContext, DragEvent, DragOverlay,
    DropAnimation, Sensors, SortTransition, SortableContext, SortingStrategy,
    sortable_keyboard_coordinates, use_droppable, use_sortable,
};
use ndekoui_gpui::html;
use ndekoui_gpui::prelude::*;
use ndekoui_gpui::time::Frames;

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

pub fn lanes_look() -> Look {
    Look::new()
        .flex()
        .items_start()
        .gap_3()
        .overflow_x_scroll()
        .p_1()
}

pub fn lane_look() -> Look {
    Look::new().min_w(rems(15.0)).flex_1()
}

fn zone_look() -> Look {
    Look::new()
        .flex()
        .min_w_0()
        .flex_col()
        .gap_2()
        .rounded(theme().radius_xl)
        .p_2()
        .transition(Moves::COLORS, 150, Curve::Default)
}

fn card_look() -> Look {
    Look::new()
        .bg(theme().card)
        .ring(theme().hairline, theme().border)
        .relative()
        .rounded(theme().radius_lg)
        .shadow_css(&[BoxShadow::new(px(0.0), px(1.0), black().opacity(0.04)).blur_radius(px(2.0))])
}

fn face_look() -> Look {
    Look::new()
        .cursor_grab()
        .rounded(theme().radius_lg)
        .p_2p5()
        .text_size(px(13.0))
        .select_none()
        .focus_visible(|look| look.ring(px(3.0), theme().ring.opacity(0.25)))
        .active(|look| look.cursor_grabbing())
}

fn lifted_look() -> Look {
    Look::new()
        .surface_raised()
        .relative()
        .cursor_grabbing()
        .rounded(theme().radius_lg)
        .p_2p5()
        .text_size(px(13.0))
}

fn stack_look() -> Look {
    Look::new()
        .bg(theme().primary)
        .text_color(theme().primary_foreground)
        .absolute()
        .right_neg_2()
        .top_neg_2()
        .flex()
        .h_5()
        .min_w_5()
        .items_center()
        .justify_center()
        .rounded_full()
        .px_1p5()
        .text_xs()
        .line_height(rems(1.0))
        .font_weight(FontWeight::MEDIUM)
        .tabular()
}

fn empty_look() -> Look {
    Look::new()
        .hairline_border()
        .text_color(theme().muted_foreground)
        .flex()
        .min_h_16()
        .items_center()
        .justify_center()
        .rounded(theme().radius_lg)
        .border_dashed()
        .px_3()
        .text_center()
        .text_xs()
        .line_height(rems(1.0))
        .transition(Moves::COLORS, 150, Curve::Default)
}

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
    fn tint(self) -> Look {
        match self {
            Self::Calm => Look::new().bg(theme().foreground.opacity(0.03)),
            Self::Aimed => Look::new().bg(theme().primary.opacity(0.08)),
            Self::Refusing => Look::new().bg(theme().destructive.opacity(0.08)),
        }
    }

    fn edge(self) -> Look {
        match self {
            Self::Calm => Look::new().border_color(theme().foreground.opacity(0.2)),
            Self::Aimed => Look::new().border_color(theme().primary.opacity(0.5)),
            Self::Refusing => Look::new().border_color(theme().destructive.opacity(0.5)),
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

fn dimmed_of(is_dragging: bool) -> Look {
    if is_dragging {
        return Look::new().opacity(0.4);
    }
    Look::new()
}

fn zone_id_at(zones: &[Zone], index: Option<usize>) -> Option<String> {
    index.map(|index| zones[index].id.clone())
}

#[derive(Clone)]
struct BoardContext {
    zones: Signal<Vec<Zone>>,
    target: Signal<Option<String>>,
    refused: Signal<Option<String>>,
    label_of: Callback<String, String>,
    zone_label_of: Callback<String, String>,
    face: Callback<String, AnyElement>,
    tools: Option<Callback<String, AnyElement>>,
}

async fn settle(has_crossed: CopyValue<bool>) {
    let mut frames = Frames::start();
    frames.next().await;
    has_crossed.set(false);
}

pub struct KanbanBoard {
    key: Key,
    zones: Signal<Vec<Zone>>,
    label_of: Callback<String, String>,
    zone_label_of: Callback<String, String>,
    face: Callback<String, AnyElement>,
    tools: Option<Callback<String, AnyElement>>,
    stack_of: Option<Callback<String, usize>>,
    accepts: Option<Callback<(String, String), bool>>,
    on_target: Option<Callback<String>>,
    on_refuse: Option<Callback<(String, String)>>,
    on_drop: Option<Callback<Landing>>,
    children: Vec<AnyElement>,
}

component!(KanbanBoard);

#[allow(dead_code)]
impl KanbanBoard {
    #[track_caller]
    pub fn new(
        zones: Signal<Vec<Zone>>,
        label_of: impl Fn(String) -> String + 'static,
        zone_label_of: impl Fn(String) -> String + 'static,
        face: impl Fn(String) -> AnyElement + 'static,
    ) -> Self {
        Self {
            key: Key::here(),
            zones,
            label_of: Callback::new(label_of),
            zone_label_of: Callback::new(zone_label_of),
            face: Callback::new(face),
            tools: None,
            stack_of: None,
            accepts: None,
            on_target: None,
            on_refuse: None,
            on_drop: None,
            children: Vec::new(),
        }
    }

    pub fn tools(mut self, tools: impl Fn(String) -> AnyElement + 'static) -> Self {
        self.tools = Some(Callback::new(tools));
        self
    }

    pub fn stack_of(mut self, stack_of: impl Fn(String) -> usize + 'static) -> Self {
        self.stack_of = Some(Callback::new(stack_of));
        self
    }

    pub fn accepts(mut self, accepts: impl Fn((String, String)) -> bool + 'static) -> Self {
        self.accepts = Some(Callback::new(accepts));
        self
    }

    pub fn on_target(mut self, on_target: impl Fn(String) + 'static) -> Self {
        self.on_target = Some(Callback::new(on_target));
        self
    }

    pub fn on_refuse(mut self, on_refuse: impl Fn((String, String)) + 'static) -> Self {
        self.on_refuse = Some(Callback::new(on_refuse));
        self
    }

    pub fn on_drop(mut self, on_drop: impl Fn(Landing) + 'static) -> Self {
        self.on_drop = Some(Callback::new(on_drop));
        self
    }
}

impl ParentElement for KanbanBoard {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

impl RenderOnce for KanbanBoard {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            zones,
            label_of,
            zone_label_of,
            face,
            tools,
            stack_of,
            accepts,
            on_target,
            on_refuse,
            on_drop,
            children,
            ..
        } = self;

        let zones = zones;
        let target = use_signal(window, cx, || None::<String>);
        let refused = use_signal(window, cx, || None::<String>);
        let before = use_hook(window, cx, || CopyValue::new(None::<Vec<Zone>>));
        let last_over = use_hook(window, cx, || CopyValue::new(None::<String>));
        let has_crossed = use_hook(window, cx, || CopyValue::new(false));
        let reduces_motion = use_prefers_reduced_motion(window, cx);
        let dnd_id = use_id(window, cx);

        let is_welcome = move |card: &str, zone: &str| {
            let Some(accepts) = accepts.clone() else {
                return true;
            };
            accepts.call((card.to_string(), zone.to_string()))
        };
        let collision = use_callback(window, cx, {
            let has_crossed = has_crossed.clone();
            let zones = zones.clone();
            move |args: CollisionArgs| {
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
            }
        });
        let held_label_of = {
            let zone_label_of = zone_label_of.clone();
            let zones = zones.clone();
            move |card: &str| {
                let zones = zones.peek();
                let held = zone_id_at(&zones, zone_holding(&zones, card));
                held.map(|id| zone_label_of.call(id)).unwrap_or_default()
            }
        };
        let spoken_start = use_callback(window, cx, {
            let held_label_of = held_label_of.clone();
            let label_of = label_of.clone();
            move |event: DragEvent| {
                let zone = held_label_of(&event.active);
                let card = label_of.call(event.active);
                format!("Picked up {card} in {zone}")
            }
        });
        let spoken_over = use_callback(window, cx, {
            let is_welcome = is_welcome.clone();
            let label_of = label_of.clone();
            let zone_label_of = zone_label_of.clone();
            let zones = zones.clone();
            move |event: DragEvent| {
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
            }
        });
        let spoken_end = use_callback(window, cx, {
            let label_of = label_of.clone();
            move |event: DragEvent| {
                let zone = held_label_of(&event.active);
                let card = label_of.call(event.active);
                format!("{card} dropped in {zone}")
            }
        });
        let spoken_cancel = use_callback(window, cx, {
            let label_of = label_of.clone();
            move |event: DragEvent| {
                let card = label_of.call(event.active);
                format!("{card} went back to its place")
            }
        });
        let announcements = Announcements {
            on_drag_start: spoken_start,
            on_drag_over: spoken_over,
            on_drag_end: spoken_end,
            on_drag_cancel: spoken_cancel,
        };
        let start = {
            let before = before.clone();
            let target = target.clone();
            let zones = zones.clone();
            move |event: DragEvent| {
                let current = zones.cloned();
                let held = zone_holding(&current, &event.active);
                target.set(zone_id_at(&current, held));
                before.set(Some(current));
            }
        };
        let hover = {
            let refused = refused.clone();
            let target = target.clone();
            let zones = zones.clone();
            move |event: DragEvent| {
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
                if let Some(on_target) = on_target.clone() {
                    on_target.call(id);
                }
                spawn(settle(has_crossed));
            }
        };
        let finish = {
            let before = before.clone();
            let refused = refused.clone();
            let target = target.clone();
            let zones = zones.clone();
            move |event: DragEvent| {
                target.set(None);
                refused.set(None);
                let Some(before) = std::mem::take(&mut *before.write()) else {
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
                if let (true, Some(on_refuse), Some(id)) =
                    (is_refused, on_refuse.clone(), zone_id_at(&next, aimed))
                {
                    on_refuse.call((event.active.clone(), id));
                }
                if next == before {
                    return;
                }
                let to = zone_id_at(&next, held).unwrap_or_default();
                if let Some(on_drop) = on_drop.clone() {
                    on_drop.call(Landing {
                        card: event.active,
                        to,
                        before,
                    });
                }
            }
        };
        let cancel = {
            let refused = refused.clone();
            let target = target.clone();
            let zones = zones.clone();
            move |_: DragEvent| {
                target.set(None);
                refused.set(None);
                if let Some(before) = std::mem::take(&mut *before.write()) {
                    zones.set(before);
                }
            }
        };
        let overlay = use_callback(window, cx, {
            let face = face.clone();
            move |id: String| {
                let count = stack_of.clone().map(|stack_of| stack_of.call(id.clone()));
                let stack = count.filter(|count| *count > 1);
                div()
                    .look(lifted_look())
                    .child(face.call(id))
                    .when_some(stack, |parent, stack| {
                        parent.child(div().look(stack_look()).child(stack.to_string()))
                    })
                    .into_any_element()
            }
        });
        let root = html::tag()
            .look(Look::new().min_w_0())
            .data("slot=kanban", true)
            .child(
                DndContext::new()
                    .id(dnd_id)
                    .sensors(SENSORS)
                    .collision(move |event| collision.call(event))
                    .announcements(announcements)
                    .instructions(INSTRUCTIONS)
                    .on_drag_start(start)
                    .on_drag_over(hover)
                    .on_drag_end(finish)
                    .on_drag_cancel(cancel)
                    .children(children)
                    .child(
                        DragOverlay::new()
                            .drop_animation(drop_animation_of(reduces_motion()))
                            .render(move |event| overlay.call(event)),
                    ),
            );
        provide(
            BoardContext {
                zones,
                target,
                refused,
                label_of,
                zone_label_of,
                face,
                tools,
            },
            root,
        )
    }
}

struct KanbanCard {
    key: Key,
    id: String,
}

component!(KanbanCard);

impl KanbanCard {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            id: String::new(),
        }
    }

    pub fn id(mut self, id: impl Into<String>) -> Self {
        self.id = id.into();
        self
    }
}

impl RenderOnce for KanbanCard {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self { id, .. } = self;

        let board = use_context::<BoardContext>(window, cx);
        let reduces_motion = use_prefers_reduced_motion(window, cx);
        let sortable = use_sortable(window, cx, id.clone(), sort_transition_of(reduces_motion()));
        let looks = cn([card_look(), dimmed_of(sortable.is_dragging())]);
        let label = board.label_of.call(id.clone());
        let tools = board.tools.map(|tools| tools.call(id.clone()));
        div()
            .look(looks)
            .child(
                html::tag()
                    .look(face_look())
                    .role(Role::Button)
                    .tabindex(0)
                    .aria_pressed(sortable.aria_pressed())
                    .aria_label(label)
                    .child(board.face.call(id))
                    .carried(sortable.handle()),
            )
            .children(tools)
            .carried(sortable)
    }
}

pub struct KanbanZone {
    key: Key,
    id: String,
    empty: String,
    cards: Option<Vec<String>>,
    is_folded: bool,
    look: Option<Look>,
    header: Option<AnyElement>,
    children: Vec<AnyElement>,
}

component!(KanbanZone);
ndekoui_gpui::default_new!(KanbanZone);

#[allow(dead_code)]
impl KanbanZone {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            id: String::new(),
            empty: String::new(),
            cards: None,
            is_folded: false,
            look: None,
            header: None,
            children: Vec::new(),
        }
    }

    pub fn id(mut self, id: impl Into<String>) -> Self {
        self.id = id.into();
        self
    }

    pub fn empty(mut self, empty: impl Into<String>) -> Self {
        self.empty = empty.into();
        self
    }

    pub fn cards(mut self, cards: Vec<String>) -> Self {
        self.cards = Some(cards);
        self
    }

    pub fn is_folded(mut self, is_folded: bool) -> Self {
        self.is_folded = is_folded;
        self
    }

    pub fn look(mut self, look: Look) -> Self {
        self.look = Some(look);
        self
    }

    pub fn header(mut self, header: impl IntoElement) -> Self {
        self.header = Some(header.into_any_element());
        self
    }
}

impl ParentElement for KanbanZone {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

impl RenderOnce for KanbanZone {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            id,
            empty,
            cards,
            is_folded,
            look,
            header,
            children,
            ..
        } = self;

        let board = use_context::<BoardContext>(window, cx);
        let droppable = use_droppable(window, cx, id.clone());
        let mood = mood_of(&id, (board.target)(), (board.refused)());
        let caller_looks = look.unwrap_or_default();
        let looks = cn([zone_look(), mood.tint(), caller_looks]);
        let shown = cards.unwrap_or_else(|| cards_in(&board.zones.read(), &id));
        let is_empty = shown.is_empty();
        let label = board.zone_label_of.call(id);
        div()
            .look(looks)
            .role(Role::Region)
            .aria_label(label)
            .children(header)
            .when(!is_folded, |parent| {
                parent
                    .child(
                        SortableContext::new()
                            .items(shown.clone())
                            .strategy(SortingStrategy::VerticalList)
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .flex()
                                            .flex_col()
                                            .gap_2()
                                            .empty(|look| look.hidden()),
                                    )
                                    .role(Role::List)
                                    .children(
                                        shown.into_iter().map(|card| {
                                            KanbanCard::new().key(card.clone()).id(card)
                                        }),
                                    ),
                            ),
                    )
                    .when(is_empty, |parent| {
                        parent.child(div().look(cn([empty_look(), mood.edge()])).child(empty))
                    })
                    .children(children)
            })
            .child(droppable.probe())
    }
}
