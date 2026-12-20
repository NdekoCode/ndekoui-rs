use leptos::prelude::*;
use ndekoui_leptos::cn;
use ndekoui_leptos::icons::UserRoundPlusIcon;
use ndekoui_leptos::position::Align;

use crate::components::ui::dropdown_menu::{
    DropdownMenu, DropdownMenuCheckboxItem, DropdownMenuContent, DropdownMenuRadioGroup,
    DropdownMenuRadioItem, DropdownMenuTrigger,
};

use super::data::{PEOPLE, PRIORITIES, Person, Priority, PriorityId, STATUSES, Status, StatusId};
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

/// The status cell: its glyph opens a menu of the statuses.
#[component]
pub fn StatusPicker(
    #[prop(into)] status: Signal<StatusId>,
    on_change: Callback<StatusId>,
) -> impl IntoView {
    let status_key = Signal::derive(move || status.get().value().to_string());
    let label = move || status_label_of(status.get());
    let pick = move |value: String| {
        let picked = status_id_of(&value);
        if let Some(picked) = picked {
            on_change.run(picked);
        }
    };
    view! {
        <DropdownMenu>
            <DropdownMenuTrigger attr:aria-label=label class=CELL_TRIGGER>
                <Swap swap_key=status_key>
                    <StatusGlyph status=status />
                </Swap>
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

/// An unset priority shows only while the row is hovered or focused.
fn priority_swap_class_of(priority: PriorityId) -> String {
    let is_unset = priority == PriorityId::None;
    if is_unset {
        return HOVER_ONLY.to_string();
    }
    String::new()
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

/// The priority cell: its glyph opens a menu of the priorities.
#[component]
pub fn PriorityPicker(
    #[prop(into)] priority: Signal<PriorityId>,
    on_change: Callback<PriorityId>,
) -> impl IntoView {
    let priority_key = Signal::derive(move || priority.get().value().to_string());
    let swap_class = Signal::derive(move || priority_swap_class_of(priority.get()));
    let label = move || priority_label_of(priority.get());
    let pick = move |value: String| {
        let picked = priority_id_of(&value);
        if let Some(picked) = picked {
            on_change.run(picked);
        }
    };
    view! {
        <DropdownMenu>
            <DropdownMenuTrigger attr:aria-label=label class=CELL_TRIGGER>
                <Swap swap_key=priority_key class=swap_class>
                    <PriorityGlyph priority=priority />
                </Swap>
            </DropdownMenuTrigger>
            <DropdownMenuContent class="w-44">
                <DropdownMenuRadioGroup value=priority_key on_value_change=pick>
                    {priority_items()}
                </DropdownMenuRadioGroup>
            </DropdownMenuContent>
        </DropdownMenu>
    }
}

fn assignee_label_of(people: &[Person]) -> String {
    let names = people.iter().map(|person| person.name);
    let names: Vec<&str> = names.collect();
    let sentence = people_sentence_of(&names);
    format!("Assigned to {sentence}. Change assignees")
}

fn assignee_face_of(people: Vec<Person>) -> AnyView {
    if people.is_empty() {
        let icon_class = cn(&["text-muted-foreground size-4", HOVER_ONLY]);
        return view! { <UserRoundPlusIcon class=icon_class /> }.into_any();
    }
    view! { <PeopleStack people=people /> }.into_any()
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

/// The people cell: its faces open a menu to add or take off people.
#[component]
pub fn AssigneePicker(
    #[prop(into)] assignee_ids: Signal<Vec<&'static str>>,
    on_change: Callback<Vec<&'static str>>,
) -> impl IntoView {
    let assignees = Memo::new(move |_| assignee_ids.with(|ids| people_of(ids)));
    let label = move || assignees.with(|people| assignee_label_of(people));
    let toggle = Callback::new(move |(person_id, is_included): (&'static str, bool)| {
        let next = assignee_ids.with(|ids| toggled_ids(ids, person_id, is_included));
        on_change.run(next);
    });
    let trigger_class = cn(&[CELL_TRIGGER, "w-auto min-w-7 px-1"]);
    view! {
        <DropdownMenu>
            <DropdownMenuTrigger attr:aria-label=label class=trigger_class>
                {move || assignee_face_of(assignees.get())}
            </DropdownMenuTrigger>
            <DropdownMenuContent align=Align::End class="w-52">
                {person_items(assignee_ids, toggle)}
            </DropdownMenuContent>
        </DropdownMenu>
    }
}
