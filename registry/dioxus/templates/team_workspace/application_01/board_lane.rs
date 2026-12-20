use std::collections::{HashMap, HashSet};

use dioxus::prelude::*;
use ndekoui_dioxus::cn;
use ndekoui_dioxus::dnd::{
    SortTransition, SortableContext, SortingStrategy, use_droppable, use_sortable,
};
use ndekoui_dioxus::icons::{Icon, IconProps, PlusIcon};
use ndekoui_dioxus::motion::{Length, PresenceMotion, Target, use_presence};
use ndekoui_dioxus::use_prefers_reduced_motion;

use crate::components::core::motion_number::MotionNumber;
use crate::components::lib::motion_presets::FADE;
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::input::Input;

use super::board_model::{BoardCard, LaneId, lane_meta_of};
use super::card_parts::{CARD_SURFACE, TRACKED_CARD, TaskCardBody, format_duration};

const SORT_TRANSITION: SortTransition = SortTransition {
    duration_ms: 220,
    easing: "cubic-bezier(0.23, 1, 0.32, 1)",
};

const CARD_HIDDEN: Target = Target {
    height: Some(Length::Px(0.0)),
    opacity: Some(0.0),
    css: &[("overflow", "hidden")],
    ..Target::NONE
};

const CARD_PRESENCE: PresenceMotion = PresenceMotion {
    initial: CARD_HIDDEN,
    animate: Target {
        height: Some(Length::Auto),
        opacity: Some(1.0),
        rest_css: &[("overflow", "visible")],
        ..Target::NONE
    },
    exit: CARD_HIDDEN,
    transition: FADE,
    delay: 0.0,
    exit_transition: FADE,
    exit_delay: 0.0,
};

const CARD_FADE: PresenceMotion = PresenceMotion {
    initial: Target {
        opacity: Some(0.0),
        ..Target::NONE
    },
    animate: Target {
        opacity: Some(1.0),
        ..Target::NONE
    },
    exit: Target {
        opacity: Some(0.0),
        ..Target::NONE
    },
    transition: FADE,
    delay: 0.0,
    exit_transition: FADE,
    exit_delay: 0.0,
};

const LANE: &str =
    "flex max-h-full w-72 shrink-0 snap-start flex-col rounded-xl transition-colors duration-150";

const CARD_GRAB: &str = "focus-visible:ring-ring/25 cursor-grab touch-manipulation outline-none focus-visible:ring-[3px] active:cursor-grabbing";

const CARD_PAINT: &str = "[contain-intrinsic-size:auto_9rem] [content-visibility:auto]";

const EMPTY_LANE: &str = "hairline-border text-muted-foreground flex h-20 items-center justify-center rounded-lg border-dashed px-3 text-center text-xs transition-colors duration-150";

const CREATE_ROW: &str = "text-muted-foreground hover:bg-foreground/5 hover:text-foreground focus-visible:ring-ring/25 flex h-8 w-full shrink-0 cursor-pointer items-center gap-2 rounded-md px-2 text-[13px] transition-colors duration-150 outline-none focus-visible:ring-[3px]";

/// `scrollIntoView({ block: 'nearest' })`, whose `inline` is `nearest` too.
const NEAREST: ScrollToOptions = ScrollToOptions {
    behavior: ScrollBehavior::Instant,
    vertical: ScrollLogicalPosition::Nearest,
    horizontal: ScrollLogicalPosition::Nearest,
};

fn sort_transition_of(should_reduce_motion: bool) -> Option<SortTransition> {
    if should_reduce_motion {
        return None;
    }
    Some(SORT_TRANSITION)
}

fn card_variants_of(should_reduce_motion: bool) -> PresenceMotion {
    if should_reduce_motion {
        return CARD_FADE;
    }
    CARD_PRESENCE
}

fn task_count_label(count: usize) -> String {
    if count == 1 {
        return String::from("1 task");
    }
    format!("{count} tasks")
}

/// `icon` drawn with `class` and `stroke_width`.
fn glyph_of(icon: Icon, class: &'static str, stroke_width: f64) -> Element {
    let props = IconProps {
        class: Some(class.to_string()),
        stroke_width: Some(stroke_width),
        ..IconProps::default()
    };
    icon(props)
}

/// The ids whose card is known, as `taskIds.filter((taskId) => Boolean(tasks[taskId]))`.
fn shown_ids_of(task_ids: Vec<String>, tasks: &HashMap<String, BoardCard>) -> Vec<String> {
    let known = task_ids
        .into_iter()
        .filter(|task_id| tasks.contains_key(task_id));
    known.collect()
}

fn card_label_of(task: &BoardCard) -> String {
    let worked = format_duration(task.worked_minutes);
    format!("{} {}, {worked} worked", task.number, task.title)
}

fn tracked_class_of(is_tracked: bool) -> &'static str {
    if is_tracked {
        return TRACKED_CARD;
    }
    ""
}

fn dragging_class_of(is_dragging: bool) -> &'static str {
    if is_dragging {
        return "opacity-40";
    }
    ""
}

fn lane_tint_of(is_target: bool) -> &'static str {
    if is_target {
        return "bg-primary/[0.06]";
    }
    "bg-foreground/[0.03]"
}

fn empty_border_of(is_target: bool) -> &'static str {
    if is_target {
        return "border-primary/40";
    }
    "border-foreground/20"
}

/// The card's inline style, as `{ transform: CSS.Translate.toString(transform),
/// transition }`: none while the card rests.
fn card_style_of(transform: Option<String>, transition: Option<String>) -> Option<String> {
    let mut parts = Vec::new();
    if let Some(transform) = transform {
        parts.push(format!("transform:{transform}"));
    }
    if let Some(transition) = transition {
        parts.push(format!("transition:{transition}"));
    }
    if parts.is_empty() {
        return None;
    }
    Some(parts.join(";"))
}

/// The field takes the focus once it is in the page, as React's `autoFocus`.
fn focus_mounted(event: MountedEvent) {
    spawn(async move {
        let _ = event.set_focus(true).await;
    });
}

fn scroll_mounted(event: MountedEvent) {
    spawn(async move {
        let _ = event.scroll_to_with_options(NEAREST).await;
    });
}

fn close_on_escape(event: KeyboardEvent, on_close: EventHandler<()>) {
    if event.key() != Key::Escape {
        return;
    }
    event.prevent_default();
    on_close.call(());
}

/// The number of cards in a lane, rolling when it changes.
#[component]
fn LaneCount(value: usize) -> Element {
    let label = task_count_label(value);
    rsx! {
        span { class: "bg-foreground/[0.06] text-muted-foreground inline-flex h-5 min-w-5 items-center justify-center rounded-sm px-1.5 text-xs tabular-nums",
            span { "aria-hidden": "true", class: "inline-flex",
                MotionNumber { value: value as f64 }
            }
            span { class: "sr-only", " {label}" }
        }
    }
}

/// The lane's glyph on a tile in the lane's color.
#[component]
fn LaneTile(lane: LaneId) -> Element {
    let meta = lane_meta_of(lane);
    let tile_style = format!("--chip:{}", meta.color);
    let glyph = glyph_of(meta.icon, "size-3", 2.25);
    rsx! {
        span {
            style: tile_style,
            class: "chip-3d flex size-5 shrink-0 items-center justify-center rounded-md",
            {glyph}
        }
    }
}

/// A card that drags within its lane and across lanes, and grows in when
/// it is new.
#[component]
fn SortableTaskCard(task: BoardCard, is_new: bool) -> Element {
    let should_reduce_motion = use_prefers_reduced_motion();
    let reduces_motion = should_reduce_motion();
    let sortable = use_sortable(task.id.clone(), sort_transition_of(reduces_motion));
    // A new card enters from its hidden look once it is in the page, as
    // `initial='hidden'`; the others start at rest, as `initial={false}`.
    let mut is_shown = use_signal(|| !is_new);
    use_effect(move || is_shown.set(true));
    let presence = use_presence(is_shown(), card_variants_of(reduces_motion));
    let card_style = card_style_of(sortable.transform(), sortable.transition());
    let tracked = tracked_class_of(task.is_tracked);
    let dragging = dragging_class_of(sortable.is_dragging());
    let class = cn(&[CARD_SURFACE, tracked, CARD_GRAB, CARD_PAINT, dragging]);
    let label = card_label_of(&task);
    rsx! {
        if presence.is_mounted() {
            li {
                style: presence.style(),
                "data-ndekoui-presence": presence.mark(),
                onmounted: move |event| presence.on_mounted(event),
                div {
                    "data-ndekoui-dnd": sortable.mark(),
                    style: card_style,
                    role: "button",
                    tabindex: "0",
                    "aria-disabled": "false",
                    "aria-pressed": sortable.aria_pressed(),
                    "aria-roledescription": "sortable",
                    "aria-describedby": sortable.described_by(),
                    "data-ndekoui-dnd-handle": sortable.handle_mark(),
                    aria_label: label,
                    class,
                    TaskCardBody { task: task.clone() }
                }
            }
        }
    }
}

/// The form at the foot of a lane that creates a task from its title.
#[component]
fn LaneComposer(
    lane_label: &'static str,
    on_create: EventHandler<String>,
    on_close: EventHandler<()>,
) -> Element {
    let mut title = use_signal(String::new);
    let form_class = cn(&[CARD_SURFACE, "flex flex-col gap-2 p-2"]);
    let field_label = format!("Title of the new task in {lane_label}");
    let create = move |event: FormEvent| {
        event.prevent_default();
        let text = title.cloned();
        let trimmed = text.trim().to_string();
        if trimmed.is_empty() {
            return;
        }
        on_create.call(trimmed);
        title.set(String::new());
    };
    rsx! {
        form { onmounted: scroll_mounted, onsubmit: create, class: form_class,
            Input {
                value: title(),
                placeholder: "Task title",
                aria_label: field_label,
                on_value_change: move |next: String| title.set(next),
                onkeydown: move |event: KeyboardEvent| close_on_escape(event, on_close),
                onmounted: focus_mounted,
            }
            div { class: "flex items-center justify-end gap-1",
                Button {
                    r#type: "button",
                    variant: ButtonVariant::Ghost,
                    size: ButtonSize::Sm,
                    onclick: move |_| on_close.call(()),
                    "Cancel"
                }
                Button { r#type: "submit", size: ButtonSize::Sm, "Add task" }
            }
        }
    }
}

/// A tinted lane whose body scrolls on its own. It takes drops anywhere, even
/// when empty.
#[component]
pub fn BoardLane(
    lane: LaneId,
    task_ids: Vec<String>,
    tasks: Memo<HashMap<String, BoardCard>>,
    new_task_ids: Signal<HashSet<String>>,
    is_target: bool,
    is_composer_open: bool,
    empty_line: &'static str,
    menu: Option<Element>,
    on_open_composer: EventHandler<LaneId>,
    on_close_composer: EventHandler<()>,
    on_create_task: EventHandler<(LaneId, String)>,
) -> Element {
    let meta = lane_meta_of(lane);
    let droppable = use_droppable(lane.value().to_string());
    let all_tasks = tasks.read();
    let shown_ids = shown_ids_of(task_ids, &all_tasks);
    let is_empty = shown_ids.is_empty();
    let add_label = format!("Add a task to {}", meta.label);
    let section_class = cn(&[LANE, lane_tint_of(is_target)]);
    let empty_class = cn(&[EMPTY_LANE, empty_border_of(is_target)]);
    let new_ids = new_task_ids.read();
    rsx! {
        section {
            "data-ndekoui-dnd": droppable.mark(),
            aria_label: meta.label,
            class: section_class,
            header { class: "flex h-11 shrink-0 items-center gap-2 pr-1.5 pl-3",
                LaneTile { lane }
                h2 { class: "min-w-0 truncate text-[13px] font-semibold", "{meta.label}" }
                LaneCount { value: shown_ids.len() }
                div { class: "ml-auto flex items-center",
                    Button {
                        variant: ButtonVariant::Ghost,
                        size: ButtonSize::IconSm,
                        aria_label: add_label,
                        onclick: move |_| on_open_composer.call(lane),
                        class: "text-muted-foreground",
                        PlusIcon {}
                    }
                    {menu}
                }
            }
            div { class: "flex min-h-0 flex-1 flex-col gap-2 overflow-y-auto px-2 pt-0.5 pb-2",
                SortableContext {
                    items: shown_ids.clone(),
                    strategy: SortingStrategy::VerticalList,
                    ul { class: "flex flex-col gap-2",
                        for task_id in shown_ids.iter() {
                            SortableTaskCard {
                                key: "{task_id}",
                                task: all_tasks[task_id].clone(),
                                is_new: new_ids.contains(task_id),
                            }
                        }
                    }
                }
                if is_empty {
                    div { class: empty_class, "{empty_line}" }
                }
                if is_composer_open {
                    LaneComposer {
                        lane_label: meta.label,
                        on_create: move |title: String| on_create_task.call((lane, title)),
                        on_close: on_close_composer,
                    }
                } else {
                    button {
                        r#type: "button",
                        onclick: move |_| on_open_composer.call(lane),
                        class: CREATE_ROW,
                        PlusIcon { class: "size-4" }
                        "Create task"
                    }
                }
            }
        }
    }
}
