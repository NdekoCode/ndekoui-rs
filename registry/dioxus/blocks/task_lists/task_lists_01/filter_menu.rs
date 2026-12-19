use std::collections::HashMap;

use dioxus::prelude::*;
use ndekoui_dioxus::icons::{
    CircleDashedIcon, HashIcon, LayersIcon, ListFilterIcon, UserIcon, UserRoundIcon, XIcon,
};
use ndekoui_dioxus::position::Align;

use crate::components::core::motion_number::MotionNumber;
use crate::components::ui::button::{ButtonSize, ButtonVariant, button_variants};
use crate::components::ui::dropdown_menu::{
    DropdownMenu, DropdownMenuCheckboxItem, DropdownMenuContent, DropdownMenuItem,
    DropdownMenuSeparator, DropdownMenuSub, DropdownMenuSubContent, DropdownMenuSubTrigger,
    DropdownMenuTrigger,
};
use crate::components::ui::kbd::Kbd;

use super::data::{
    ISSUE_TYPES, IssueTypeId, LABELS, PEOPLE, PRIORITIES, Person, PriorityId, STATUSES, StatusId,
    Task,
};
use super::task_glyphs::{IssueTypeGem, PersonAvatar, PriorityGlyph, StatusGlyph};
use super::task_model::{
    FilterKey, Filters, NO_ASSIGNEE, active_filter_count_of, assignee_values_of,
};

const ACTIVE_COUNT: &str = "bg-primary/10 text-primary-ink -me-1.5 inline-flex h-5 min-w-5 items-center justify-center rounded-full px-1.5 text-xs";

/// What an option draws before its name.
#[derive(Clone, Copy, PartialEq)]
enum OptionGlyph {
    Status(StatusId),
    Priority(PriorityId),
    Person(Person),
    NoAssignee,
    Label(&'static str),
    Kind(IssueTypeId),
}

#[derive(Clone, Copy, PartialEq)]
struct FilterOption {
    value: &'static str,
    label: &'static str,
    glyph: OptionGlyph,
    count: usize,
}

#[derive(Clone, PartialEq)]
struct FilterProperty {
    key: FilterKey,
    label: &'static str,
    options: Vec<FilterOption>,
}
fn count_by(
    tasks: &[Task],
    values_of: impl Fn(&Task) -> Vec<&'static str>,
) -> HashMap<&'static str, usize> {
    let mut counts = HashMap::new();
    for task in tasks {
        for value in values_of(task) {
            let current = counts.entry(value).or_insert(0);
            *current += 1;
        }
    }
    counts
}

fn count_in(counts: &HashMap<&'static str, usize>, value: &str) -> usize {
    let found = counts.get(value);
    found.copied().unwrap_or(0)
}

fn status_values_of(task: &Task) -> Vec<&'static str> {
    vec![task.status.value()]
}

fn priority_values_of(task: &Task) -> Vec<&'static str> {
    vec![task.priority.value()]
}

fn label_values_of(task: &Task) -> Vec<&'static str> {
    task.label_ids.clone()
}

fn kind_values_of(task: &Task) -> Vec<&'static str> {
    vec![task.kind.value()]
}

fn filter_properties_of(tasks: &[Task]) -> Vec<FilterProperty> {
    let status_counts = count_by(tasks, status_values_of);
    let priority_counts = count_by(tasks, priority_values_of);
    let assignee_counts = count_by(tasks, assignee_values_of);
    let label_counts = count_by(tasks, label_values_of);
    let kind_counts = count_by(tasks, kind_values_of);

    let mut assignee_options = Vec::new();
    for person in PEOPLE {
        let option = FilterOption {
            value: person.id,
            label: person.name,
            glyph: OptionGlyph::Person(person),
            count: count_in(&assignee_counts, person.id),
        };
        assignee_options.push(option);
    }
    let nobody = FilterOption {
        value: NO_ASSIGNEE,
        label: "No assignee",
        glyph: OptionGlyph::NoAssignee,
        count: count_in(&assignee_counts, NO_ASSIGNEE),
    };
    assignee_options.push(nobody);

    let mut status_options = Vec::new();
    for status in STATUSES {
        let option = FilterOption {
            value: status.id.value(),
            label: status.name,
            glyph: OptionGlyph::Status(status.id),
            count: count_in(&status_counts, status.id.value()),
        };
        status_options.push(option);
    }

    let mut priority_options = Vec::new();
    for priority in PRIORITIES {
        let option = FilterOption {
            value: priority.id.value(),
            label: priority.name,
            glyph: OptionGlyph::Priority(priority.id),
            count: count_in(&priority_counts, priority.id.value()),
        };
        priority_options.push(option);
    }

    let mut label_options = Vec::new();
    for label in LABELS {
        let option = FilterOption {
            value: label.id,
            label: label.name,
            glyph: OptionGlyph::Label(label.color),
            count: count_in(&label_counts, label.id),
        };
        label_options.push(option);
    }

    let mut kind_options = Vec::new();
    for kind in ISSUE_TYPES {
        let option = FilterOption {
            value: kind.id.value(),
            label: kind.name,
            glyph: OptionGlyph::Kind(kind.id),
            count: count_in(&kind_counts, kind.id.value()),
        };
        kind_options.push(option);
    }

    vec![
        FilterProperty {
            key: FilterKey::Status,
            label: "Status",
            options: status_options,
        },
        FilterProperty {
            key: FilterKey::Priority,
            label: "Priority",
            options: priority_options,
        },
        FilterProperty {
            key: FilterKey::Assignee,
            label: "Assignee",
            options: assignee_options,
        },
        FilterProperty {
            key: FilterKey::Label,
            label: "Label",
            options: label_options,
        },
        FilterProperty {
            key: FilterKey::Kind,
            label: "Type",
            options: kind_options,
        },
    ]
}

fn property_glyph_of(key: FilterKey) -> Element {
    match key {
        FilterKey::Status => rsx! {
            CircleDashedIcon {}
        },
        FilterKey::Priority => rsx! {
            PriorityGlyph { priority: PriorityId::High, class: "text-muted-foreground" }
        },
        FilterKey::Assignee => rsx! {
            UserIcon {}
        },
        FilterKey::Label => rsx! {
            HashIcon {}
        },
        FilterKey::Kind => rsx! {
            LayersIcon {}
        },
    }
}

/// The dot a label option shows in its color.
#[component]
fn LabelDot(color: &'static str) -> Element {
    let dot_style = format!("background-color:{color}");
    rsx! {
        span {
            aria_hidden: "true",
            style: dot_style,
            class: "mx-1 size-2 shrink-0 rounded-full",
        }
    }
}

fn option_glyph_of(glyph: OptionGlyph) -> Element {
    match glyph {
        OptionGlyph::Status(status) => rsx! {
            StatusGlyph { status }
        },
        OptionGlyph::Priority(priority) => rsx! {
            PriorityGlyph { priority }
        },
        OptionGlyph::Person(person) => rsx! {
            PersonAvatar { person, class: "size-4 text-[8px]" }
        },
        OptionGlyph::NoAssignee => rsx! {
            UserRoundIcon {}
        },
        OptionGlyph::Label(color) => rsx! {
            LabelDot { color }
        },
        OptionGlyph::Kind(kind) => rsx! {
            IssueTypeGem { kind }
        },
    }
}

/// One property's submenu, with the values picked under it.
#[component]
fn PropertyMenu(
    property: FilterProperty,
    selected: Vec<&'static str>,
    on_toggle: EventHandler<(FilterKey, &'static str, bool)>,
) -> Element {
    let key = property.key;
    let selected_count = selected.len();
    let has_selection = selected_count > 0;
    rsx! {
        DropdownMenuSub {
            DropdownMenuSubTrigger {
                {property_glyph_of(key)}
                span { class: "flex-1", "{property.label}" }
                if has_selection {
                    Kbd { "{selected_count}" }
                }
            }
            DropdownMenuSubContent { class: "w-56",
                for option in property.options {
                    DropdownMenuCheckboxItem {
                        key: "{option.value}",
                        checked: selected.contains(&option.value),
                        on_checked_change: move |checked: bool| {
                            on_toggle.call((key, option.value, checked));
                        },
                        {option_glyph_of(option.glyph)}
                        span { class: "min-w-0 flex-1 truncate", "{option.label}" }
                        span { class: "text-muted-foreground text-xs tabular-nums", "{option.count}" }
                    }
                }
            }
        }
    }
}

/// The menu that narrows the list by status, priority, people, label
/// or type, with a count of each value.
#[component]
pub fn FilterMenu(
    tasks: Vec<Task>,
    filters: Filters,
    on_toggle: EventHandler<(FilterKey, &'static str, bool)>,
    on_clear: EventHandler<()>,
) -> Element {
    let properties = filter_properties_of(&tasks);
    let active_count = active_filter_count_of(&filters);
    let active_value = active_count as f64;
    let has_active = active_count > 0;
    let trigger_class = button_variants(ButtonVariant::Outline, ButtonSize::Default);
    rsx! {
        DropdownMenu {
            DropdownMenuTrigger { class: trigger_class,
                ListFilterIcon {}
                "Filter"
                if has_active {
                    span { class: ACTIVE_COUNT,
                        MotionNumber { value: active_value }
                        span { class: "sr-only", " active" }
                    }
                }
            }
            DropdownMenuContent { align: Align::End, class: "w-52",
                for property in properties {
                    PropertyMenu {
                        key: "{property.label}",
                        selected: filters.values(property.key).to_vec(),
                        property: property.clone(),
                        on_toggle,
                    }
                }
                DropdownMenuSeparator {}
                DropdownMenuItem {
                    disabled: !has_active,
                    onclick: move |_| on_clear.call(()),
                    XIcon {}
                    "Clear filters"
                }
            }
        }
    }
}
