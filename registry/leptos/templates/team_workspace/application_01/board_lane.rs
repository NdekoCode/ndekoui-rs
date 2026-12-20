use std::collections::{HashMap, HashSet};

use leptos::ev;
use leptos::html;
use leptos::prelude::*;
use leptos::wasm_bindgen::JsCast;
use leptos::web_sys::Element;
use leptos::web_sys::js_sys::{Function, Object, Reflect};
use ndekoui_leptos::cn;
use ndekoui_leptos::dnd::{
    SortTransition, SortableContext, SortingStrategy, use_droppable, use_sortable,
};
use ndekoui_leptos::icons::{Icon, IconProps, PlusIcon};
use ndekoui_leptos::motion::{Length, PresenceMotion, Target, use_presence};
use ndekoui_leptos::use_prefers_reduced_motion;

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
fn glyph_of(icon: Icon, class: &'static str, stroke_width: f64) -> AnyView {
    let props = IconProps::builder()
        .class(class)
        .stroke_width(stroke_width)
        .build();
    icon(props)
}

/// The ids whose card is known, as `taskIds.filter((taskId) => Boolean(tasks[taskId]))`.
fn shown_ids_of(task_ids: Vec<String>, tasks: &HashMap<String, BoardCard>) -> Vec<String> {
    let known = task_ids
        .into_iter()
        .filter(|task_id| tasks.contains_key(task_id));
    known.collect()
}

fn is_tracked_card(task: Option<&BoardCard>) -> bool {
    task.is_some_and(|task| task.is_tracked)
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

/// `element.scrollIntoView({ block: 'nearest' })`.
fn scroll_nearest(element: &Element) {
    let options = Object::new();
    let _ = Reflect::set(&options, &"block".into(), &"nearest".into());
    let method = Reflect::get(element, &"scrollIntoView".into());
    let Ok(method) = method else {
        return;
    };
    let Ok(scroll) = method.dyn_into::<Function>() else {
        return;
    };
    let _ = scroll.call1(element, &options);
}

/// The number of cards in a lane, rolling when it changes.
#[component]
fn LaneCount(#[prop(into)] value: Signal<usize>) -> impl IntoView {
    let number = Signal::derive(move || value.get() as f64);
    let label = move || format!(" {}", task_count_label(value.get()));
    view! {
        <span class="bg-foreground/[0.06] text-muted-foreground inline-flex h-5 min-w-5 items-center justify-center rounded-sm px-1.5 text-xs tabular-nums">
            <span aria-hidden="true" class="inline-flex">
                <MotionNumber value=number />
            </span>
            <span class="sr-only">{label}</span>
        </span>
    }
}

/// The lane's glyph on a tile in the lane's color.
#[component]
fn LaneTile(lane: LaneId) -> impl IntoView {
    let meta = lane_meta_of(lane);
    let tile_style = format!("--chip:{}", meta.color);
    let glyph = glyph_of(meta.icon, "size-3", 2.25);
    view! {
        <span
            style=tile_style
            class="chip-3d flex size-5 shrink-0 items-center justify-center rounded-md"
        >
            {glyph}
        </span>
    }
}

/// A card of the lane. It follows its task's card, as React re-renders it
/// when the task changes.
#[component]
fn SortableTaskCard(
    task_id: String,
    #[prop(into)] task: Signal<Option<BoardCard>>,
    is_new: bool,
) -> impl IntoView {
    let should_reduce_motion = use_prefers_reduced_motion();
    let card_variants = Signal::derive(move || card_variants_of(should_reduce_motion.get()));
    let sort_transition = Signal::derive(move || sort_transition_of(should_reduce_motion.get()));
    let sortable = use_sortable(task_id, sort_transition);
    // A new card enters from its hidden look once it is in the page, as
    // `initial='hidden'`; the others start at rest, as `initial={false}`.
    let is_shown = RwSignal::new(!is_new);
    let presence = use_presence(is_shown, card_variants);
    Effect::new(move |_| is_shown.set(true));
    let label = move || {
        let card = task.get()?;
        Some(card_label_of(&card))
    };
    let body = move || {
        let card = task.get()?;
        Some(view! { <TaskCardBody task=card /> })
    };
    let style = move || card_style_of(sortable.transform(), sortable.transition());
    let class = move || {
        let is_tracked = task.with(|task| is_tracked_card(task.as_ref()));
        let tracked = tracked_class_of(is_tracked);
        let dragging = dragging_class_of(sortable.is_dragging());
        cn(&[CARD_SURFACE, tracked, CARD_GRAB, CARD_PAINT, dragging])
    };
    view! {
        <Show when=move || presence.is_mounted()>
            <li style=move || presence.style() node_ref=presence.node()>
                <div
                    data-ndekoui-dnd=move || sortable.mark()
                    style=style
                    role="button"
                    tabindex="0"
                    aria-disabled="false"
                    aria-pressed=move || sortable.aria_pressed()
                    aria-roledescription="sortable"
                    aria-describedby=sortable.described_by()
                    data-ndekoui-dnd-handle=move || sortable.handle_mark()
                    aria-label=label
                    class=class
                >
                    {body}
                </div>
            </li>
        </Show>
    }
}

/// The form at the foot of a lane that creates a task from its title.
#[component]
fn LaneComposer(
    lane_label: &'static str,
    on_create: Callback<String>,
    on_close: Callback<()>,
) -> impl IntoView {
    let title = RwSignal::new(String::new());
    let form = NodeRef::<html::Form>::new();
    let field = NodeRef::<html::Input>::new();
    // The field takes the focus once it is in the page, as React's `autoFocus`.
    Effect::new(move |_| {
        let Some(input) = field.get() else {
            return;
        };
        let _ = input.focus();
    });
    Effect::new(move |_| {
        let Some(form) = form.get() else {
            return;
        };
        scroll_nearest(&form);
    });
    let change_title = move |next: String| title.set(next);
    let handle_key_down = move |event: ev::KeyboardEvent| {
        if event.key() == "Escape" {
            event.prevent_default();
            on_close.run(());
        }
    };
    let create = move |event: ev::SubmitEvent| {
        event.prevent_default();
        let trimmed = title.with_untracked(|title| title.trim().to_string());
        if trimmed.is_empty() {
            return;
        }
        on_create.run(trimmed);
        title.set(String::new());
    };
    let form_class = cn(&[CARD_SURFACE, "flex flex-col gap-2 p-2"]);
    let field_label = format!("Title of the new task in {lane_label}");
    view! {
        <form node_ref=form on:submit=create class=form_class>
            <Input
                node_ref=field
                value=title
                on_value_change=change_title
                attr:placeholder="Task title"
                attr:aria-label=field_label
                on:keydown=handle_key_down
            />
            <div class="flex items-center justify-end gap-1">
                <Button
                    r#type="button"
                    variant=ButtonVariant::Ghost
                    size=ButtonSize::Sm
                    on_click=move |_: ev::MouseEvent| on_close.run(())
                >
                    "Cancel"
                </Button>
                <Button r#type="submit" size=ButtonSize::Sm>
                    "Add task"
                </Button>
            </div>
        </form>
    }
}

/// A tinted lane whose body scrolls on its own. It takes drops anywhere, even
/// when empty.
#[component]
pub fn BoardLane(
    lane: LaneId,
    #[prop(into)] task_ids: Signal<Vec<String>>,
    #[prop(into)] tasks: Signal<HashMap<String, BoardCard>>,
    #[prop(into)] new_task_ids: Signal<HashSet<String>>,
    #[prop(into)] is_target: Signal<bool>,
    #[prop(into)] is_composer_open: Signal<bool>,
    #[prop(into)] empty_line: Signal<&'static str>,
    #[prop(optional, into)] menu: Option<ViewFn>,
    on_open_composer: Callback<LaneId>,
    on_close_composer: Callback<()>,
    on_create_task: Callback<(LaneId, String)>,
) -> impl IntoView {
    let meta = lane_meta_of(lane);
    let droppable = use_droppable(lane.value().to_string());
    let shown_ids = Memo::new(move |_| {
        let ids = task_ids.get();
        tasks.with(|tasks| shown_ids_of(ids, tasks))
    });
    let count = Signal::derive(move || shown_ids.with(Vec::len));
    let is_empty = move || shown_ids.with(Vec::is_empty);
    let add_label = format!("Add a task to {}", meta.label);
    let section_class = move || cn(&[LANE, lane_tint_of(is_target.get())]);
    let empty_class = move || cn(&[EMPTY_LANE, empty_border_of(is_target.get())]);
    let open_composer = move |_: ev::MouseEvent| on_open_composer.run(lane);
    let create_task = Callback::new(move |title: String| on_create_task.run((lane, title)));
    let card_of = move |task_id: String| {
        let card_id = task_id.clone();
        let task = Memo::new(move |_| tasks.with(|tasks| tasks.get(&card_id).cloned()));
        let is_new = new_task_ids.with_untracked(|ids| ids.contains(&task_id));
        view! { <SortableTaskCard task_id=task_id task=task is_new=is_new /> }
    };
    let create_row = move || {
        view! {
            <button type="button" on:click=open_composer class=CREATE_ROW>
                <PlusIcon class="size-4" />
                "Create task"
            </button>
        }
    };
    view! {
        <section data-ndekoui-dnd=move || droppable.mark() aria-label=meta.label class=section_class>
            <header class="flex h-11 shrink-0 items-center gap-2 pr-1.5 pl-3">
                <LaneTile lane=lane />
                <h2 class="min-w-0 truncate text-[13px] font-semibold">{meta.label}</h2>
                <LaneCount value=count />
                <div class="ml-auto flex items-center">
                    <Button
                        variant=ButtonVariant::Ghost
                        size=ButtonSize::IconSm
                        attr:aria-label=add_label
                        on_click=open_composer
                        class="text-muted-foreground"
                    >
                        <PlusIcon />
                    </Button>
                    {menu.map(|menu| menu.run())}
                </div>
            </header>
            <div class="flex min-h-0 flex-1 flex-col gap-2 overflow-y-auto px-2 pt-0.5 pb-2">
                <SortableContext items=shown_ids strategy=SortingStrategy::VerticalList>
                    <ul class="flex flex-col gap-2">
                        <For each=move || shown_ids.get() key=|task_id| task_id.clone() let:task_id>
                            {card_of(task_id)}
                        </For>
                    </ul>
                </SortableContext>
                <Show when=is_empty>
                    <div class=empty_class>{move || empty_line.get()}</div>
                </Show>
                <Show when=move || is_composer_open.get() fallback=create_row>
                    <LaneComposer
                        lane_label=meta.label
                        on_create=create_task
                        on_close=on_close_composer
                    />
                </Show>
            </div>
        </section>
    }
}
