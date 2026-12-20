use dioxus::prelude::*;
use ndekoui_dioxus::cn;
use ndekoui_dioxus::icons::XIcon;
use ndekoui_dioxus::motion::{
    PresenceMode, PresenceMotion, PresenceRow, use_layout_slide, use_presence_list,
    use_row_presence,
};
use ndekoui_dioxus::{use_id, use_prefers_reduced_motion};

use self::parts::aside_frame::{
    ASIDE_SURFACE, AsideCloseButton, AsideDescription, AsidePreview, AsideTitle,
};
use self::parts::motion::{LAYOUT_SLIDE, chip_variants_of};
use self::parts::people::{PEOPLE, Person, first_name_of, person_by_id};
use self::parts::person_avatar::{AvatarSize, PersonAvatar};
use self::parts::task_meta::{
    MetaGlyph, PRIORITY_ORDER, PriorityId, STATUS_ORDER, StatusId, priority_id_of,
    priority_meta_of, status_meta_of,
};
use crate::components::motion_number::MotionNumber;
use crate::components::animated_size::AnimatedSize;
use crate::components::button::{Button, ButtonVariant};
use crate::components::checkbox::Checkbox;
use crate::components::chip::Chip;
use crate::components::radio_group::{RadioGroup, RadioGroupItem};
use crate::components::toggle::{ToggleSize, ToggleVariant};
use crate::components::toggle_group::{ToggleGroup, ToggleGroupItem};

#[derive(Clone, Copy, PartialEq, Eq)]
enum Due {
    Overdue,
    ThisWeek,
    NextWeek,
    Later,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum DuePreset {
    Any,
    Overdue,
    ThisWeek,
    NextWeek,
}

struct Task {
    status: StatusId,
    assignee: &'static str,
    priority: PriorityId,
    due: Due,
}

#[derive(Clone, PartialEq)]
struct Filters {
    statuses: Vec<StatusId>,
    assignees: Vec<&'static str>,
    priorities: Vec<PriorityId>,
    due: DuePreset,
}

/// What an active filter chip removes.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
enum ActiveFilter {
    Status(StatusId),
    Assignee(&'static str),
    Priority(PriorityId),
    Due,
}

struct Preset {
    value: DuePreset,
    key: &'static str,
    label: &'static str,
    chip_label: &'static str,
}

const fn task_of(status: StatusId, assignee: &'static str, priority: PriorityId, due: Due) -> Task {
    Task {
        status,
        assignee,
        priority,
        due,
    }
}

const TASKS: [Task; 24] = [
    task_of(StatusId::Todo, "amara", PriorityId::High, Due::ThisWeek),
    task_of(StatusId::Todo, "priya", PriorityId::Medium, Due::NextWeek),
    task_of(
        StatusId::InProgress,
        "priya",
        PriorityId::Urgent,
        Due::Overdue,
    ),
    task_of(
        StatusId::InProgress,
        "lucas",
        PriorityId::High,
        Due::ThisWeek,
    ),
    task_of(
        StatusId::InReview,
        "mateo",
        PriorityId::Medium,
        Due::ThisWeek,
    ),
    task_of(StatusId::Backlog, "hana", PriorityId::Low, Due::Later),
    task_of(StatusId::Done, "amara", PriorityId::Medium, Due::ThisWeek),
    task_of(StatusId::Todo, "mateo", PriorityId::Low, Due::NextWeek),
    task_of(
        StatusId::InProgress,
        "amara",
        PriorityId::Medium,
        Due::ThisWeek,
    ),
    task_of(StatusId::Todo, "priya", PriorityId::High, Due::ThisWeek),
    task_of(StatusId::Backlog, "lucas", PriorityId::Low, Due::Later),
    task_of(StatusId::InReview, "priya", PriorityId::High, Due::Overdue),
    task_of(StatusId::Done, "hana", PriorityId::Urgent, Due::ThisWeek),
    task_of(StatusId::Todo, "hana", PriorityId::Medium, Due::Later),
    task_of(
        StatusId::InProgress,
        "mateo",
        PriorityId::Urgent,
        Due::ThisWeek,
    ),
    task_of(StatusId::Todo, "lucas", PriorityId::Medium, Due::NextWeek),
    task_of(StatusId::Backlog, "priya", PriorityId::Low, Due::Later),
    task_of(StatusId::Done, "mateo", PriorityId::High, Due::NextWeek),
    task_of(
        StatusId::InProgress,
        "priya",
        PriorityId::Medium,
        Due::NextWeek,
    ),
    task_of(StatusId::Todo, "amara", PriorityId::Low, Due::Later),
    task_of(
        StatusId::InReview,
        "lucas",
        PriorityId::Urgent,
        Due::ThisWeek,
    ),
    task_of(StatusId::Todo, "mateo", PriorityId::High, Due::Overdue),
    task_of(StatusId::Backlog, "amara", PriorityId::Medium, Due::Later),
    task_of(
        StatusId::InProgress,
        "hana",
        PriorityId::High,
        Due::NextWeek,
    ),
];

const DUE_PRESETS: [Preset; 4] = [
    Preset {
        value: DuePreset::Any,
        key: "any",
        label: "Any time",
        chip_label: "Any time",
    },
    Preset {
        value: DuePreset::Overdue,
        key: "overdue",
        label: "Overdue",
        chip_label: "Overdue",
    },
    Preset {
        value: DuePreset::ThisWeek,
        key: "this-week",
        label: "This week",
        chip_label: "Due this week",
    },
    Preset {
        value: DuePreset::NextWeek,
        key: "next-week",
        label: "Next week",
        chip_label: "Due next week",
    },
];

const ASSIGNEE_COUNT: usize = 5;

const REMOVE_BUTTON: &str = "hover:bg-foreground/10 focus-visible:ring-ring/25 flex size-5 cursor-pointer items-center justify-center rounded-[5px] outline-none focus-visible:ring-[3px]";

const FOOTER: &str = "sticky bottom-0 mt-auto flex items-center gap-2 px-5 pt-2 pb-4";

fn initial_filters() -> Filters {
    Filters {
        statuses: vec![StatusId::Todo, StatusId::InProgress],
        assignees: vec!["priya"],
        priorities: Vec::new(),
        due: DuePreset::Any,
    }
}

fn no_filters() -> Filters {
    Filters {
        statuses: Vec::new(),
        assignees: Vec::new(),
        priorities: Vec::new(),
        due: DuePreset::Any,
    }
}

fn assignees() -> &'static [Person] {
    let people: &'static [Person; 7] = &PEOPLE;
    &people[..ASSIGNEE_COUNT]
}

fn includes_or_all<Value: PartialEq>(picked: &[Value], value: &Value) -> bool {
    let is_unfiltered = picked.is_empty();
    is_unfiltered || picked.contains(value)
}

fn matches_due(preset: DuePreset, due: Due) -> bool {
    match preset {
        DuePreset::Any => true,
        DuePreset::Overdue => due == Due::Overdue,
        DuePreset::ThisWeek => due == Due::ThisWeek,
        DuePreset::NextWeek => due == Due::NextWeek,
    }
}

fn matches(task: &Task, filters: &Filters) -> bool {
    let status_matches = includes_or_all(&filters.statuses, &task.status);
    let assignee_matches = includes_or_all(&filters.assignees, &task.assignee);
    let priority_matches = includes_or_all(&filters.priorities, &task.priority);
    let due_matches = matches_due(filters.due, task.due);
    let person_matches = status_matches && assignee_matches;
    let rest_matches = priority_matches && due_matches;
    person_matches && rest_matches
}

fn toggled<Value: PartialEq + Copy>(values: &[Value], value: Value) -> Vec<Value> {
    if values.contains(&value) {
        let kept = values.iter().filter(|candidate| **candidate != value);
        return kept.copied().collect();
    }
    let mut next = values.to_vec();
    next.push(value);
    next
}

fn count_where(predicate: impl Fn(&Task) -> bool) -> usize {
    TASKS.iter().filter(|task| predicate(task)).count()
}

fn result_label_of(count: usize) -> &'static str {
    if count == 1 {
        return "task";
    }
    "tasks"
}

fn preset_of_key(key: &str) -> Option<&'static Preset> {
    let mut presets = DUE_PRESETS.iter();
    presets.find(|preset| preset.key == key)
}

fn preset_of(value: DuePreset) -> &'static Preset {
    let mut presets = DUE_PRESETS.iter();
    let found = presets.find(|preset| preset.value == value);
    found.unwrap_or(&DUE_PRESETS[0])
}

fn active_filters_of(filters: &Filters) -> Vec<ActiveFilter> {
    let mut active = Vec::new();
    for status in &filters.statuses {
        active.push(ActiveFilter::Status(*status));
    }
    for person_id in &filters.assignees {
        let is_known = person_by_id(person_id).is_some();
        if !is_known {
            continue;
        }
        active.push(ActiveFilter::Assignee(person_id));
    }
    for priority in &filters.priorities {
        active.push(ActiveFilter::Priority(*priority));
    }
    let has_due = filters.due != DuePreset::Any;
    if has_due {
        active.push(ActiveFilter::Due);
    }
    active
}

fn filter_label_of(filter: ActiveFilter, due: DuePreset) -> String {
    match filter {
        ActiveFilter::Status(status) => status_meta_of(status).label.to_string(),
        ActiveFilter::Assignee(person_id) => {
            let person = person_by_id(person_id);
            let first_name = person.as_ref().map(first_name_of);
            first_name.unwrap_or_default().to_string()
        }
        ActiveFilter::Priority(priority) => {
            let label = priority_meta_of(priority).label;
            format!("{label} priority")
        }
        ActiveFilter::Due => preset_of(due).chip_label.to_string(),
    }
}

/// The filters without the one a chip names.
fn without(filters: &Filters, filter: ActiveFilter) -> Filters {
    let mut next = filters.clone();
    match filter {
        ActiveFilter::Status(status) => next.statuses = toggled(&filters.statuses, status),
        ActiveFilter::Assignee(person_id) => {
            next.assignees = toggled(&filters.assignees, person_id);
        }
        ActiveFilter::Priority(priority) => {
            next.priorities = toggled(&filters.priorities, priority);
        }
        ActiveFilter::Due => next.due = DuePreset::Any,
    }
    next
}

fn priority_values_of(priorities: &[PriorityId]) -> Vec<String> {
    let values = priorities
        .iter()
        .map(|priority| priority.value().to_string());
    values.collect()
}

fn priorities_of(values: &[String]) -> Vec<PriorityId> {
    let known = values.iter().filter_map(|value| priority_id_of(value));
    known.collect()
}

fn count_value_of(count: usize) -> f64 {
    count as f64
}

/// An active filter with the label its chip shows; a leaving chip keeps
/// the last one.
#[derive(Clone, PartialEq)]
struct ShownFilter {
    filter: ActiveFilter,
    label: String,
}

fn shown_filters_of(filters: &Filters) -> Vec<ShownFilter> {
    let active = active_filters_of(filters);
    let shown = active.into_iter().map(|filter| ShownFilter {
        filter,
        label: filter_label_of(filter, filters.due),
    });
    shown.collect()
}

/// The chips as one text, so a change of them slides the others.
fn layout_of(shown: &[ShownFilter]) -> String {
    let labels: Vec<&str> = shown.iter().map(|item| item.label.as_str()).collect();
    labels.join(" ")
}

#[component]
fn FilterGroup(title: &'static str, children: Element) -> Element {
    rsx! {
        fieldset { class: "flex flex-col gap-1",
            legend { class: "text-muted-foreground mb-1.5 text-xs font-medium", "{title}" }
            {children}
        }
    }
}

#[component]
fn CheckRow(
    is_checked: bool,
    count: usize,
    on_toggle: EventHandler<()>,
    children: Element,
) -> Element {
    let id = use_id();
    rsx! {
        div { class: "hover:bg-foreground/[0.03] -mx-2 flex h-8 items-center gap-2.5 rounded-md px-2",
            Checkbox {
                id: "{id}",
                checked: is_checked,
                on_checked_change: move |_: bool| on_toggle.call(()),
            }
            label {
                r#for: "{id}",
                class: "flex min-w-0 flex-1 cursor-pointer items-center gap-2 text-[13px]",
                {children}
                span { class: "text-muted-foreground ml-auto text-xs tabular-nums", "{count}" }
            }
        }
    }
}

/// One active filter's chip, scaling in and out as it joins or leaves.
#[component]
fn FilterChip(
    shown: ShownFilter,
    filters: Signal<Filters>,
    presence: PresenceRow,
    motion: PresenceMotion,
) -> Element {
    let mut filters = filters;
    let presence = use_row_presence(presence, motion);
    let filter = shown.filter;
    let remove = move |_| {
        let next = without(&filters.read(), filter);
        filters.set(next);
    };
    rsx! {
        li {
            class: "flex",
            style: presence.style(),
            "data-ndekoui-pop": presence.pop_id(),
            "data-ndekoui-presence": presence.mark(),
            onmounted: move |event| presence.on_mounted(event),
            Chip {
                color: "var(--primary)",
                class: "h-6 gap-1 pr-0.5 pl-2 text-xs",
                "{shown.label}"
                button {
                    r#type: "button",
                    "aria-label": "Remove the filter {shown.label}",
                    onclick: remove,
                    class: REMOVE_BUTTON,
                    XIcon { class: "size-3" }
                }
            }
        }
    }
}

/// The chips of the active filters, sliding as one joins or leaves.
#[component]
fn FilterChips(filters: Signal<Filters>) -> Element {
    let should_reduce_motion = use_prefers_reduced_motion();
    let reduces_motion = should_reduce_motion();
    let variants = chip_variants_of(reduces_motion);
    let shown = shown_filters_of(&filters.read());
    let slide = use_layout_slide();
    let layout = layout_of(&shown);
    // Before the list pops its leaving chips, so the slide reads where the
    // others stood.
    slide.follow(&layout, &LAYOUT_SLIDE, reduces_motion);
    let chips = use_presence_list(
        &shown,
        |item: &ShownFilter| item.filter,
        PresenceMode::PopLayout,
    );
    rsx! {
        ul {
            "aria-label": "Active filters",
            class: "relative flex flex-wrap gap-1",
            "data-ndekoui-slide": slide.mark(),
            onmounted: move |event| slide.on_mounted(event),
            for row in chips.rows() {
                FilterChip {
                    key: "{row.key:?}",
                    shown: row.item,
                    filters,
                    presence: row.presence,
                    motion: variants,
                }
            }
        }
    }
}

#[component]
fn ActiveFilters(filters: Signal<Filters>) -> Element {
    let has_filters = !active_filters_of(&filters.read()).is_empty();
    rsx! {
        AnimatedSize {
            if has_filters {
                FilterChips { filters }
            } else {
                p { class: "text-muted-foreground py-1 text-[13px]", "No filter: every task shows" }
            }
        }
    }
}

#[component]
fn TaskFilters() -> Element {
    let mut filters = use_signal(initial_filters);
    let current = filters.read().clone();
    let result_count = count_where(|task| matches(task, &current));
    let has_results = result_count > 0;
    let has_active = !active_filters_of(&current).is_empty();
    let result_value = count_value_of(result_count);
    let priority_values = priority_values_of(&current.priorities);
    let due_value = preset_of(current.due).key;
    let footer_class = cn(&[FOOTER, ASIDE_SURFACE]);
    let change_priorities = move |values: Vec<String>| {
        let priorities = priorities_of(&values);
        filters.write().priorities = priorities;
    };
    let change_due = move |value: String| {
        let preset = preset_of_key(&value);
        if let Some(preset) = preset {
            filters.write().due = preset.value;
        }
    };
    rsx! {
        div { class: "flex min-h-full flex-col",
            div { class: "flex flex-col gap-4 px-5 pt-5 pb-6",
                div { class: "flex items-start gap-3",
                    div { class: "flex min-w-0 flex-1 flex-col gap-1",
                        AsideTitle { "Filters" }
                        AsideDescription { "Tasks of the Product team" }
                    }
                    AsideCloseButton { label: "Close filters", class: "-mt-1 -mr-2" }
                }
                ActiveFilters { filters }
            }
            div { class: "flex flex-1 flex-col gap-6 px-5 pb-6",
                FilterGroup { title: "Status",
                    for status in STATUS_ORDER {
                        CheckRow {
                            key: "{status.value()}",
                            is_checked: current.statuses.contains(&status),
                            count: count_where(|task| task.status == status),
                            on_toggle: move |()| {
                                let next = toggled(&filters.read().statuses, status);
                                filters.write().statuses = next;
                            },
                            MetaGlyph { meta: status_meta_of(status) }
                            "{status_meta_of(status).label}"
                        }
                    }
                }
                FilterGroup { title: "Assignee",
                    for person in assignees().iter() {
                        CheckRow {
                            key: "{person.id}",
                            is_checked: current.assignees.contains(&person.id),
                            count: count_where(|task| task.assignee == person.id),
                            on_toggle: move |()| {
                                let next = toggled(&filters.read().assignees, person.id);
                                filters.write().assignees = next;
                            },
                            PersonAvatar { person: *person, size: AvatarSize::Xs }
                            span { class: "truncate", "{person.name}" }
                        }
                    }
                }
                FilterGroup { title: "Priority",
                    ToggleGroup {
                        multiple: true,
                        value: priority_values,
                        on_value_change: change_priorities,
                        variant: ToggleVariant::Outline,
                        size: ToggleSize::Sm,
                        aria_label: "Priority",
                        class: "grid w-full grid-cols-2 gap-1.5",
                        for priority in PRIORITY_ORDER {
                            ToggleGroupItem {
                                key: "{priority.value()}",
                                value: priority.value(),
                                class: "justify-start gap-2 text-xs",
                                MetaGlyph { meta: priority_meta_of(priority) }
                                "{priority_meta_of(priority).label}"
                            }
                        }
                    }
                }
                FilterGroup { title: "Due date",
                    RadioGroup {
                        value: due_value,
                        on_value_change: change_due,
                        class: "gap-0",
                        for preset in DUE_PRESETS.iter() {
                            label {
                                key: "{preset.key}",
                                class: "hover:bg-foreground/[0.03] -mx-2 flex h-8 cursor-pointer items-center gap-2.5 rounded-md px-2 text-[13px]",
                                RadioGroupItem { value: preset.key }
                                "{preset.label}"
                            }
                        }
                    }
                }
            }
            div { class: footer_class,
                Button {
                    variant: ButtonVariant::Ghost,
                    disabled: !has_active,
                    onclick: move |_| filters.set(no_filters()),
                    "Clear all"
                }
                Button { disabled: !has_results, class: "ml-auto",
                    if has_results {
                        span { class: "flex items-center gap-1",
                            "Show"
                            MotionNumber { value: result_value }
                            "{result_label_of(result_count)}"
                        }
                    } else {
                        "No task matches"
                    }
                }
            }
        }
    }
}

fn task_filters(_: ()) -> Element {
    rsx! {
        TaskFilters {}
    }
}

/// Task filters: status, assignee, priority and due date, with the active
/// ones as chips and the count of matching tasks.
#[component]
pub fn Aside03() -> Element {
    rsx! {
        AsidePreview { trigger_label: "Open filters", content: task_filters }
    }
}

/// The parts this component shares with others of its category.
pub mod parts;
