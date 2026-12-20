use dioxus::prelude::*;
use ndekoui_dioxus::cn;
use ndekoui_dioxus::icons::PlusIcon;
use ndekoui_dioxus::motion::{PresenceMode, PresenceRow, use_presence_list, use_row_presence};
use ndekoui_dioxus::progress::number_text;
use ndekoui_dioxus::use_prefers_reduced_motion;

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
fn ProgressRing(done: usize, total: usize) -> Element {
    rsx! {
        svg {
            "viewBox": "0 0 16 16",
            "aria-hidden": "true",
            class: "size-4 -rotate-90",
            circle {
                "cx": "8",
                "cy": "8",
                "r": "6",
                "fill": "none",
                "stroke": "currentColor",
                "stroke-width": "2",
                class: "text-foreground/10",
            }
            circle {
                "cx": "8",
                "cy": "8",
                "r": "6",
                "fill": "none",
                "stroke": "var(--success)",
                "stroke-width": "2",
                "stroke-dasharray": number_text(RING_CIRCUMFERENCE),
                "stroke-dashoffset": ring_offset_of(done, total),
                class: "transition-[stroke-dashoffset] duration-300 ease-(--ease-out-strong)",
            }
        }
    }
}

fn next_status_of(status: StatusId) -> StatusId {
    if status == StatusId::Done {
        return StatusId::Todo;
    }
    StatusId::Done
}

fn toggle_label_of(child: &ChildIssue) -> String {
    let key = key_of(child.number);
    if child.status == StatusId::Done {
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

fn trimmed_of(text: &str) -> String {
    let trimmed = text.trim();
    trimmed.to_string()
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
fn ChildRow(child: ChildIssue, presence: PresenceRow, on_toggle: EventHandler<u32>) -> Element {
    let should_reduce_motion = use_prefers_reduced_motion();
    let motion = height_presence_of(should_reduce_motion());
    let presence = use_row_presence(presence, motion);
    let number = child.number;
    let key = key_of(number);
    let status = child.status;
    let status_name = status_of(status).name;
    let assignee = assignee_of(&child);
    rsx! {
        li {
            class: "overflow-hidden",
            style: presence.style(),
            "data-ndekoui-presence": presence.mark(),
            onmounted: move |event| presence.on_mounted(event),
            div { class: "flex h-9 items-center gap-2.5 px-1.5",
                button {
                    r#type: "button",
                    aria_label: toggle_label_of(&child),
                    onclick: move |_| on_toggle.call(number),
                    class: "hover:bg-foreground/5 focus-visible:ring-ring/25 inline-flex size-6 shrink-0 cursor-pointer items-center justify-center rounded-md outline-none focus-visible:ring-[3px]",
                    Swap { swap_key: status.value(),
                        StatusGlyph { status }
                    }
                }
                span { class: "text-muted-foreground w-14 shrink-0 text-xs tabular-nums",
                    "{key}"
                }
                span { class: title_class_of(status), "{child.title}" }
                span { class: "sr-only", "{status_name}" }
                if let Some(person) = assignee {
                    PersonAvatar { person, class: "me-1" }
                }
            }
        }
    }
}

/// The list of child issues. It starts at rest each time it appears, as
/// React's `AnimatePresence initial={false}` mounted with it.
#[component]
fn ChildList(items: Vec<ChildIssue>, on_toggle: EventHandler<u32>) -> Element {
    let list = use_presence_list(&items, child_number_of, PresenceMode::Sync);
    let rows = list.rows();
    rsx! {
        ul { class: "bg-card hairline-ring ring-border hairline-divide-y divide-border overflow-clip rounded-lg",
            for row in rows {
                ChildRow {
                    key: "{row.key}",
                    child: row.item,
                    presence: row.presence,
                    on_toggle,
                }
            }
        }
    }
}

/// Moves the focus to the field that just mounted, as React's `autoFocus`
/// does.
fn focus_mounted(event: MountedEvent) {
    spawn(async move {
        let _ = event.set_focus(true).await;
    });
}

/// The task's child issues, with their progress, a toggle on each and a
/// row to add one.
#[component]
pub fn ChildIssues(
    items: Vec<ChildIssue>,
    next_number: u32,
    on_change: EventHandler<Vec<ChildIssue>>,
) -> Element {
    let mut is_adding = use_signal(|| false);
    let mut title = use_signal(String::new);
    let done_count = done_count_of(&items);
    let total = items.len();
    let has_items = total > 0;
    let done_value = done_count as f64;
    let total_value = total as f64;
    let toggle_items = items.clone();
    let add_items = items.clone();
    let toggle = move |number: u32| {
        let next = toggled_children(&toggle_items, number);
        on_change.call(next);
    };
    let mut add = move || {
        let trimmed = trimmed_of(&title.peek());
        if trimmed.is_empty() {
            return;
        }
        let child = ChildIssue {
            number: next_number,
            title: trimmed,
            status: StatusId::Todo,
            assignee_id: None,
        };
        let mut next = add_items.clone();
        next.push(child);
        on_change.call(next);
        title.set(String::new());
    };
    let mut stop_adding = move || {
        is_adding.set(false);
        title.set(String::new());
    };
    let handle_key_down = move |event: KeyboardEvent| {
        let key = event.key();
        if key == Key::Enter {
            event.prevent_default();
            add();
            return;
        }
        if key == Key::Escape {
            event.prevent_default();
            event.stop_propagation();
            stop_adding();
        }
    };
    let handle_blur = move |_: FocusEvent| {
        let trimmed = trimmed_of(&title.peek());
        let is_empty = trimmed.is_empty();
        if is_empty {
            stop_adding();
        }
    };
    let add_button_class = cn(&[
        ADD_ROW,
        "hover:border-foreground/35 hover:text-foreground focus-visible:ring-ring/25 cursor-pointer focus-visible:ring-[3px]",
    ]);
    let adding_class = cn(&[ADD_ROW, "border-foreground/35 text-foreground"]);
    rsx! {
        section { aria_label: "Child issues",
            div { class: "flex h-7 items-center gap-2",
                h3 { class: "text-[13px] font-medium", "Child issues" }
                if has_items {
                    span { class: "text-muted-foreground flex items-center gap-1.5 text-xs tabular-nums",
                        ProgressRing { done: done_count, total }
                        span { aria_hidden: "true", class: "flex",
                            MotionNumber { value: done_value }
                            "/"
                            MotionNumber { value: total_value }
                        }
                        span { class: "sr-only", "{done_count} of {total} done" }
                    }
                }
            }
            div { class: "mt-2 flex flex-col gap-2",
                if has_items {
                    ChildList { items, on_toggle: toggle }
                }
                if !is_adding() {
                    button {
                        r#type: "button",
                        onclick: move |_| is_adding.set(true),
                        class: add_button_class,
                        PlusIcon { class: "size-4" }
                        "Add child issue"
                    }
                }
                if is_adding() {
                    div { class: adding_class,
                        StatusGlyph { status: StatusId::Todo }
                        input {
                            value: "{title}",
                            oninput: move |event| title.set(event.value()),
                            onkeydown: handle_key_down,
                            onblur: handle_blur,
                            onmounted: focus_mounted,
                            aria_label: "Child issue title",
                            placeholder: "Child issue title, then Enter",
                            class: TITLE_INPUT,
                        }
                    }
                }
            }
        }
    }
}
