use dioxus::prelude::*;
use ndekoui_dioxus::icons::ChevronDownIcon;
use ndekoui_dioxus::motion::use_presence;
use ndekoui_dioxus::{cn, use_id, use_prefers_reduced_motion};

use crate::components::checkbox::Checkbox;

use self::parts::motion_parts::{RollingCount, height_presence_of};
use self::parts::people::person_of;
use self::parts::subtask_data::{Subtask, done_count_of, is_done, subtasks, with_toggled};
use self::parts::subtask_parts::{PersonAvatar, SegmentMeter, StrikeTitle};

const HEADER_BUTTON: &str = "hover:bg-foreground/[0.03] focus-visible:ring-ring/25 flex w-full cursor-pointer flex-col gap-2 rounded-lg px-3 py-2.5 text-left outline-none focus-visible:ring-[3px]";

const CHEVRON: &str = "text-muted-foreground ms-auto size-4 transition-transform duration-200 ease-(--ease-out-strong)";

const ROW_LABEL: &str =
    "hover:bg-foreground/[0.03] flex h-9 cursor-pointer items-center gap-3 rounded-lg px-3";

fn states_of(subtasks: &[Subtask]) -> Vec<bool> {
    let states = subtasks.iter().map(is_done);
    states.collect()
}

fn chevron_class_of(is_open: bool) -> String {
    if is_open {
        return cn(&[CHEVRON, "rotate-180"]);
    }
    cn(&[CHEVRON])
}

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
            label { class: ROW_LABEL,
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

/// Sub-tasks folded under a meter: one segment fills per sub-task done, and
/// the header opens the list.
#[component]
pub fn Subtask06() -> Element {
    let should_reduce_motion = use_prefers_reduced_motion();
    let mut all_subtasks = use_signal(subtasks);
    let mut is_open = use_signal(|| false);
    let list_id = use_id();
    let open = is_open();
    let motion = height_presence_of(should_reduce_motion());
    let list = use_presence(open, motion);
    let shown = all_subtasks();
    let done_count = done_count_of(&shown);
    let total = shown.len();
    let states = states_of(&shown);
    rsx! {
        section {
            aria_label: "Sub-tasks",
            class: "bg-foreground/[0.025] w-full max-w-md rounded-xl p-1",
            button {
                r#type: "button",
                aria_expanded: open.to_string(),
                aria_controls: "{list_id}",
                onclick: move |_| is_open.set(!open),
                class: HEADER_BUTTON,
                span { class: "flex w-full items-center gap-2",
                    span { class: "text-[13px] font-medium", "Sub-tasks" }
                    span { class: "text-muted-foreground text-xs",
                        RollingCount { value: done_count }
                        " of {total} done"
                    }
                    ChevronDownIcon { class: chevron_class_of(open) }
                }
                SegmentMeter { states, class: "w-full" }
            }
            div { id: "{list_id}",
                if list.is_mounted() {
                    ul {
                        class: "overflow-hidden",
                        style: list.style(),
                        "data-ndekoui-presence": list.mark(),
                        onmounted: move |event| list.on_mounted(event),
                        for subtask in shown {
                            ChecklistRow {
                                key: "{subtask.id}",
                                subtask,
                                on_toggle: move |subtask_id: String| {
                                    let next = with_toggled(&all_subtasks.peek(), &subtask_id);
                                    all_subtasks.set(next);
                                },
                            }
                        }
                    }
                }
            }
        }
    }
}

/// The parts this component shares with others of its category.
pub mod parts;
