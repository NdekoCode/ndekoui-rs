use dioxus::prelude::*;
use ndekoui_dioxus::icons::{FilterIcon, GaugeIcon, HashIcon, UserIcon, XIcon};
use ndekoui_dioxus::position::Align;

use crate::components::ui::avatar::Avatar;
use crate::components::ui::button::{ButtonSize, ButtonVariant, button_variants};
use crate::components::ui::dropdown_menu::{
    DropdownMenu, DropdownMenuCheckboxItem, DropdownMenuContent, DropdownMenuItem,
    DropdownMenuSeparator, DropdownMenuSub, DropdownMenuSubContent, DropdownMenuSubTrigger,
    DropdownMenuTrigger,
};
use crate::components::ui::kbd::Kbd;

use super::board_filters::{Filters, active_filter_count_of, toggled_value};
use super::data::{LABELS, LabelId, PEOPLE, PRIORITIES, Priority, Task};

const ACTIVE_COUNT: &str = "bg-primary/10 text-primary-ink -mr-1.5 inline-flex h-5 min-w-5 items-center justify-center rounded-full px-1.5 text-xs tabular-nums";

const PRIORITY_ORDER: [Priority; 4] = [
    Priority::Urgent,
    Priority::High,
    Priority::Medium,
    Priority::Low,
];

const LABEL_ORDER: [LabelId; 5] = [
    LabelId::Design,
    LabelId::Web,
    LabelId::Mobile,
    LabelId::Api,
    LabelId::Research,
];

#[derive(Clone, Copy, PartialEq)]
enum FilterKey {
    Priority,
    Assignee,
    Label,
}

/// A value one of the submenus filters on.
#[derive(Clone, Copy, PartialEq)]
enum FilterValue {
    Priority(Priority),
    Assignee(&'static str),
    Label(LabelId),
}

/// What an option draws before its name.
#[derive(Clone, Copy, PartialEq)]
enum OptionGlyph {
    Dot(&'static str),
    Person(&'static str),
}

#[derive(Clone, Copy, PartialEq)]
struct FilterOption {
    value: FilterValue,
    label: &'static str,
    count: usize,
    glyph: OptionGlyph,
}

#[derive(Clone, PartialEq)]
struct FilterProperty {
    key: FilterKey,
    label: &'static str,
    options: Vec<FilterOption>,
}

fn priority_options_of(tasks: &[Task]) -> Vec<FilterOption> {
    let mut options = Vec::new();
    for priority in PRIORITY_ORDER {
        let meta = &PRIORITIES[priority as usize];
        let matching = tasks.iter().filter(|task| task.priority == priority);
        let option = FilterOption {
            value: FilterValue::Priority(priority),
            label: meta.label,
            count: matching.count(),
            glyph: OptionGlyph::Dot(meta.color),
        };
        options.push(option);
    }
    options
}

fn assignee_options_of(tasks: &[Task]) -> Vec<FilterOption> {
    let mut options = Vec::new();
    for person in PEOPLE {
        let matching = tasks
            .iter()
            .filter(|task| task.assignee_ids.contains(&person.id));
        let option = FilterOption {
            value: FilterValue::Assignee(person.id),
            label: person.name,
            count: matching.count(),
            glyph: OptionGlyph::Person(person.name),
        };
        options.push(option);
    }
    options
}

fn label_options_of(tasks: &[Task]) -> Vec<FilterOption> {
    let mut options = Vec::new();
    for label in LABEL_ORDER {
        let meta = &LABELS[label as usize];
        let matching = tasks.iter().filter(|task| task.labels.contains(&label));
        let option = FilterOption {
            value: FilterValue::Label(label),
            label: meta.label,
            count: matching.count(),
            glyph: OptionGlyph::Dot(meta.color),
        };
        options.push(option);
    }
    options
}

fn filter_properties_of(tasks: &[Task]) -> Vec<FilterProperty> {
    vec![
        FilterProperty {
            key: FilterKey::Priority,
            label: "Priority",
            options: priority_options_of(tasks),
        },
        FilterProperty {
            key: FilterKey::Assignee,
            label: "Assignee",
            options: assignee_options_of(tasks),
        },
        FilterProperty {
            key: FilterKey::Label,
            label: "Label",
            options: label_options_of(tasks),
        },
    ]
}

fn picked_count_of(filters: &Filters, key: FilterKey) -> usize {
    match key {
        FilterKey::Priority => filters.priorities.len(),
        FilterKey::Assignee => filters.assignee_ids.len(),
        FilterKey::Label => filters.labels.len(),
    }
}

fn is_picked(filters: &Filters, value: FilterValue) -> bool {
    match value {
        FilterValue::Priority(priority) => filters.priorities.contains(&priority),
        FilterValue::Assignee(person_id) => filters.assignee_ids.contains(&person_id),
        FilterValue::Label(label) => filters.labels.contains(&label),
    }
}

/// `filters` with `value` taken out when it is picked, added when it is not.
fn toggled_filters(filters: &Filters, value: FilterValue) -> Filters {
    let mut next = filters.clone();
    match value {
        FilterValue::Priority(priority) => {
            next.priorities = toggled_value(&filters.priorities, priority);
        }
        FilterValue::Assignee(person_id) => {
            next.assignee_ids = toggled_value(&filters.assignee_ids, person_id);
        }
        FilterValue::Label(label) => {
            next.labels = toggled_value(&filters.labels, label);
        }
    }
    next
}

fn property_glyph_of(key: FilterKey) -> Element {
    match key {
        FilterKey::Priority => rsx! {
            GaugeIcon {}
        },
        FilterKey::Assignee => rsx! {
            UserIcon {}
        },
        FilterKey::Label => rsx! {
            HashIcon {}
        },
    }
}

/// A dot in a glyph-sized box, in a priority's or a label's color.
#[component]
fn Dot(color: &'static str) -> Element {
    let dot_style = format!("background-color:{color}");
    rsx! {
        span {
            aria_hidden: "true",
            class: "flex size-4 items-center justify-center",
            span { style: dot_style, class: "size-2 rounded-full" }
        }
    }
}

fn option_glyph_of(glyph: OptionGlyph) -> Element {
    match glyph {
        OptionGlyph::Dot(color) => rsx! {
            Dot { color }
        },
        OptionGlyph::Person(name) => rsx! {
            Avatar { class: "size-4", seed: name }
        },
    }
}

/// One value of a property, checked while the filters hold it.
#[component]
fn OptionItem(option: FilterOption, filters: Filters, on_change: EventHandler<Filters>) -> Element {
    let is_checked = is_picked(&filters, option.value);
    let toggled = toggled_filters(&filters, option.value);
    rsx! {
        DropdownMenuCheckboxItem {
            checked: is_checked,
            on_checked_change: move |_: bool| on_change.call(toggled.clone()),
            {option_glyph_of(option.glyph)}
            span { class: "min-w-0 flex-1 truncate", "{option.label}" }
            span { class: "text-muted-foreground text-xs tabular-nums", "{option.count}" }
        }
    }
}

/// One property's submenu, with the number of values picked under it.
#[component]
fn PropertyMenu(
    property: FilterProperty,
    filters: Filters,
    on_change: EventHandler<Filters>,
) -> Element {
    let picked_count = picked_count_of(&filters, property.key);
    let has_picked = picked_count > 0;
    rsx! {
        DropdownMenuSub {
            DropdownMenuSubTrigger {
                {property_glyph_of(property.key)}
                span { class: "flex-1", "{property.label}" }
                if has_picked {
                    Kbd { class: "mr-1", "{picked_count}" }
                }
            }
            DropdownMenuSubContent { class: "w-56",
                for option in property.options {
                    OptionItem {
                        key: "{option.label}",
                        option,
                        filters: filters.clone(),
                        on_change,
                    }
                }
            }
        }
    }
}

/// One row per property, a submenu of values that apply at once, and Clear
/// filters last.
#[component]
pub fn FilterMenu(tasks: Vec<Task>, filters: Filters, on_change: EventHandler<Filters>) -> Element {
    let properties = filter_properties_of(&tasks);
    let active_count = active_filter_count_of(&filters);
    let has_filters = active_count > 0;
    let trigger_class = button_variants(ButtonVariant::Outline, ButtonSize::Default);
    rsx! {
        DropdownMenu {
            DropdownMenuTrigger { class: trigger_class,
                FilterIcon {}
                "Filter"
                if has_filters {
                    span { class: ACTIVE_COUNT,
                        "{active_count}"
                        span { class: "sr-only", " active" }
                    }
                }
            }
            DropdownMenuContent { align: Align::End, class: "w-52",
                for property in properties {
                    PropertyMenu {
                        key: "{property.label}",
                        property: property.clone(),
                        filters: filters.clone(),
                        on_change,
                    }
                }
                DropdownMenuSeparator {}
                DropdownMenuItem {
                    disabled: !has_filters,
                    onclick: move |_| on_change.call(Filters::default()),
                    XIcon {}
                    "Clear filters"
                }
            }
        }
    }
}
