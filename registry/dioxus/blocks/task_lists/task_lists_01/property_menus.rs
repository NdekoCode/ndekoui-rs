use dioxus::prelude::*;
use ndekoui_dioxus::cn;
use ndekoui_dioxus::icons::UserRoundPlusIcon;
use ndekoui_dioxus::position::Align;

use crate::components::ui::dropdown_menu::{
    DropdownMenu, DropdownMenuCheckboxItem, DropdownMenuContent, DropdownMenuRadioGroup,
    DropdownMenuRadioItem, DropdownMenuTrigger,
};

use super::data::{PEOPLE, PRIORITIES, Person, PriorityId, STATUSES, StatusId};
use super::motion_parts::Swap;
use super::task_glyphs::{PeopleStack, PersonAvatar, PriorityGlyph, StatusGlyph};
use super::task_grid::{CELL_TRIGGER, HOVER_ONLY};
use super::task_model::{
    people_of, people_sentence_of, priority_id_of, priority_of, status_id_of, status_of,
    toggled_ids,
};

fn status_label_of(status: StatusId) -> String {
    let name = status_of(status).name;
    format!("Status: {name}. Change status")
}

/// The status cell: its glyph opens a menu of the statuses.
#[component]
pub fn StatusPicker(status: StatusId, on_change: EventHandler<StatusId>) -> Element {
    let status_key = status.value();
    let pick = move |value: String| {
        let picked = status_id_of(&value);
        if let Some(picked) = picked {
            on_change.call(picked);
        }
    };
    rsx! {
        DropdownMenu {
            DropdownMenuTrigger { aria_label: status_label_of(status), class: CELL_TRIGGER,
                Swap { swap_key: status_key,
                    StatusGlyph { status }
                }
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

/// An unset priority shows only while the row is hovered or focused.
fn priority_swap_class_of(priority: PriorityId) -> String {
    let is_unset = priority == PriorityId::None;
    if is_unset {
        return HOVER_ONLY.to_string();
    }
    String::new()
}

/// The priority cell: its glyph opens a menu of the priorities.
#[component]
pub fn PriorityPicker(priority: PriorityId, on_change: EventHandler<PriorityId>) -> Element {
    let priority_key = priority.value();
    let pick = move |value: String| {
        let picked = priority_id_of(&value);
        if let Some(picked) = picked {
            on_change.call(picked);
        }
    };
    rsx! {
        DropdownMenu {
            DropdownMenuTrigger { aria_label: priority_label_of(priority), class: CELL_TRIGGER,
                Swap {
                    swap_key: priority_key,
                    class: priority_swap_class_of(priority),
                    PriorityGlyph { priority }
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

fn assignee_label_of(people: &[Person]) -> String {
    let names = people.iter().map(|person| person.name);
    let names: Vec<&str> = names.collect();
    let sentence = people_sentence_of(&names);
    format!("Assigned to {sentence}. Change assignees")
}

fn assignee_face_of(people: Vec<Person>) -> Element {
    if people.is_empty() {
        let icon_class = cn(&["text-muted-foreground size-4", HOVER_ONLY]);
        return rsx! {
            UserRoundPlusIcon { class: icon_class }
        };
    }
    rsx! {
        PeopleStack { people }
    }
}

/// The people cell: its faces open a menu to add or take off people.
#[component]
pub fn AssigneePicker(
    assignee_ids: Vec<&'static str>,
    on_change: EventHandler<Vec<&'static str>>,
) -> Element {
    let assignees = people_of(&assignee_ids);
    let label = assignee_label_of(&assignees);
    let trigger_class = cn(&[CELL_TRIGGER, "w-auto min-w-7 px-1"]);
    rsx! {
        DropdownMenu {
            DropdownMenuTrigger { aria_label: label, class: trigger_class, {assignee_face_of(assignees)} }
            DropdownMenuContent { align: Align::End, class: "w-52",
                for person in PEOPLE {
                    DropdownMenuCheckboxItem {
                        key: "{person.id}",
                        checked: assignee_ids.contains(&person.id),
                        on_checked_change: {
                            let current_ids = assignee_ids.clone();
                            move |checked: bool| {
                                let next = toggled_ids(&current_ids, person.id, checked);
                                on_change.call(next);
                            }
                        },
                        PersonAvatar { person }
                        "{person.name}"
                    }
                }
            }
        }
    }
}
