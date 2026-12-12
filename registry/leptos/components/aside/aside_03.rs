use leptos::ev;
use leptos::prelude::*;
use ndekoui_leptos::cn;
use ndekoui_leptos::icons::XIcon;
use ndekoui_leptos::motion::{
    PresenceMode, PresenceMotion, PresenceRow, use_layout_slide, use_presence_list,
    use_row_presence,
};
use ndekoui_leptos::{use_id, use_prefers_reduced_motion};

use super::parts::aside_frame::{
    ASIDE_SURFACE, AsideCloseButton, AsideDescription, AsidePreview, AsideTitle,
};
use super::parts::motion::{LAYOUT_SLIDE, chip_variants_of, use_slid_list};
use super::parts::people::{PEOPLE, Person, first_name_of, person_by_id};
use super::parts::person_avatar::{AvatarSize, PersonAvatar};
use super::parts::task_meta::{
    MetaGlyph, PRIORITY_ORDER, PriorityId, STATUS_ORDER, StatusId, priority_id_of,
    priority_meta_of, status_meta_of,
};
use crate::components::core::motion_number::MotionNumber;
use crate::components::ui::animated_size::AnimatedSize;
use crate::components::ui::button::{Button, ButtonVariant};
use crate::components::ui::checkbox::Checkbox;
use crate::components::ui::chip::Chip;
use crate::components::ui::radio_group::{RadioGroup, RadioGroupItem};
use crate::components::ui::toggle::{ToggleSize, ToggleVariant};
use crate::components::ui::toggle_group::{ToggleGroup, ToggleGroupItem};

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
#[derive(Clone, Copy, PartialEq, Eq, Hash)]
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

/// A chip's label; the due chip keeps the one it showed once its preset is
/// cleared, while it leaves.
fn kept_label_of(previous: Option<&String>, filter: ActiveFilter, due: DuePreset) -> String {
    let is_cleared = due == DuePreset::Any;
    let kept = previous.filter(|_| is_cleared);
    if let Some(kept) = kept {
        return kept.clone();
    }
    filter_label_of(filter, due)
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

#[component]
fn FilterGroup(title: &'static str, children: Children) -> impl IntoView {
    view! {
        <fieldset class="flex flex-col gap-1">
            <legend class="text-muted-foreground mb-1.5 text-xs font-medium">{title}</legend>
            {children()}
        </fieldset>
    }
}

#[component]
fn CheckRow(
    #[prop(into)] is_checked: Signal<bool>,
    count: usize,
    on_toggle: Callback<()>,
    children: Children,
) -> impl IntoView {
    let id = use_id();
    let toggle = move |_: bool| on_toggle.run(());
    view! {
        <div class="hover:bg-foreground/[0.03] -mx-2 flex h-8 items-center gap-2.5 rounded-md px-2">
            <Checkbox id=id.clone() checked=is_checked on_checked_change=toggle />
            <label
                for=id
                class="flex min-w-0 flex-1 cursor-pointer items-center gap-2 text-[13px]"
            >
                {children()}
                <span class="text-muted-foreground ml-auto text-xs tabular-nums">{count}</span>
            </label>
        </div>
    }
}

/// One active filter's chip, scaling in and out as it joins or leaves.
#[component]
fn FilterChip(
    filter: ActiveFilter,
    filters: RwSignal<Filters>,
    presence: PresenceRow,
    motion: Signal<PresenceMotion>,
) -> impl IntoView {
    let presence = use_row_presence(presence, motion);
    let label = Memo::new(move |previous: Option<&String>| {
        let due = filters.with(|all| all.due);
        kept_label_of(previous, filter, due)
    });
    let remove_label = move || format!("Remove the filter {}", label.get());
    let remove = move |_: ev::MouseEvent| filters.update(|all| *all = without(all, filter));
    view! {
        <li class="flex" style=move || presence.style() node_ref=presence.node()>
            <Chip color="var(--primary)" class="h-6 gap-1 pr-0.5 pl-2 text-xs">
                {move || label.get()}
                <button
                    type="button"
                    aria-label=remove_label
                    on:click=remove
                    class=REMOVE_BUTTON
                >
                    <XIcon class="size-3" />
                </button>
            </Chip>
        </li>
    }
}

/// The chips of the active filters, sliding as one joins or leaves.
#[component]
fn FilterChips(filters: RwSignal<Filters>) -> impl IntoView {
    let should_reduce_motion = use_prefers_reduced_motion();
    let variants = Signal::derive(move || chip_variants_of(should_reduce_motion.get()));
    let active = Memo::new(move |_| filters.with(active_filters_of));
    let slide = use_layout_slide();
    let drawn = use_slid_list(active, slide, LAYOUT_SLIDE, should_reduce_motion);
    let chips = use_presence_list(
        drawn,
        |filter: &ActiveFilter| *filter,
        PresenceMode::PopLayout,
    );
    view! {
        <ul aria-label="Active filters" class="relative flex flex-wrap gap-1" node_ref=slide.node()>
            <For each=move || chips.rows() key=|row| row.key let:row>
                <FilterChip filter=row.item filters=filters presence=row.presence motion=variants />
            </For>
        </ul>
    }
}

#[component]
fn ActiveFilters(filters: RwSignal<Filters>) -> impl IntoView {
    let has_filters = move || filters.with(|all| !active_filters_of(all).is_empty());
    view! {
        <AnimatedSize>
            <Show
                when=has_filters
                fallback=|| {
                    view! {
                        <p class="text-muted-foreground py-1 text-[13px]">
                            "No filter: every task shows"
                        </p>
                    }
                }
            >
                <FilterChips filters=filters />
            </Show>
        </AnimatedSize>
    }
}

#[component]
fn TaskFilters() -> impl IntoView {
    let filters = RwSignal::new(initial_filters());
    let result_count =
        Signal::derive(move || filters.with(|all| count_where(|task| matches(task, all))));
    let has_results = Signal::derive(move || result_count.get() > 0);
    let has_active = Signal::derive(move || filters.with(|all| !active_filters_of(all).is_empty()));
    let result_value = Signal::derive(move || count_value_of(result_count.get()));
    let result_label = move || result_label_of(result_count.get());
    let priority_values =
        Signal::derive(move || filters.with(|all| priority_values_of(&all.priorities)));
    let change_priorities = move |values: Vec<String>| {
        let priorities = priorities_of(&values);
        filters.update(|all| all.priorities = priorities);
    };
    let due_value = Signal::derive(move || filters.with(|all| preset_of(all.due).key.to_string()));
    let change_due = move |value: String| {
        let preset = preset_of_key(&value);
        if let Some(preset) = preset {
            filters.update(|all| all.due = preset.value);
        }
    };
    let clear_all = move |_: ev::MouseEvent| filters.set(no_filters());
    let footer_class = cn(&[FOOTER, ASIDE_SURFACE]);
    let status_rows = move || {
        let rows = STATUS_ORDER.into_iter().map(|status| {
            let meta = status_meta_of(status);
            let is_checked =
                Signal::derive(move || filters.with(|all| all.statuses.contains(&status)));
            let count = count_where(|task| task.status == status);
            let toggle = Callback::new(move |()| {
                filters.update(|all| all.statuses = toggled(&all.statuses, status));
            });
            view! {
                <CheckRow is_checked=is_checked count=count on_toggle=toggle>
                    <MetaGlyph meta=meta />
                    {meta.label}
                </CheckRow>
            }
        });
        rows.collect_view()
    };
    let assignee_rows = move || {
        let rows = assignees().iter().map(|person| {
            let person_id = person.id;
            let is_checked =
                Signal::derive(move || filters.with(|all| all.assignees.contains(&person_id)));
            let count = count_where(|task| task.assignee == person_id);
            let toggle = Callback::new(move |()| {
                filters.update(|all| all.assignees = toggled(&all.assignees, person_id));
            });
            view! {
                <CheckRow is_checked=is_checked count=count on_toggle=toggle>
                    <PersonAvatar person=*person size=AvatarSize::Xs />
                    <span class="truncate">{person.name}</span>
                </CheckRow>
            }
        });
        rows.collect_view()
    };
    let priority_items = move || {
        let items = PRIORITY_ORDER.into_iter().map(|priority| {
            let meta = priority_meta_of(priority);
            view! {
                <ToggleGroupItem value=priority.value() class="justify-start gap-2 text-xs">
                    <MetaGlyph meta=meta />
                    {meta.label}
                </ToggleGroupItem>
            }
        });
        items.collect_view()
    };
    let due_items = move || {
        let items = DUE_PRESETS.iter().map(|preset| {
            view! {
                <label class="hover:bg-foreground/[0.03] -mx-2 flex h-8 cursor-pointer items-center gap-2.5 rounded-md px-2 text-[13px]">
                    <RadioGroupItem value=preset.key />
                    {preset.label}
                </label>
            }
        });
        items.collect_view()
    };
    let header = view! {
        <div class="flex flex-col gap-4 px-5 pt-5 pb-6">
            <div class="flex items-start gap-3">
                <div class="flex min-w-0 flex-1 flex-col gap-1">
                    <AsideTitle>"Filters"</AsideTitle>
                    <AsideDescription>"Tasks of the Product team"</AsideDescription>
                </div>
                <AsideCloseButton label="Close filters" class="-mt-1 -mr-2" />
            </div>
            <ActiveFilters filters=filters />
        </div>
    }
    .into_any();
    let groups = view! {
        <div class="flex flex-1 flex-col gap-6 px-5 pb-6">
            <FilterGroup title="Status">{status_rows}</FilterGroup>
            <FilterGroup title="Assignee">{assignee_rows}</FilterGroup>
            <FilterGroup title="Priority">
                <ToggleGroup
                    multiple=true
                    value=priority_values
                    on_value_change=change_priorities
                    variant=ToggleVariant::Outline
                    size=ToggleSize::Sm
                    attr:aria-label="Priority"
                    class="grid w-full grid-cols-2 gap-1.5"
                >
                    {priority_items}
                </ToggleGroup>
            </FilterGroup>
            <FilterGroup title="Due date">
                <RadioGroup value=due_value on_value_change=change_due class="gap-0">
                    {due_items}
                </RadioGroup>
            </FilterGroup>
        </div>
    }
    .into_any();
    let footer = view! {
        <div class=footer_class>
            <Button
                variant=ButtonVariant::Ghost
                disabled=Signal::derive(move || !has_active.get())
                on_click=clear_all
            >
                "Clear all"
            </Button>
            <Button disabled=Signal::derive(move || !has_results.get()) class="ml-auto">
                <Show when=move || has_results.get() fallback=|| "No task matches">
                    <span class="flex items-center gap-1">
                        "Show" <MotionNumber value=result_value /> {result_label}
                    </span>
                </Show>
            </Button>
        </div>
    }
    .into_any();
    view! {
        <div class="flex min-h-full flex-col">
            {header}
            {groups}
            {footer}
        </div>
    }
}

/// Task filters: status, assignee, priority and due date, with the active
/// ones as chips and the count of matching tasks.
#[component]
pub fn Aside03() -> impl IntoView {
    view! {
        <AsidePreview trigger_label="Open filters">
            <TaskFilters />
        </AsidePreview>
    }
}
