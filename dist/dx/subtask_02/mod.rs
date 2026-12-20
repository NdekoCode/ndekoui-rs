use dioxus::prelude::*;
use ndekoui_dioxus::icons::{PlusIcon, XIcon};
use ndekoui_dioxus::motion::{
    PresenceMode, PresenceMotion, PresenceRow, use_presence_list, use_row_presence,
};
use ndekoui_dioxus::{cn, use_prefers_reduced_motion};

use crate::components::checkbox::Checkbox;
use crate::components::kbd::Kbd;

use self::parts::motion_parts::{RollingCount, height_presence_of};
use self::parts::subtask_data::{Subtask, first_subtasks, is_done, with_toggled};
use self::parts::subtask_parts::{StatusId, StrikeTitle};

const FIRST_COUNT: usize = 3;

const FIRST_FREE_NUMBER: u32 = 230;

const ROW: &str =
    "group/row hover:bg-foreground/[0.03] flex h-9 items-center gap-3 rounded-lg ps-2 pe-1";

const REMOVE: &str = "text-muted-foreground hover:bg-foreground/5 hover:text-foreground focus-visible:ring-ring/25 inline-flex size-7 shrink-0 cursor-pointer items-center justify-center rounded-md opacity-0 transition-opacity outline-none group-focus-within/row:opacity-100 group-hover/row:opacity-100 focus-visible:ring-[3px] pointer-coarse:opacity-100";

const ADD_FORM: &str = "hairline-border border-foreground/20 focus-within:border-foreground/35 mt-1 flex h-9 items-center gap-3 rounded-lg border-dashed ps-2 pe-1.5 transition-colors";

const TITLE_INPUT: &str = "placeholder:text-muted-foreground/75 h-8 min-w-0 flex-1 bg-transparent text-base outline-none md:text-[13px]";

fn next_number_of(subtasks: &[Subtask]) -> u32 {
    let numbers = subtasks.iter().map(|subtask| subtask.number);
    let highest = numbers.fold(FIRST_FREE_NUMBER, u32::max);
    highest + 1
}

fn new_subtask_of(subtasks: &[Subtask], title: &str) -> Subtask {
    let number = next_number_of(subtasks);
    Subtask {
        id: format!("new-{number}"),
        number,
        title: title.to_string(),
        status: StatusId::Todo,
        assignee_id: None,
    }
}

fn without(subtasks: &[Subtask], subtask_id: &str) -> Vec<Subtask> {
    let left = subtasks.iter().filter(|item| item.id != subtask_id);
    left.cloned().collect()
}

fn kbd_class_of(can_add: bool) -> String {
    if can_add {
        return cn(&["transition-opacity duration-150"]);
    }
    cn(&["transition-opacity duration-150", "opacity-0"])
}

fn done_label_of(title: &str) -> String {
    format!("Done: {title}")
}

fn remove_label_of(title: &str) -> String {
    format!("Remove {title}")
}

#[component]
fn EditableRow(
    subtask: Subtask,
    presence: PresenceRow,
    motion: PresenceMotion,
    on_toggle: EventHandler<String>,
    on_remove: EventHandler<Subtask>,
) -> Element {
    let presence = use_row_presence(presence, motion);
    let is_checked = is_done(&subtask);
    let toggled_id = subtask.id.clone();
    let removed = subtask.clone();
    rsx! {
        li {
            class: "overflow-hidden",
            style: presence.style(),
            "data-ndekoui-presence": presence.mark(),
            onmounted: move |event| presence.on_mounted(event),
            div { class: ROW,
                Checkbox {
                    checked: is_checked,
                    on_checked_change: move |_| on_toggle.call(toggled_id.clone()),
                    aria_label: done_label_of(&subtask.title),
                }
                StrikeTitle {
                    title: subtask.title.clone(),
                    is_done: is_checked,
                    class: "flex-1",
                }
                button {
                    r#type: "button",
                    onclick: move |_| on_remove.call(removed.clone()),
                    aria_label: remove_label_of(&subtask.title),
                    class: REMOVE,
                    XIcon { class: "size-3.5" }
                }
            }
        }
    }
}

/// Sub-tasks to add and remove: a new title goes in from the dashed line,
/// and each row opens and closes in place.
#[component]
pub fn Subtask02() -> Element {
    let mut subtasks = use_signal(|| first_subtasks(FIRST_COUNT));
    let mut title = use_signal(String::new);
    let mut announcement = use_signal(String::new);
    let should_reduce_motion = use_prefers_reduced_motion();
    let motion = height_presence_of(should_reduce_motion());
    let typed = title();
    let can_add = !typed.trim().is_empty();
    let shown = subtasks();
    let count = shown.len();
    let list = use_presence_list(
        &shown,
        |subtask: &Subtask| subtask.id.clone(),
        PresenceMode::Sync,
    );
    let rows = list.rows();
    let add = move |event: FormEvent| {
        event.prevent_default();
        let trimmed = title.peek().trim().to_string();
        if trimmed.is_empty() {
            return;
        }
        let subtask = new_subtask_of(&subtasks.peek(), &trimmed);
        subtasks.write().push(subtask);
        title.set(String::new());
        announcement.set(format!("Added {trimmed}"));
    };
    let handle_key_down = move |event: KeyboardEvent| {
        if event.key() == Key::Escape {
            title.set(String::new());
        }
    };
    rsx! {
        section { aria_label: "Sub-tasks", class: "w-full max-w-md",
            header { class: "flex items-center justify-between gap-3 px-2",
                h3 { class: "text-sm font-medium", "Sub-tasks" }
                span { class: "text-muted-foreground text-xs",
                    RollingCount { value: count }
                    " in this task"
                }
            }
            ul { class: "mt-2",
                for row in rows {
                    EditableRow {
                        key: "{row.key}",
                        subtask: row.item,
                        presence: row.presence,
                        motion,
                        on_toggle: move |subtask_id: String| {
                            let next = with_toggled(&subtasks.peek(), &subtask_id);
                            subtasks.set(next);
                        },
                        on_remove: move |subtask: Subtask| {
                            let next = without(&subtasks.peek(), &subtask.id);
                            subtasks.set(next);
                            announcement.set(format!("Removed {}", subtask.title));
                        },
                    }
                }
            }
            form { onsubmit: add, class: ADD_FORM,
                PlusIcon { class: "text-muted-foreground size-4 shrink-0" }
                input {
                    value: "{typed}",
                    oninput: move |event| title.set(event.value()),
                    onkeydown: handle_key_down,
                    aria_label: "New sub-task title",
                    placeholder: "Add a sub-task",
                    class: TITLE_INPUT,
                }
                Kbd { aria_hidden: "true", class: kbd_class_of(can_add), "Enter" }
                button { r#type: "submit", class: "sr-only", "Add sub-task" }
            }
            p { aria_live: "polite", class: "sr-only", "{announcement}" }
        }
    }
}

/// The parts this component shares with others of its category.
pub mod parts;
