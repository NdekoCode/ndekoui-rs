use leptos::ev;
use leptos::prelude::*;
use ndekoui_leptos::icons::{
    CalendarIcon, CircleDashedIcon, ClockIcon, HashIcon, PlusIcon, UsersIcon, XIcon,
};

use crate::components::ui::chip::Chip;
use crate::components::ui::dropdown_menu::{
    DropdownMenu, DropdownMenuCheckboxItem, DropdownMenuContent, DropdownMenuItem,
    DropdownMenuRadioGroup, DropdownMenuRadioItem, DropdownMenuSeparator, DropdownMenuTrigger,
};

use super::data::{
    LABELS, Label, PEOPLE, PRIORITIES, Person, Priority, PriorityId, STATUSES, Status, StatusId,
    TaskDetail,
};
use super::detail_model::{
    DatePreset, ESTIMATE_PRESETS, date_presets_of, duration_label, is_overdue, labels_of,
    long_date_of, people_of, priority_id_of, priority_of, status_id_of, status_of, toggled_ids,
};
use super::motion_parts::Swap;
use super::task_edits::TaskPatch;
use super::task_glyphs::{PersonAvatar, PriorityGlyph, StatusGlyph};

const VALUE_TRIGGER: &str = "inline-flex h-7 min-w-0 max-w-full -mx-1.5 cursor-pointer items-center gap-1.5 rounded-md px-1.5 text-[13px] outline-none transition-colors duration-150 hover:bg-foreground/5 focus-visible:ring-[3px] focus-visible:ring-ring/25 data-popup-open:bg-foreground/5";

const ADD_SLOT: &str = "inline-flex size-6 shrink-0 cursor-pointer items-center justify-center rounded-full hairline-border border-dashed border-foreground/20 text-muted-foreground outline-none transition-colors duration-150 hover:border-foreground/35 hover:text-foreground focus-visible:ring-[3px] focus-visible:ring-ring/25 data-popup-open:border-foreground/35";

/// What a value shows while it is not set.
#[component]
fn EmptyValue(text: &'static str) -> impl IntoView {
    view! {
        <span class="text-muted-foreground inline-flex items-center gap-1">
            <PlusIcon class="size-3.5" />
            {text}
        </span>
    }
}

/// A property's icon and name, beside its value.
#[component]
fn PropertyRow(icon: AnyView, label: &'static str, children: Children) -> impl IntoView {
    view! {
        <div class="flex min-h-9 items-center gap-2">
            <div class="text-muted-foreground flex w-[6.75rem] shrink-0 items-center gap-2 text-[13px] [&_svg]:size-4">
                {icon}
                {label}
            </div>
            <div class="flex min-w-0 flex-1 flex-wrap items-center gap-1">{children()}</div>
        </div>
    }
}

fn status_label_of(status: StatusId) -> String {
    let name = status_of(status).name;
    format!("Status: {name}. Change status")
}

fn status_item_of(status: Status) -> impl IntoView + use<> {
    view! {
        <DropdownMenuRadioItem value=status.id.value() close_on_click=true>
            <StatusGlyph status=status.id />
            {status.name}
        </DropdownMenuRadioItem>
    }
}

/// The menu's statuses, drawn anew each time the menu opens.
fn status_items() -> impl IntoView {
    let items = STATUSES.into_iter().map(status_item_of);
    items.collect_view()
}

/// The task's status, picked from a menu.
#[component]
fn StatusValue(task: Signal<TaskDetail>, on_patch: Callback<TaskPatch>) -> impl IntoView {
    let status = Signal::derive(move || task.with(|current| current.status));
    let status_key = Signal::derive(move || status.get().value().to_string());
    let label = move || status_label_of(status.get());
    let name = move || status_of(status.get()).name;
    let pick = move |value: String| {
        let picked = status_id_of(&value);
        if let Some(picked) = picked {
            on_patch.run(TaskPatch::Status(picked));
        }
    };
    view! {
        <DropdownMenu>
            <DropdownMenuTrigger attr:aria-label=label class=VALUE_TRIGGER>
                <Swap swap_key=status_key>
                    <StatusGlyph status=status />
                </Swap>
                <span class="truncate">{name}</span>
            </DropdownMenuTrigger>
            <DropdownMenuContent class="w-48">
                <DropdownMenuRadioGroup value=status_key on_value_change=pick>
                    {status_items()}
                </DropdownMenuRadioGroup>
            </DropdownMenuContent>
        </DropdownMenu>
    }
}

fn priority_label_of(priority: PriorityId) -> String {
    let name = priority_of(priority).name;
    format!("Priority: {name}. Change priority")
}

fn priority_item_of(priority: Priority) -> impl IntoView + use<> {
    view! {
        <DropdownMenuRadioItem value=priority.id.value() close_on_click=true>
            <PriorityGlyph priority=priority.id />
            {priority.name}
        </DropdownMenuRadioItem>
    }
}

/// The menu's priorities, drawn anew each time the menu opens.
fn priority_items() -> impl IntoView {
    let items = PRIORITIES.into_iter().map(priority_item_of);
    items.collect_view()
}

/// The task's priority, picked from a menu.
#[component]
fn PriorityValue(task: Signal<TaskDetail>, on_patch: Callback<TaskPatch>) -> impl IntoView {
    let priority = Signal::derive(move || task.with(|current| current.priority));
    let priority_key = Signal::derive(move || priority.get().value().to_string());
    let is_set = Signal::derive(move || priority.get() != PriorityId::None);
    let label = move || priority_label_of(priority.get());
    let name = move || priority_of(priority.get()).name;
    let pick = move |value: String| {
        let picked = priority_id_of(&value);
        if let Some(picked) = picked {
            on_patch.run(TaskPatch::Priority(picked));
        }
    };
    view! {
        <DropdownMenu>
            <DropdownMenuTrigger attr:aria-label=label class=VALUE_TRIGGER>
                <Show
                    when=move || is_set.get()
                    fallback=|| view! { <EmptyValue text="Set priority" /> }
                >
                    <Swap swap_key=priority_key>
                        <PriorityGlyph priority=priority />
                    </Swap>
                    <span class="truncate">{name}</span>
                </Show>
            </DropdownMenuTrigger>
            <DropdownMenuContent class="w-44">
                <DropdownMenuRadioGroup value=priority_key on_value_change=pick>
                    {priority_items()}
                </DropdownMenuRadioGroup>
            </DropdownMenuContent>
        </DropdownMenu>
    }
}

fn first_name_of(name: &'static str) -> &'static str {
    let Some((first_name, _)) = name.split_once(' ') else {
        return name;
    };
    first_name
}

fn person_chip_of(person: Person) -> impl IntoView {
    view! {
        <span class="bg-card hairline-ring ring-border inline-flex h-6 max-w-40 items-center gap-1.5 rounded-full ps-0.5 pe-2 text-xs">
            <PersonAvatar person=person />
            <span class="truncate">{first_name_of(person.name)}</span>
        </span>
    }
}

fn person_item_of(
    person: Person,
    assignee_ids: Signal<Vec<&'static str>>,
    on_toggle: Callback<(&'static str, bool)>,
) -> impl IntoView + use<> {
    let is_checked = Signal::derive(move || assignee_ids.with(|ids| ids.contains(&person.id)));
    let toggle = move |checked: bool| on_toggle.run((person.id, checked));
    view! {
        <DropdownMenuCheckboxItem checked=is_checked on_checked_change=toggle>
            <PersonAvatar person=person />
            {person.name}
        </DropdownMenuCheckboxItem>
    }
}

/// The menu's people, drawn anew each time the menu opens.
fn person_items(
    assignee_ids: Signal<Vec<&'static str>>,
    on_toggle: Callback<(&'static str, bool)>,
) -> impl IntoView {
    let people = PEOPLE.into_iter();
    let items = people.map(move |person| person_item_of(person, assignee_ids, on_toggle));
    items.collect_view()
}

/// The people on the task, as chips, with a menu to add or take off people.
#[component]
fn PeopleValue(task: Signal<TaskDetail>, on_patch: Callback<TaskPatch>) -> impl IntoView {
    let assignee_ids = Signal::derive(move || task.with(|current| current.assignee_ids.clone()));
    let has_assignees = Memo::new(move |_| assignee_ids.with(|ids| !ids.is_empty()));
    let toggle = Callback::new(move |(person_id, is_included): (&'static str, bool)| {
        let next = assignee_ids.with_untracked(|ids| toggled_ids(ids, person_id, is_included));
        on_patch.run(TaskPatch::Assignees(next));
    });
    let chips = move || {
        let assignees = assignee_ids.with(|ids| people_of(ids));
        let chips = assignees.into_iter().map(person_chip_of);
        chips.collect_view()
    };
    view! {
        <Show
            when=move || has_assignees.get()
            fallback=move || {
                view! {
                    <DropdownMenu>
                        <DropdownMenuTrigger class=VALUE_TRIGGER>
                            <EmptyValue text="Add people" />
                        </DropdownMenuTrigger>
                        <DropdownMenuContent class="w-52">
                            {person_items(assignee_ids, toggle)}
                        </DropdownMenuContent>
                    </DropdownMenu>
                }
            }
        >
            {chips}
            <DropdownMenu>
                <DropdownMenuTrigger attr:aria-label="Change people" class=ADD_SLOT>
                    <PlusIcon class="size-3.5" />
                </DropdownMenuTrigger>
                <DropdownMenuContent class="w-52">
                    {person_items(assignee_ids, toggle)}
                </DropdownMenuContent>
            </DropdownMenu>
        </Show>
    }
}

fn label_chip_of(label: Label) -> impl IntoView {
    view! {
        <Chip color=label.color class="h-6 px-2">
            {label.name}
        </Chip>
    }
}

fn label_item_of(
    label: Label,
    label_ids: Signal<Vec<&'static str>>,
    on_toggle: Callback<(&'static str, bool)>,
) -> impl IntoView + use<> {
    let is_checked = Signal::derive(move || label_ids.with(|ids| ids.contains(&label.id)));
    let toggle = move |checked: bool| on_toggle.run((label.id, checked));
    let dot_style = format!("background-color:{}", label.color);
    view! {
        <DropdownMenuCheckboxItem checked=is_checked on_checked_change=toggle>
            <span aria-hidden="true" style=dot_style class="mx-1 size-2 shrink-0 rounded-full"></span>
            {label.name}
        </DropdownMenuCheckboxItem>
    }
}

/// The menu's labels, drawn anew each time the menu opens.
fn label_items(
    label_ids: Signal<Vec<&'static str>>,
    on_toggle: Callback<(&'static str, bool)>,
) -> impl IntoView {
    let labels = LABELS.into_iter();
    let items = labels.map(move |label| label_item_of(label, label_ids, on_toggle));
    items.collect_view()
}

/// The task's labels, as chips, with a menu to add or take off labels.
#[component]
fn LabelsValue(task: Signal<TaskDetail>, on_patch: Callback<TaskPatch>) -> impl IntoView {
    let label_ids = Signal::derive(move || task.with(|current| current.label_ids.clone()));
    let has_labels = Memo::new(move |_| label_ids.with(|ids| !ids.is_empty()));
    let toggle = Callback::new(move |(label_id, is_included): (&'static str, bool)| {
        let next = label_ids.with_untracked(|ids| toggled_ids(ids, label_id, is_included));
        on_patch.run(TaskPatch::Labels(next));
    });
    let chips = move || {
        let labels = label_ids.with(|ids| labels_of(ids));
        let chips = labels.into_iter().map(label_chip_of);
        chips.collect_view()
    };
    view! {
        <Show
            when=move || has_labels.get()
            fallback=move || {
                view! {
                    <DropdownMenu>
                        <DropdownMenuTrigger class=VALUE_TRIGGER>
                            <EmptyValue text="Add label" />
                        </DropdownMenuTrigger>
                        <DropdownMenuContent class="w-48">
                            {label_items(label_ids, toggle)}
                        </DropdownMenuContent>
                    </DropdownMenu>
                }
            }
        >
            {chips}
            <DropdownMenu>
                <DropdownMenuTrigger attr:aria-label="Change labels" class=ADD_SLOT>
                    <PlusIcon class="size-3.5" />
                </DropdownMenuTrigger>
                <DropdownMenuContent class="w-48">
                    {label_items(label_ids, toggle)}
                </DropdownMenuContent>
            </DropdownMenu>
        </Show>
    }
}

fn due_tone_of(task: &TaskDetail) -> String {
    if is_overdue(task) {
        return "text-destructive-ink".to_string();
    }
    String::new()
}

fn preset_item_of(preset: DatePreset) -> impl IntoView {
    let date_label = long_date_of(&preset.date);
    view! {
        <DropdownMenuRadioItem value=preset.date close_on_click=true>
            <CalendarIcon />
            <span class="flex-1">{preset.label}</span>
            <span class="text-muted-foreground text-xs tabular-nums">{date_label}</span>
        </DropdownMenuRadioItem>
    }
}

/// The menu's dates, drawn anew each time the menu opens.
fn preset_items() -> impl IntoView {
    let presets = date_presets_of();
    let items = presets.into_iter().map(preset_item_of);
    items.collect_view()
}

/// The task's due date, picked from a few days ahead, or cleared.
#[component]
fn DueValue(task: Signal<TaskDetail>, on_patch: Callback<TaskPatch>) -> impl IntoView {
    let due = Signal::derive(move || task.with(|current| current.due.clone()));
    let due_key = Signal::derive(move || due.get().unwrap_or_default());
    let has_due = Memo::new(move |_| due.with(|current| current.is_some()));
    let is_late = Signal::derive(move || task.with(is_overdue));
    let tone = Signal::derive(move || task.with(due_tone_of));
    let due_label = move || long_date_of(&due_key.get());
    let pick = move |value: String| on_patch.run(TaskPatch::Due(Some(value)));
    let clear = move |_: ev::MouseEvent| on_patch.run(TaskPatch::Due(None));
    view! {
        <DropdownMenu>
            <DropdownMenuTrigger class=VALUE_TRIGGER>
                <Show
                    when=move || has_due.get()
                    fallback=|| view! { <EmptyValue text="Add date" /> }
                >
                    <Swap swap_key=due_key class=tone>
                        {due_label}
                        <Show when=move || is_late.get()>
                            <span class="sr-only">", overdue"</span>
                        </Show>
                    </Swap>
                </Show>
            </DropdownMenuTrigger>
            <DropdownMenuContent class="w-60">
                <DropdownMenuRadioGroup value=due_key on_value_change=pick>
                    {preset_items()}
                </DropdownMenuRadioGroup>
                <Show when=move || has_due.get()>
                    <DropdownMenuSeparator />
                    <DropdownMenuItem on_click=clear>
                        <XIcon />
                        "Clear date"
                    </DropdownMenuItem>
                </Show>
            </DropdownMenuContent>
        </DropdownMenu>
    }
}

fn estimate_key_of(estimate: Option<u32>) -> String {
    let Some(minutes) = estimate else {
        return String::new();
    };
    minutes.to_string()
}

fn estimate_item_of(minutes: u32) -> impl IntoView {
    view! {
        <DropdownMenuRadioItem value=minutes.to_string() close_on_click=true>
            <ClockIcon />
            <span class="tabular-nums">{duration_label(minutes)}</span>
        </DropdownMenuRadioItem>
    }
}

/// The menu's estimates, drawn anew each time the menu opens.
fn estimate_items() -> impl IntoView {
    let items = ESTIMATE_PRESETS.into_iter().map(estimate_item_of);
    items.collect_view()
}

/// The task's estimate, picked from a few durations, or cleared.
#[component]
fn EstimateValue(task: Signal<TaskDetail>, on_patch: Callback<TaskPatch>) -> impl IntoView {
    let estimate = Signal::derive(move || task.with(|current| current.estimate_minutes));
    let estimate_key = Signal::derive(move || estimate_key_of(estimate.get()));
    let has_estimate = Memo::new(move |_| estimate.get().is_some());
    let estimate_label = move || {
        let minutes = estimate.get().unwrap_or_default();
        duration_label(minutes)
    };
    let pick = move |value: String| {
        let minutes = value.parse::<u32>();
        if let Ok(minutes) = minutes {
            on_patch.run(TaskPatch::Estimate(Some(minutes)));
        }
    };
    let clear = move |_: ev::MouseEvent| on_patch.run(TaskPatch::Estimate(None));
    view! {
        <DropdownMenu>
            <DropdownMenuTrigger class=VALUE_TRIGGER>
                <Show
                    when=move || has_estimate.get()
                    fallback=|| view! { <EmptyValue text="Estimate" /> }
                >
                    <Swap swap_key=estimate_key class="tabular-nums">
                        {estimate_label}
                    </Swap>
                </Show>
            </DropdownMenuTrigger>
            <DropdownMenuContent class="w-40">
                <DropdownMenuRadioGroup value=estimate_key on_value_change=pick>
                    {estimate_items()}
                </DropdownMenuRadioGroup>
                <Show when=move || has_estimate.get()>
                    <DropdownMenuSeparator />
                    <DropdownMenuItem on_click=clear>
                        <XIcon />
                        "Clear estimate"
                    </DropdownMenuItem>
                </Show>
            </DropdownMenuContent>
        </DropdownMenu>
    }
}

/// The task's properties in two columns, each picked in place.
#[component]
pub fn PropertyRows(
    #[prop(into)] task: Signal<TaskDetail>,
    on_patch: Callback<TaskPatch>,
) -> impl IntoView {
    let status_icon = view! { <CircleDashedIcon /> }.into_any();
    let priority_icon = view! {
        <PriorityGlyph priority=PriorityId::High class="text-muted-foreground" />
    }
    .into_any();
    let people_icon = view! { <UsersIcon /> }.into_any();
    let labels_icon = view! { <HashIcon /> }.into_any();
    let due_icon = view! { <CalendarIcon /> }.into_any();
    let estimate_icon = view! { <ClockIcon /> }.into_any();
    view! {
        <div class="grid gap-x-8 @xl:grid-cols-2">
            <PropertyRow icon=status_icon label="Status">
                <StatusValue task=task on_patch=on_patch />
            </PropertyRow>
            <PropertyRow icon=priority_icon label="Priority">
                <PriorityValue task=task on_patch=on_patch />
            </PropertyRow>
            <PropertyRow icon=people_icon label="People">
                <PeopleValue task=task on_patch=on_patch />
            </PropertyRow>
            <PropertyRow icon=labels_icon label="Labels">
                <LabelsValue task=task on_patch=on_patch />
            </PropertyRow>
            <PropertyRow icon=due_icon label="Due date">
                <DueValue task=task on_patch=on_patch />
            </PropertyRow>
            <PropertyRow icon=estimate_icon label="Estimate">
                <EstimateValue task=task on_patch=on_patch />
            </PropertyRow>
        </div>
    }
}
