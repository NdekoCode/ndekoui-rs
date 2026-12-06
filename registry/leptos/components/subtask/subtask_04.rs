use leptos::prelude::*;
use ndekoui_leptos::cn;
use ndekoui_leptos::icons::UserIcon;
use ndekoui_leptos::position::Align;

use crate::components::ui::dropdown_menu::{
    DropdownMenu, DropdownMenuContent, DropdownMenuRadioGroup, DropdownMenuRadioItem,
    DropdownMenuTrigger,
};

use super::parts::motion_parts::Swap;
use super::parts::people::{PEOPLE, Person, person_of};
use super::parts::subtask_data::{Subtask, first_subtasks, key_of, use_subtask};
use super::parts::subtask_parts::{
    PersonAvatar, STATUSES, Status, StatusGlyph, StatusId, status_id_of, status_of,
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

fn status_item_of(status: Status) -> impl IntoView {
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

fn person_item_of(person: Person) -> impl IntoView {
    view! {
        <DropdownMenuRadioItem value=person.id close_on_click=true>
            <PersonAvatar person=person />
            {person.name}
        </DropdownMenuRadioItem>
    }
}

/// The menu's people, drawn anew each time the menu opens.
fn people_items() -> impl IntoView {
    let items = PEOPLE.into_iter().map(person_item_of);
    items.collect_view()
}

#[component]
fn StatusMenu(
    #[prop(into)] subtask: Signal<Subtask>,
    on_pick: Callback<StatusId>,
) -> impl IntoView {
    let status = Signal::derive(move || subtask.with(|shown| shown.status));
    let status_key = Signal::derive(move || status.get().value().to_string());
    let label = move || subtask.with(status_label_of);
    let pick = move |value: String| {
        let picked = status_id_of(&value);
        if let Some(picked) = picked {
            on_pick.run(picked);
        }
    };
    view! {
        <DropdownMenu>
            <DropdownMenuTrigger attr:aria-label=label class=status_trigger_class()>
                <Swap swap_key=status_key>
                    <StatusGlyph status=status />
                </Swap>
            </DropdownMenuTrigger>
            <DropdownMenuContent class="w-44">
                <DropdownMenuRadioGroup value=status_key on_value_change=pick>
                    {status_items()}
                </DropdownMenuRadioGroup>
            </DropdownMenuContent>
        </DropdownMenu>
    }
}

fn assignee_face_of(assignee_id: Option<&'static str>) -> AnyView {
    let Some(assignee_id) = assignee_id else {
        return view! {
            <span class=EMPTY_FACE>
                <UserIcon class="size-3" />
            </span>
        }
        .into_any();
    };
    view! { <PersonAvatar person=person_of(assignee_id) /> }.into_any()
}

#[component]
fn AssigneeMenu(
    #[prop(into)] subtask: Signal<Subtask>,
    on_pick: Callback<Option<&'static str>>,
) -> impl IntoView {
    let assignee_id = Signal::derive(move || subtask.with(|shown| shown.assignee_id));
    let value = Signal::derive(move || assignee_value_of(assignee_id.get()).to_string());
    let label = move || subtask.with(assignee_label_of);
    let pick = move |next: String| on_pick.run(assignee_id_of(&next));
    view! {
        <DropdownMenu>
            <DropdownMenuTrigger attr:aria-label=label class=assignee_trigger_class()>
                <Swap swap_key=value>{move || assignee_face_of(assignee_id.get())}</Swap>
            </DropdownMenuTrigger>
            <DropdownMenuContent align=Align::End class="w-48">
                <DropdownMenuRadioGroup value=value on_value_change=pick>
                    <DropdownMenuRadioItem value=UNASSIGNED close_on_click=true>
                        {assignee_face_of(None)}
                        "No assignee"
                    </DropdownMenuRadioItem>
                    {people_items()}
                </DropdownMenuRadioGroup>
            </DropdownMenuContent>
        </DropdownMenu>
    }
}

#[component]
fn BreakdownSegment(
    subtask: Subtask,
    #[prop(into)] subtasks: Signal<Vec<Subtask>>,
) -> impl IntoView {
    let current = use_subtask(subtasks, &subtask);
    let segment_style = move || current.with(|shown| segment_style_of(shown.status));
    view! { <span style=segment_style class=SEGMENT></span> }
}

#[component]
fn StatusBreakdown(#[prop(into)] subtasks: Signal<Vec<Subtask>>) -> impl IntoView {
    let summary = move || subtasks.with(|all| summary_of(all));
    view! {
        <div class="flex flex-col gap-1.5">
            <span aria-hidden="true" class="flex gap-0.5">
                <For each=move || subtasks.get() key=|subtask| subtask.id.clone() let:subtask>
                    <BreakdownSegment subtask=subtask subtasks=subtasks />
                </For>
            </span>
            <p class="text-muted-foreground text-xs">{summary}</p>
        </div>
    }
}

#[component]
fn SubtaskRow(
    subtask: Subtask,
    #[prop(into)] subtasks: Signal<Vec<Subtask>>,
    on_status: Callback<(String, StatusId)>,
    on_assignee: Callback<(String, Option<&'static str>)>,
) -> impl IntoView {
    let current = use_subtask(subtasks, &subtask);
    let id = StoredValue::new(subtask.id.clone());
    let pick_status =
        Callback::new(move |status: StatusId| on_status.run((id.get_value(), status)));
    let pick_assignee = Callback::new(move |assignee_id: Option<&'static str>| {
        on_assignee.run((id.get_value(), assignee_id));
    });
    let title_class = move || current.with(|shown| title_class_of(shown.status));
    view! {
        <li class="flex h-10 items-center gap-2 rounded-lg px-1">
            <StatusMenu subtask=current on_pick=pick_status />
            <span class="text-muted-foreground w-16 shrink-0 text-xs tabular-nums">
                {key_of(subtask.number)}
            </span>
            <span class=title_class>{subtask.title}</span>
            <AssigneeMenu subtask=current on_pick=pick_assignee />
        </li>
    }
}

/// Sub-tasks with a status and an assignee each, both changed from small
/// menus on the row; the bar above sums up the statuses.
#[component]
pub fn Subtask04() -> impl IntoView {
    let subtasks = RwSignal::new(first_subtasks(FIRST_COUNT));
    let set_status = Callback::new(move |(subtask_id, status): (String, StatusId)| {
        let change = move |subtask: &mut Subtask| subtask.status = status;
        subtasks.update(|current| *current = patched(current, &subtask_id, change));
    });
    let set_assignee = Callback::new(
        move |(subtask_id, assignee_id): (String, Option<&'static str>)| {
            let change = move |subtask: &mut Subtask| subtask.assignee_id = assignee_id;
            subtasks.update(|current| *current = patched(current, &subtask_id, change));
        },
    );
    view! {
        <section aria-label="Sub-tasks with status" class="w-full max-w-md">
            <header class="flex flex-col gap-3 px-1.5">
                <h3 class="text-sm font-medium">"Sub-tasks"</h3>
                <StatusBreakdown subtasks=subtasks />
            </header>
            <ul class="mt-3 flex flex-col">
                <For each=move || subtasks.get() key=|subtask| subtask.id.clone() let:subtask>
                    <SubtaskRow
                        subtask=subtask
                        subtasks=subtasks
                        on_status=set_status
                        on_assignee=set_assignee
                    />
                </For>
            </ul>
        </section>
    }
}
