use dioxus::prelude::*;

use crate::components::checkbox::Checkbox;

use self::parts::motion_parts::RollingCount;
use self::parts::people::person_of;
use self::parts::subtask_data::{Subtask, done_count_of, first_subtasks, is_done, with_toggled};
use self::parts::subtask_parts::{PersonAvatar, ProgressRing, StrikeTitle};

const FIRST_COUNT: usize = 5;

#[component]
fn ChecklistRow(subtask: Subtask, on_toggle: EventHandler<String>) -> Element {
    let is_checked = is_done(&subtask);
    let id = subtask.id.clone();
    let avatar = subtask.assignee_id.map(|assignee_id| {
        rsx! {
            PersonAvatar { person: person_of(assignee_id), class: "ms-auto" }
        }
    });
    rsx! {
        li {
            label { class: "hover:bg-foreground/[0.03] flex h-9 cursor-pointer items-center gap-3 rounded-lg px-2",
                Checkbox {
                    checked: is_checked,
                    on_checked_change: move |_| on_toggle.call(id.clone()),
                }
                StrikeTitle { title: subtask.title, is_done: is_checked }
                {avatar}
            }
        }
    }
}

/// A checklist of sub-tasks: each check strikes its title and moves the
/// ring, which becomes a check mark once all are done.
#[component]
pub fn Subtask01() -> Element {
    let mut subtasks = use_signal(|| first_subtasks(FIRST_COUNT));
    let shown = subtasks();
    let done_count = done_count_of(&shown);
    let total = shown.len();
    rsx! {
        section { aria_label: "Sub-tasks", class: "w-full max-w-md",
            header { class: "flex items-center justify-between gap-3 px-2",
                h3 { class: "text-sm font-medium", "Sub-tasks" }
                span { class: "text-muted-foreground flex items-center gap-1.5 text-xs font-medium",
                    ProgressRing { done: done_count, total }
                    span { aria_hidden: "true", class: "flex tabular-nums",
                        RollingCount { value: done_count }
                        "/{total}"
                    }
                    span { class: "sr-only", aria_live: "polite", "{done_count} of {total} done" }
                }
            }
            ul { class: "mt-2 flex flex-col",
                for subtask in shown {
                    ChecklistRow {
                        key: "{subtask.id}",
                        subtask,
                        on_toggle: move |subtask_id: String| {
                            let next = with_toggled(&subtasks.peek(), &subtask_id);
                            subtasks.set(next);
                        },
                    }
                }
            }
        }
    }
}

/// The parts this component shares with others of its category.
pub mod parts;
