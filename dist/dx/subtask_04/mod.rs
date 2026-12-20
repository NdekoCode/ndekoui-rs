use dioxus::prelude::*;
use ndekoui_dioxus::cn;
use ndekoui_dioxus::icons::UserIcon;
use ndekoui_dioxus::position::Align;

use crate::components::dropdown_menu::{
    DropdownMenu, DropdownMenuContent, DropdownMenuRadioGroup, DropdownMenuRadioItem,
    DropdownMenuTrigger,
};

use self::parts::motion_parts::Swap;
use self::parts::people::{PEOPLE, person_of};
use self::parts::subtask_data::{Subtask, first_subtasks, key_of};
use self::parts::subtask_parts::{
    PersonAvatar, STATUSES, StatusGlyph, StatusId, status_id_of, status_of,
};

const FIRST_COUNT: usize = 6;

const UNASSIGNED: &str = "unassigned";

const ROW_BUTTON: &str = "hover:bg-foreground/5 focus-visible:ring-ring/25 data-popup-open:bg-foreground/5 inline-flex shrink-0 cursor-pointer items-center justify-center rounded-md outline-none focus-visible:ring-[3px]";

const EMPTY_FACE: &str = "hairline-border border-foreground/30 text-muted-foreground flex size-5 items-center justify-center rounded-full border-dashed";

const SEGMENT: &str =
    "h-1.5 flex-1 rounded-full opacity-80 transition-[background-color] duration-200";

const TITLE: &str = "min-w-0 flex-1 truncate text-[13px] transition-colors duration-200";

/// The list with one sub-task changed.
fn patched(subtasks: &[Subtask], subtask_id: &str, change: impl Fn(&mut Subtask)) -> Vec<Subtask> {
    let mut next = subtasks.to_vec();
    let found = next.iter_mut().find(|subtask| subtask.id == subtask_id);
    if let Some(subtask) = found {
        change(subtask);
    }
    next
}

/// The person a menu value names, or nobody.
fn assignee_id_of(value: &str) -> Option<&'static str> {
    if value == UNASSIGNED {
        return None;
    }
    let mut candidates = PEOPLE.iter();
    let found = candidates.find(|person| person.id == value);
    found.map(|person| person.id)
}

fn assignee_name_of(assignee_id: Option<&'static str>) -> &'static str {
    let Some(assignee_id) = assignee_id else {
        return "nobody";
    };
    person_of(assignee_id).name
}

fn assignee_value_of(assignee_id: Option<&'static str>) -> &'static str {
    assignee_id.unwrap_or(UNASSIGNED)
}

fn status_label_of(subtask: &Subtask) -> String {
    let name = status_of(subtask.status).name;
    format!("Status of {}: {name}. Change status", subtask.title)
}

fn assignee_label_of(subtask: &Subtask) -> String {
    let name = assignee_name_of(subtask.assignee_id);
    format!("{} is assigned to {name}. Change assignee", subtask.title)
}

fn count_with(subtasks: &[Subtask], status: StatusId) -> usize {
    subtasks
        .iter()
        .filter(|subtask| subtask.status == status)
        .count()
}

fn summary_of(subtasks: &[Subtask]) -> String {
    let mut phrases = Vec::new();
    for status in STATUSES {
        let count = count_with(subtasks, status.id);
        if count == 0 {
            continue;
        }
        let name = status.name.to_lowercase();
        phrases.push(format!("{count} {name}"));
    }
    phrases.join(", ")
}

fn segment_style_of(status: StatusId) -> String {
    let color = status_of(status).color;
    format!("background-color:{color}")
}

fn title_class_of(status: StatusId) -> String {
    let is_finished = status == StatusId::Done;
    if is_finished {
        return cn(&[TITLE, "text-muted-foreground"]);
    }
    cn(&[TITLE])
}

fn status_trigger_class() -> String {
    cn(&[ROW_BUTTON, "size-7"])
}

fn assignee_trigger_class() -> String {
    cn(&[ROW_BUTTON, "size-7 rounded-full"])
}

#[component]
fn StatusMenu(subtask: Subtask, on_pick: EventHandler<StatusId>) -> Element {
    let status = subtask.status;
    let status_key = status.value();
    let pick = move |value: String| {
        let picked = status_id_of(&value);
        if let Some(picked) = picked {
            on_pick.call(picked);
        }
    };
    rsx! {
        DropdownMenu {
            DropdownMenuTrigger {
                aria_label: status_label_of(&subtask),
                class: status_trigger_class(),
                Swap { swap_key: status_key,
                    StatusGlyph { status }
                }
            }
            DropdownMenuContent { class: "w-44",
                DropdownMenuRadioGroup { value: status_key, on_value_change: pick,
                    for option in STATUSES {
                        DropdownMenuRadioItem {
                            key: "{option.id.value()}",
                            value: option.id.value(),
                            close_on_click: true,
                            StatusGlyph { status: option.id }
                            "{option.name}"
                        }
                    }
                }
            }
        }
    }
}

fn assignee_face_of(assignee_id: Option<&'static str>) -> Element {
    let Some(assignee_id) = assignee_id else {
        return rsx! {
            span { class: EMPTY_FACE,
                UserIcon { class: "size-3" }
            }
        };
    };
    rsx! {
        PersonAvatar { person: person_of(assignee_id) }
    }
}

#[component]
fn AssigneeMenu(subtask: Subtask, on_pick: EventHandler<Option<&'static str>>) -> Element {
    let value = assignee_value_of(subtask.assignee_id);
    rsx! {
        DropdownMenu {
            DropdownMenuTrigger {
                aria_label: assignee_label_of(&subtask),
                class: assignee_trigger_class(),
                Swap { swap_key: value, {assignee_face_of(subtask.assignee_id)} }
            }
            DropdownMenuContent { align: Align::End, class: "w-48",
                DropdownMenuRadioGroup {
                    value,
                    on_value_change: move |next: String| on_pick.call(assignee_id_of(&next)),
                    DropdownMenuRadioItem { value: UNASSIGNED, close_on_click: true,
                        {assignee_face_of(None)}
                        "No assignee"
                    }
                    for person in PEOPLE {
                        DropdownMenuRadioItem {
                            key: "{person.id}",
                            value: person.id,
                            close_on_click: true,
                            PersonAvatar { person }
                            "{person.name}"
                        }
                    }
                }
            }
        }
    }
}

#[component]
fn StatusBreakdown(subtasks: Vec<Subtask>) -> Element {
    let summary = summary_of(&subtasks);
    rsx! {
        div { class: "flex flex-col gap-1.5",
            span { aria_hidden: "true", class: "flex gap-0.5",
                for subtask in subtasks {
                    span {
                        key: "{subtask.id}",
                        style: segment_style_of(subtask.status),
                        class: SEGMENT,
                    }
                }
            }
            p { class: "text-muted-foreground text-xs", "{summary}" }
        }
    }
}

/// Sub-tasks with a status and an assignee each, both changed from small
/// menus on the row; the bar above sums up the statuses.
#[component]
pub fn Subtask04() -> Element {
    let mut subtasks = use_signal(|| first_subtasks(FIRST_COUNT));
    let shown = subtasks();
    rsx! {
        section { aria_label: "Sub-tasks with status", class: "w-full max-w-md",
            header { class: "flex flex-col gap-3 px-1.5",
                h3 { class: "text-sm font-medium", "Sub-tasks" }
                StatusBreakdown { subtasks: shown.clone() }
            }
            ul { class: "mt-3 flex flex-col",
                for subtask in shown {
                    li {
                        key: "{subtask.id}",
                        class: "flex h-10 items-center gap-2 rounded-lg px-1",
                        StatusMenu {
                            subtask: subtask.clone(),
                            on_pick: {
                                let subtask_id = subtask.id.clone();
                                move |status: StatusId| {
                                    let change = move |picked: &mut Subtask| picked.status = status;
                                    let next = patched(&subtasks.peek(), &subtask_id, change);
                                    subtasks.set(next);
                                }
                            },
                        }
                        span { class: "text-muted-foreground w-16 shrink-0 text-xs tabular-nums",
                            "{key_of(subtask.number)}"
                        }
                        span { class: title_class_of(subtask.status), "{subtask.title}" }
                        AssigneeMenu {
                            subtask: subtask.clone(),
                            on_pick: {
                                let subtask_id = subtask.id.clone();
                                move |assignee_id: Option<&'static str>| {
                                    let change = move |picked: &mut Subtask| picked.assignee_id = assignee_id;
                                    let next = patched(&subtasks.peek(), &subtask_id, change);
                                    subtasks.set(next);
                                }
                            },
                        }
                    }
                }
            }
        }
    }
}

/// The parts this component shares with others of its category.
pub mod parts;
