use dioxus::prelude::*;
use ndekoui_dioxus::icons::{
    CalendarIcon, CircleDashedIcon, ClockIcon, HashIcon, PlusIcon, UsersIcon, XIcon,
};

use crate::components::ui::chip::Chip;
use crate::components::ui::dropdown_menu::{
    DropdownMenu, DropdownMenuCheckboxItem, DropdownMenuContent, DropdownMenuItem,
    DropdownMenuRadioGroup, DropdownMenuRadioItem, DropdownMenuSeparator, DropdownMenuTrigger,
};

use super::data::{LABELS, PEOPLE, PRIORITIES, PriorityId, STATUSES, StatusId, Task};
use super::detail_model::{ESTIMATE_PRESETS, date_presets_of, duration_label, long_date_of};
use super::motion_parts::Swap;
use super::task_edits::TaskPatch;
use super::task_glyphs::{PersonAvatar, PriorityGlyph, StatusGlyph};
use super::task_model::{
    is_overdue, labels_of, people_of, priority_id_of, priority_of, status_id_of, status_of,
    toggled_ids,
};

const VALUE_TRIGGER: &str = "inline-flex h-7 min-w-0 max-w-full -mx-1.5 cursor-pointer items-center gap-1.5 rounded-md px-1.5 text-[13px] outline-none transition-colors duration-150 hover:bg-foreground/5 focus-visible:ring-[3px] focus-visible:ring-ring/25 data-popup-open:bg-foreground/5";

const ADD_SLOT: &str = "inline-flex size-6 shrink-0 cursor-pointer items-center justify-center rounded-full hairline-border border-dashed border-foreground/20 text-muted-foreground outline-none transition-colors duration-150 hover:border-foreground/35 hover:text-foreground focus-visible:ring-[3px] focus-visible:ring-ring/25 data-popup-open:border-foreground/35";

/// What a value shows while it is not set.
#[component]
fn EmptyValue(text: &'static str) -> Element {
    rsx! {
        span { class: "text-muted-foreground inline-flex items-center gap-1",
            PlusIcon { class: "size-3.5" }
            "{text}"
        }
    }
}

/// A property's icon and name, beside its value.
#[component]
fn PropertyRow(icon: Element, label: &'static str, children: Element) -> Element {
    rsx! {
        div { class: "flex min-h-9 items-center gap-2",
            div { class: "text-muted-foreground flex w-[6.75rem] shrink-0 items-center gap-2 text-[13px] [&_svg]:size-4",
                {icon}
                "{label}"
            }
            div { class: "flex min-w-0 flex-1 flex-wrap items-center gap-1", {children} }
        }
    }
}

fn status_label_of(status: StatusId) -> String {
    let name = status_of(status).name;
    format!("Status: {name}. Change status")
}

/// The task's status, picked from a menu.
#[component]
fn StatusValue(status: StatusId, on_patch: EventHandler<TaskPatch>) -> Element {
    let status_key = status.value();
    let name = status_of(status).name;
    let pick = move |value: String| {
        let picked = status_id_of(&value);
        if let Some(picked) = picked {
            on_patch.call(TaskPatch::Status(picked));
        }
    };
    rsx! {
        DropdownMenu {
            DropdownMenuTrigger { aria_label: status_label_of(status), class: VALUE_TRIGGER,
                Swap { swap_key: status_key,
                    StatusGlyph { status }
                }
                span { class: "truncate", "{name}" }
            }
            DropdownMenuContent { class: "w-48",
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

fn priority_label_of(priority: PriorityId) -> String {
    let name = priority_of(priority).name;
    format!("Priority: {name}. Change priority")
}

/// The task's priority, picked from a menu.
#[component]
fn PriorityValue(priority: PriorityId, on_patch: EventHandler<TaskPatch>) -> Element {
    let priority_key = priority.value();
    let is_set = priority != PriorityId::None;
    let name = priority_of(priority).name;
    let pick = move |value: String| {
        let picked = priority_id_of(&value);
        if let Some(picked) = picked {
            on_patch.call(TaskPatch::Priority(picked));
        }
    };
    rsx! {
        DropdownMenu {
            DropdownMenuTrigger { aria_label: priority_label_of(priority), class: VALUE_TRIGGER,
                if is_set {
                    Swap { swap_key: priority_key,
                        PriorityGlyph { priority }
                    }
                    span { class: "truncate", "{name}" }
                } else {
                    EmptyValue { text: "Set priority" }
                }
            }
            DropdownMenuContent { class: "w-44",
                DropdownMenuRadioGroup { value: priority_key, on_value_change: pick,
                    for option in PRIORITIES {
                        DropdownMenuRadioItem {
                            key: "{option.id.value()}",
                            value: option.id.value(),
                            close_on_click: true,
                            PriorityGlyph { priority: option.id }
                            "{option.name}"
                        }
                    }
                }
            }
        }
    }
}

fn first_name_of(name: &'static str) -> &'static str {
    let Some((first_name, _)) = name.split_once(' ') else {
        return name;
    };
    first_name
}

/// The menu of people, each checked while on the task.
#[component]
fn PeopleMenu(assignee_ids: Vec<&'static str>, on_patch: EventHandler<TaskPatch>) -> Element {
    rsx! {
        DropdownMenuContent { class: "w-52",
            for person in PEOPLE {
                DropdownMenuCheckboxItem {
                    key: "{person.id}",
                    checked: assignee_ids.contains(&person.id),
                    on_checked_change: {
                        let current_ids = assignee_ids.clone();
                        move |checked: bool| {
                            let next = toggled_ids(&current_ids, person.id, checked);
                            on_patch.call(TaskPatch::Assignees(next));
                        }
                    },
                    PersonAvatar { person }
                    "{person.name}"
                }
            }
        }
    }
}

/// The people on the task, as chips, with a menu to add or take off people.
#[component]
fn PeopleValue(assignee_ids: Vec<&'static str>, on_patch: EventHandler<TaskPatch>) -> Element {
    let assignees = people_of(&assignee_ids);
    let has_assignees = !assignees.is_empty();
    rsx! {
        if has_assignees {
            for person in assignees {
                span {
                    key: "{person.id}",
                    class: "bg-card hairline-ring ring-border inline-flex h-6 max-w-40 items-center gap-1.5 rounded-full ps-0.5 pe-2 text-xs",
                    PersonAvatar { person }
                    span { class: "truncate", "{first_name_of(person.name)}" }
                }
            }
            DropdownMenu {
                DropdownMenuTrigger { aria_label: "Change people", class: ADD_SLOT,
                    PlusIcon { class: "size-3.5" }
                }
                PeopleMenu { assignee_ids: assignee_ids.clone(), on_patch }
            }
        } else {
            DropdownMenu {
                DropdownMenuTrigger { class: VALUE_TRIGGER,
                    EmptyValue { text: "Add people" }
                }
                PeopleMenu { assignee_ids: assignee_ids.clone(), on_patch }
            }
        }
    }
}

/// The menu of labels, each checked while on the task.
#[component]
fn LabelsMenu(label_ids: Vec<&'static str>, on_patch: EventHandler<TaskPatch>) -> Element {
    rsx! {
        DropdownMenuContent { class: "w-48",
            for label in LABELS {
                DropdownMenuCheckboxItem {
                    key: "{label.id}",
                    checked: label_ids.contains(&label.id),
                    on_checked_change: {
                        let current_ids = label_ids.clone();
                        move |checked: bool| {
                            let next = toggled_ids(&current_ids, label.id, checked);
                            on_patch.call(TaskPatch::Labels(next));
                        }
                    },
                    span {
                        aria_hidden: "true",
                        style: "background-color:{label.color}",
                        class: "mx-1 size-2 shrink-0 rounded-full",
                    }
                    "{label.name}"
                }
            }
        }
    }
}

/// The task's labels, as chips, with a menu to add or take off labels.
#[component]
fn LabelsValue(label_ids: Vec<&'static str>, on_patch: EventHandler<TaskPatch>) -> Element {
    let labels = labels_of(&label_ids);
    let has_labels = !labels.is_empty();
    rsx! {
        if has_labels {
            for label in labels {
                Chip {
                    key: "{label.id}",
                    color: label.color,
                    class: "h-6 px-2",
                    "{label.name}"
                }
            }
            DropdownMenu {
                DropdownMenuTrigger { aria_label: "Change labels", class: ADD_SLOT,
                    PlusIcon { class: "size-3.5" }
                }
                LabelsMenu { label_ids: label_ids.clone(), on_patch }
            }
        } else {
            DropdownMenu {
                DropdownMenuTrigger { class: VALUE_TRIGGER,
                    EmptyValue { text: "Add label" }
                }
                LabelsMenu { label_ids: label_ids.clone(), on_patch }
            }
        }
    }
}

fn due_tone_of(is_late: bool) -> String {
    if is_late {
        return "text-destructive-ink".to_string();
    }
    String::new()
}

/// The task's due date, picked from a few days ahead, or cleared.
#[component]
fn DueValue(due: Option<String>, is_late: bool, on_patch: EventHandler<TaskPatch>) -> Element {
    let has_due = due.is_some();
    let due_key = due.unwrap_or_default();
    let due_label = long_date_of(&due_key);
    let presets = date_presets_of();
    let pick = move |value: String| on_patch.call(TaskPatch::Due(Some(value)));
    let clear = move |_: MouseEvent| on_patch.call(TaskPatch::Due(None));
    rsx! {
        DropdownMenu {
            DropdownMenuTrigger { class: VALUE_TRIGGER,
                if has_due {
                    Swap {
                        swap_key: due_key.clone(),
                        class: due_tone_of(is_late),
                        "{due_label}"
                        if is_late {
                            span { class: "sr-only", ", overdue" }
                        }
                    }
                } else {
                    EmptyValue { text: "Add date" }
                }
            }
            DropdownMenuContent { class: "w-60",
                DropdownMenuRadioGroup { value: due_key.clone(), on_value_change: pick,
                    for preset in presets {
                        DropdownMenuRadioItem {
                            key: "{preset.label}",
                            value: preset.date.clone(),
                            close_on_click: true,
                            CalendarIcon {}
                            span { class: "flex-1", "{preset.label}" }
                            span { class: "text-muted-foreground text-xs tabular-nums",
                                "{long_date_of(&preset.date)}"
                            }
                        }
                    }
                }
                if has_due {
                    DropdownMenuSeparator {}
                    DropdownMenuItem { onclick: clear,
                        XIcon {}
                        "Clear date"
                    }
                }
            }
        }
    }
}

fn estimate_key_of(estimate: Option<u32>) -> String {
    let Some(minutes) = estimate else {
        return String::new();
    };
    minutes.to_string()
}

/// The task's estimate, picked from a few durations, or cleared.
#[component]
fn EstimateValue(estimate: Option<u32>, on_patch: EventHandler<TaskPatch>) -> Element {
    let has_estimate = estimate.is_some();
    let estimate_key = estimate_key_of(estimate);
    let minutes = estimate.unwrap_or_default();
    let estimate_label = duration_label(minutes);
    let pick = move |value: String| {
        let minutes = value.parse::<u32>();
        if let Ok(minutes) = minutes {
            on_patch.call(TaskPatch::Estimate(Some(minutes)));
        }
    };
    let clear = move |_: MouseEvent| on_patch.call(TaskPatch::Estimate(None));
    rsx! {
        DropdownMenu {
            DropdownMenuTrigger { class: VALUE_TRIGGER,
                if has_estimate {
                    Swap { swap_key: estimate_key.clone(), class: "tabular-nums", "{estimate_label}" }
                } else {
                    EmptyValue { text: "Estimate" }
                }
            }
            DropdownMenuContent { class: "w-40",
                DropdownMenuRadioGroup { value: estimate_key.clone(), on_value_change: pick,
                    for option in ESTIMATE_PRESETS {
                        DropdownMenuRadioItem {
                            key: "{option}",
                            value: option.to_string(),
                            close_on_click: true,
                            ClockIcon {}
                            span { class: "tabular-nums", "{duration_label(option)}" }
                        }
                    }
                }
                if has_estimate {
                    DropdownMenuSeparator {}
                    DropdownMenuItem { onclick: clear,
                        XIcon {}
                        "Clear estimate"
                    }
                }
            }
        }
    }
}

/// The task's properties in two columns, each picked in place.
#[component]
pub fn PropertyRows(task: Task, on_patch: EventHandler<TaskPatch>) -> Element {
    let is_late = is_overdue(&task);
    rsx! {
        div { class: "grid gap-x-8 @xl:grid-cols-2",
            PropertyRow {
                icon: rsx! {
                    CircleDashedIcon {}
                },
                label: "Status",
                StatusValue { status: task.status, on_patch }
            }
            PropertyRow {
                icon: rsx! {
                    PriorityGlyph { priority: PriorityId::High, class: "text-muted-foreground" }
                },
                label: "Priority",
                PriorityValue { priority: task.priority, on_patch }
            }
            PropertyRow {
                icon: rsx! {
                    UsersIcon {}
                },
                label: "People",
                PeopleValue { assignee_ids: task.assignee_ids.clone(), on_patch }
            }
            PropertyRow {
                icon: rsx! {
                    HashIcon {}
                },
                label: "Labels",
                LabelsValue { label_ids: task.label_ids.clone(), on_patch }
            }
            PropertyRow {
                icon: rsx! {
                    CalendarIcon {}
                },
                label: "Due date",
                DueValue { due: task.due.clone(), is_late, on_patch }
            }
            PropertyRow {
                icon: rsx! {
                    ClockIcon {}
                },
                label: "Estimate",
                EstimateValue { estimate: task.estimate_minutes, on_patch }
            }
        }
    }
}
