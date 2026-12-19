use leptos::ev;
use leptos::html;
use leptos::prelude::*;
use ndekoui_leptos::cn;
use ndekoui_leptos::icons::PlusIcon;
use ndekoui_leptos::motion::{PresenceMode, PresenceRow, use_presence_list, use_row_presence};
use ndekoui_leptos::progress::number_text;
use ndekoui_leptos::use_prefers_reduced_motion;

use crate::components::core::motion_number::MotionNumber;

use super::data::{ChildIssue, Person, StatusId};
use super::detail_model::{key_of, person_of, status_of};
use super::motion_parts::{Swap, height_presence_of};
use super::task_glyphs::{PersonAvatar, StatusGlyph};

const RING_RADIUS: f64 = 6.0;

const RING_CIRCUMFERENCE: f64 = 2.0 * std::f64::consts::PI * RING_RADIUS;

const ADD_ROW: &str = "flex h-9 w-full items-center gap-2.5 rounded-lg px-2.5 text-[13px] text-muted-foreground hairline-border border-dashed border-foreground/20 outline-none transition-colors duration-150";

const TITLE_INPUT: &str = "placeholder:text-muted-foreground/75 h-7 min-w-0 flex-1 bg-transparent text-base outline-none md:text-[13px]";

fn share_of(done: usize, total: usize) -> f64 {
    if total == 0 {
        return 0.0;
    }
    let done_share = done as f64;
    let total_share = total as f64;
    done_share / total_share
}

fn ring_offset_of(done: usize, total: usize) -> String {
    let share = share_of(done, total);
    let left = 1.0 - share;
    let offset = RING_CIRCUMFERENCE * left;
    number_text(offset)
}

/// A ring that fills as the child issues get done.
#[component]
fn ProgressRing(
    #[prop(into)] done: Signal<usize>,
    #[prop(into)] total: Signal<usize>,
) -> impl IntoView {
    let offset = move || ring_offset_of(done.get(), total.get());
    view! {
        <svg viewBox="0 0 16 16" aria-hidden="true" class="size-4 -rotate-90">
            <circle
                cx="8"
                cy="8"
                r="6"
                fill="none"
                stroke="currentColor"
                stroke-width="2"
                class="text-foreground/10"
            />
            <circle
                cx="8"
                cy="8"
                r="6"
                fill="none"
                stroke="var(--success)"
                stroke-width="2"
                stroke-dasharray=number_text(RING_CIRCUMFERENCE)
                stroke-dashoffset=offset
                class="transition-[stroke-dashoffset] duration-300 ease-(--ease-out-strong)"
            />
        </svg>
    }
}

fn next_status_of(status: StatusId) -> StatusId {
    if status == StatusId::Done {
        return StatusId::Todo;
    }
    StatusId::Done
}

fn toggle_label_of(number: u32, status: StatusId) -> String {
    let key = key_of(number);
    if status == StatusId::Done {
        return format!("Reopen {key}");
    }
    format!("Mark {key} as done")
}

fn assignee_of(child: &ChildIssue) -> Option<Person> {
    let assignee_id = child.assignee_id?;
    Some(person_of(assignee_id))
}

fn title_class_of(status: StatusId) -> String {
    let is_done = status == StatusId::Done;
    let done_class = is_done.then_some("text-muted-foreground line-through");
    let done_classes = done_class.unwrap_or_default();
    cn(&["min-w-0 flex-1 truncate text-[13px]", done_classes])
}

fn spoken_count_of(done: usize, total: usize) -> String {
    format!("{done} of {total} done")
}

fn child_in(items: &[ChildIssue], number: u32) -> Option<ChildIssue> {
    let mut candidates = items.iter();
    let found = candidates.find(|child| child.number == number);
    found.cloned()
}

/// The child as the list has it now, or as it last was while its row
/// leaves.
fn kept_child_of(
    found: Option<ChildIssue>,
    previous: Option<&ChildIssue>,
    first: &ChildIssue,
) -> ChildIssue {
    if let Some(child) = found {
        return child;
    }
    if let Some(child) = previous {
        return child.clone();
    }
    first.clone()
}

fn child_number_of(child: &ChildIssue) -> u32 {
    child.number
}

fn done_count_of(items: &[ChildIssue]) -> usize {
    let done = items.iter().filter(|child| child.status == StatusId::Done);
    done.count()
}

fn toggled_children(items: &[ChildIssue], number: u32) -> Vec<ChildIssue> {
    let mut next = items.to_vec();
    let found = next.iter_mut().find(|child| child.number == number);
    if let Some(child) = found {
        child.status = next_status_of(child.status);
    }
    next
}

/// One child issue, whose glyph marks it done or reopens it.
#[component]
fn ChildRow(
    first: ChildIssue,
    items: Signal<Vec<ChildIssue>>,
    presence: PresenceRow,
    on_toggle: Callback<u32>,
) -> impl IntoView {
    let should_reduce_motion = use_prefers_reduced_motion();
    let motion = Signal::derive(move || height_presence_of(should_reduce_motion.get()));
    let presence = use_row_presence(presence, motion);
    let number = first.number;
    let key = key_of(number);
    let title = first.title.clone();
    let assignee = assignee_of(&first);
    let child = Memo::new(move |previous: Option<&ChildIssue>| {
        let found = items.with(|all| child_in(all, number));
        kept_child_of(found, previous, &first)
    });
    let status = Signal::derive(move || child.with(|current| current.status));
    let status_key = Signal::derive(move || status.get().value().to_string());
    let toggle_label = move || toggle_label_of(number, status.get());
    let title_class = move || title_class_of(status.get());
    let status_name = move || status_of(status.get()).name;
    let face = move || assignee.map(|person| view! { <PersonAvatar person=person class="me-1" /> });
    view! {
        <li class="overflow-hidden" style=move || presence.style() node_ref=presence.node()>
            <div class="flex h-9 items-center gap-2.5 px-1.5">
                <button
                    type="button"
                    aria-label=toggle_label
                    on:click=move |_| on_toggle.run(number)
                    class="hover:bg-foreground/5 focus-visible:ring-ring/25 inline-flex size-6 shrink-0 cursor-pointer items-center justify-center rounded-md outline-none focus-visible:ring-[3px]"
                >
                    <Swap swap_key=status_key>
                        <StatusGlyph status=status />
                    </Swap>
                </button>
                <span class="text-muted-foreground w-14 shrink-0 text-xs tabular-nums">{key}</span>
                <span class=title_class>{title}</span>
                <span class="sr-only">{status_name}</span>
                {face}
            </div>
        </li>
    }
}

/// The list of child issues. It starts at rest each time it appears, as
/// React's `AnimatePresence initial={false}` mounted with it.
#[component]
fn ChildList(items: Signal<Vec<ChildIssue>>, on_toggle: Callback<u32>) -> impl IntoView {
    let rows = use_presence_list(items, child_number_of, PresenceMode::Sync);
    view! {
        <ul class="bg-card hairline-ring ring-border hairline-divide-y divide-border overflow-clip rounded-lg">
            <For each=move || rows.rows() key=|row| row.key let:row>
                <ChildRow first=row.item items=items presence=row.presence on_toggle=on_toggle />
            </For>
        </ul>
    }
}

/// The task's child issues, with their progress, a toggle on each and a
/// row to add one.
#[component]
pub fn ChildIssues(
    #[prop(into)] items: Signal<Vec<ChildIssue>>,
    #[prop(into)] next_number: Signal<u32>,
    on_change: Callback<Vec<ChildIssue>>,
) -> impl IntoView {
    let input_ref = NodeRef::<html::Input>::new();
    let is_adding = RwSignal::new(false);
    let title = RwSignal::new(String::new());
    let done_count = Signal::derive(move || items.with(|all| done_count_of(all)));
    let total = Signal::derive(move || items.with(|all| all.len()));
    let has_items = Signal::derive(move || total.get() > 0);
    let done_value = Signal::derive(move || done_count.get() as f64);
    let total_value = Signal::derive(move || total.get() as f64);
    let spoken_count = move || spoken_count_of(done_count.get(), total.get());
    // Effects run after mount, once the field is in the page.
    Effect::new(move |_| {
        let Some(input) = input_ref.get() else {
            return;
        };
        let _ = input.focus();
    });
    let toggle = Callback::new(move |number: u32| {
        let next = items.with_untracked(|all| toggled_children(all, number));
        on_change.run(next);
    });
    let add = move || {
        let trimmed = title.with_untracked(|text| text.trim().to_string());
        if trimmed.is_empty() {
            return;
        }
        let number = next_number.get_untracked();
        let child = ChildIssue {
            number,
            title: trimmed,
            status: StatusId::Todo,
            assignee_id: None,
        };
        let mut next = items.get_untracked();
        next.push(child);
        on_change.run(next);
        title.set(String::new());
    };
    let stop_adding = move || {
        is_adding.set(false);
        title.set(String::new());
    };
    let handle_key_down = move |event: ev::KeyboardEvent| {
        let key = event.key();
        if key == "Enter" {
            event.prevent_default();
            add();
            return;
        }
        if key == "Escape" {
            event.prevent_default();
            event.stop_propagation();
            stop_adding();
        }
    };
    let handle_blur = move |_: ev::FocusEvent| {
        let is_empty = title.with_untracked(|text| text.trim().is_empty());
        if is_empty {
            stop_adding();
        }
    };
    let change_title = move |event: ev::Event| title.set(event_target_value(&event));
    let add_button_class = cn(&[
        ADD_ROW,
        "hover:border-foreground/35 hover:text-foreground focus-visible:ring-ring/25 cursor-pointer focus-visible:ring-[3px]",
    ]);
    let adding_class = cn(&[ADD_ROW, "border-foreground/35 text-foreground"]);
    view! {
        <section aria-label="Child issues">
            <div class="flex h-7 items-center gap-2">
                <h3 class="text-[13px] font-medium">"Child issues"</h3>
                <Show when=move || has_items.get()>
                    <span class="text-muted-foreground flex items-center gap-1.5 text-xs tabular-nums">
                        <ProgressRing done=done_count total=total />
                        <span aria-hidden="true" class="flex">
                            <MotionNumber value=done_value />
                            "/"
                            <MotionNumber value=total_value />
                        </span>
                        <span class="sr-only">{spoken_count}</span>
                    </span>
                </Show>
            </div>
            <div class="mt-2 flex flex-col gap-2">
                <Show when=move || has_items.get()>
                    <ChildList items=items on_toggle=toggle />
                </Show>
                <Show
                    when=move || is_adding.get()
                    fallback={
                        let add_button_class = add_button_class.clone();
                        move || {
                            view! {
                                <button
                                    type="button"
                                    on:click=move |_| is_adding.set(true)
                                    class=add_button_class.clone()
                                >
                                    <PlusIcon class="size-4" />
                                    "Add child issue"
                                </button>
                            }
                        }
                    }
                >
                    <div class=adding_class.clone()>
                        <StatusGlyph status=StatusId::Todo />
                        <input
                            node_ref=input_ref
                            value=""
                            prop:value=move || title.get()
                            on:input=change_title
                            on:keydown=handle_key_down
                            on:blur=handle_blur
                            aria-label="Child issue title"
                            placeholder="Child issue title, then Enter"
                            class=TITLE_INPUT
                        />
                    </div>
                </Show>
            </div>
        </section>
    }
}
