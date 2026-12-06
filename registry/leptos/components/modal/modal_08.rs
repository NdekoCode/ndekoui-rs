use std::borrow::Cow;

use leptos::prelude::*;
use ndekoui_leptos::icons::{CircleCheckIcon, SearchIcon, UserRoundPlusIcon, XIcon};
use ndekoui_leptos::motion::{
    CubicBezier, PresenceMode, PresenceMotion, PresenceRow, Transition, use_layout_slide,
    use_presence_list, use_row_presence,
};
use ndekoui_leptos::use_prefers_reduced_motion;

use crate::components::core::motion_number::MotionNumber;
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::checkbox::Checkbox;
use crate::components::ui::input::Input;

use super::parts::action_button::{ActionButton, ActionLabels, ActionState, use_timed_action};
use super::parts::modal_frame::{
    ModalCloseButton, ModalDescription, ModalFooter, ModalHeader, ModalPreview, ModalSize,
    ModalTitle,
};
use super::parts::motion::{SwapKind, chip_variants_of, row_variants_of};
use super::parts::people::{PEOPLE, Person, Presence, TEAM_NAME, WORKSPACE_NAME, first_name_of};
use super::parts::person_avatar::{AvatarSize, PersonAvatar};
use super::parts::swap::Swap;

const TEAM_SIZE: usize = 5;

const STACK_LIMIT: usize = 4;

/// motion's transition for a `layout` change when the element names none.
const STACK_SLIDE: Transition = Transition::tween(0.45, CubicBezier::new(0.4, 0.0, 0.1, 1.0));

const OUTSIDE_THE_TEAM: [Person; 3] = [
    Person {
        id: "nia",
        name: "Nia Adeyemi",
        email: "nia@lattice.example",
        title: "Sales engineer",
        presence: Presence::Online,
    },
    Person {
        id: "ravi",
        name: "Ravi Menon",
        email: "ravi@lattice.example",
        title: "Security engineer",
        presence: Presence::Tracking,
    },
    Person {
        id: "elif",
        name: "Elif Demir",
        email: "elif@lattice.example",
        title: "Finance lead",
        presence: Presence::Away,
    },
];

const FIRST_PICKS: [&str; 2] = ["zola", "theo"];

const CHIP: &str = "ring-popover flex rounded-full ring-2";

const OVERFLOW_CHIP: &str = "keycap-3d ring-popover text-muted-foreground flex size-6 items-center justify-center rounded-full text-[10px] font-medium ring-2";

const ROW_LABEL: &str = "hover:bg-foreground/[0.03] has-data-checked:bg-primary/[0.05] flex cursor-pointer items-center gap-3 rounded-lg px-2 py-2 transition-colors duration-150";

const SEARCH_GLYPH: &str =
    "text-muted-foreground pointer-events-none absolute top-1/2 left-2.5 size-4 -translate-y-1/2";

const NOTE: &str = "text-muted-foreground flex min-w-0 items-center gap-1.5 text-xs sm:mr-auto";

/// The people of the workspace outside the team, then the ones outside it.
fn directory_people() -> Vec<Person> {
    let in_workspace = PEOPLE[TEAM_SIZE..].iter();
    let everyone = in_workspace.chain(OUTSIDE_THE_TEAM.iter());
    everyone.copied().collect()
}

fn normalized_of(query: &str) -> String {
    let trimmed = query.trim();
    trimmed.to_lowercase()
}

fn matches_query(person: &Person, query: &str) -> bool {
    let searchable = format!("{} {}", person.name, person.title);
    let lowered = searchable.to_lowercase();
    lowered.contains(query)
}

fn match_count_of(people: &[Person], query: &str) -> usize {
    let matches = people.iter().filter(|person| matches_query(person, query));
    matches.count()
}

fn picked_of(people: &[Person], picked_ids: &[&str]) -> Vec<Person> {
    let picked = people
        .iter()
        .filter(|person| picked_ids.contains(&person.id));
    picked.copied().collect()
}

fn shown_of(picked: &[Person]) -> Vec<Person> {
    let shown_count = picked.len().min(STACK_LIMIT);
    picked[..shown_count].to_vec()
}

fn hidden_count_of(picked: &[Person]) -> usize {
    picked.len().saturating_sub(STACK_LIMIT)
}

fn add_label_of(count: usize) -> Cow<'static, str> {
    if count == 0 {
        return Cow::Borrowed("Add members");
    }
    if count == 1 {
        return Cow::Borrowed("Add 1 member");
    }
    Cow::Owned(format!("Add {count} members"))
}

fn labels_of(count: usize) -> ActionLabels {
    ActionLabels {
        idle: add_label_of(count),
        working: Cow::Borrowed("Adding"),
        done: Cow::Borrowed("Added"),
    }
}

fn names_sentence_of(people: &[Person]) -> String {
    let first_names = people.iter().map(first_name_of);
    let names: Vec<&str> = first_names.collect();
    let Some((last, others)) = names.split_last() else {
        return String::new();
    };
    if others.is_empty() {
        return last.to_string();
    }
    let others_text = others.join(", ");
    format!("{others_text} and {last}")
}

fn availability_of(count: usize) -> String {
    if count == 0 {
        return format!("Everyone in {WORKSPACE_NAME} is in {TEAM_NAME}");
    }
    if count == 1 {
        return format!("1 person in {WORKSPACE_NAME} is not in {TEAM_NAME}");
    }
    format!("{count} people in {WORKSPACE_NAME} are not in {TEAM_NAME}")
}

fn note_of(joined: &[Person], available_count: usize) -> String {
    if joined.is_empty() {
        return availability_of(available_count);
    }
    let names = names_sentence_of(joined);
    format!("{names} joined {TEAM_NAME}")
}

fn toggle_id(ids: &mut Vec<&'static str>, person_id: &'static str) {
    let is_picked = ids.contains(&person_id);
    if is_picked {
        ids.retain(|id| *id != person_id);
        return;
    }
    ids.push(person_id);
}

fn count_value_of(count: usize) -> f64 {
    count as f64
}

#[component]
fn StackChip(
    person: Person,
    presence: PresenceRow,
    motion: Signal<PresenceMotion>,
) -> impl IntoView {
    let presence = use_row_presence(presence, motion);
    view! {
        <span class=CHIP style=move || presence.style() node_ref=presence.node()>
            <PersonAvatar person=person size=AvatarSize::Sm />
        </span>
    }
}

#[component]
fn PickedStack(#[prop(into)] picked: Signal<Vec<Person>>, on_clear: Callback<()>) -> impl IntoView {
    let should_reduce_motion = use_prefers_reduced_motion();
    let variants = Signal::derive(move || chip_variants_of(should_reduce_motion.get()));
    let shown = Memo::new(move |_| picked.with(|people| shown_of(people)));
    let drawn = RwSignal::new(shown.get_untracked());
    let slide = use_layout_slide();
    // Effects run after mount, and never on the server. The chips slide to
    // their new places, measured before the page shows the new ones.
    Effect::new(move |_| {
        let next = shown.get();
        let is_drawn = drawn.with_untracked(|people| *people == next);
        if is_drawn {
            return;
        }
        let reduce = should_reduce_motion.get_untracked();
        slide.slide_on_change(STACK_SLIDE, reduce);
        drawn.set(next);
    });
    let chips = use_presence_list(drawn, |person: &Person| person.id, PresenceMode::PopLayout);
    let hidden_count = Signal::derive(move || picked.with(|people| hidden_count_of(people)));
    let has_hidden = move || hidden_count.get() > 0;
    let hidden_value = Signal::derive(move || count_value_of(hidden_count.get()));
    let picked_value = Signal::derive(move || picked.with(|people| count_value_of(people.len())));
    let has_picked = Signal::derive(move || picked.with(|people| !people.is_empty()));
    let line_key = Signal::derive(move || has_picked.get().to_string());
    let clear = move |_| on_clear.run(());
    view! {
        <div class="flex h-8 items-center gap-2.5">
            <div class="relative flex items-center -space-x-1.5" node_ref=slide.node()>
                <For each=move || chips.rows() key=|row| row.key let:row>
                    <StackChip person=row.item presence=row.presence motion=variants />
                </For>
                <Show when=has_hidden>
                    <span class=OVERFLOW_CHIP>"+" <MotionNumber value=hidden_value /></span>
                </Show>
            </div>
            <Swap swap_key=line_key kind=SwapKind::Label class="text-xs">
                <Show
                    when=move || has_picked.get()
                    fallback=|| view! { <span class="text-muted-foreground">"Pick the people to add"</span> }
                >
                    <span class="text-foreground flex items-center gap-1 font-medium">
                        <MotionNumber value=picked_value />
                        "picked"
                    </span>
                </Show>
            </Swap>
            <Show when=move || has_picked.get()>
                <Button
                    variant=ButtonVariant::Ghost
                    size=ButtonSize::Sm
                    on_click=clear
                    class="text-muted-foreground ml-auto"
                >
                    "Clear"
                </Button>
            </Show>
        </div>
    }
}

#[component]
fn DirectoryRow(
    person: Person,
    presence: PresenceRow,
    motion: Signal<PresenceMotion>,
    picked_ids: RwSignal<Vec<&'static str>>,
    query: Memo<String>,
    #[prop(into)] is_disabled: Signal<bool>,
    on_toggle: Callback<&'static str>,
) -> impl IntoView {
    let presence = use_row_presence(presence, motion);
    let person_id = person.id;
    let is_picked = Signal::derive(move || picked_ids.with(|ids| ids.contains(&person_id)));
    let is_hidden = move || {
        let is_match = query.with(|normalized| matches_query(&person, normalized));
        !is_match
    };
    let toggle = move |_| on_toggle.run(person_id);
    view! {
        <li hidden=is_hidden style=move || presence.style() node_ref=presence.node()>
            <label class=ROW_LABEL>
                <Checkbox checked=is_picked disabled=is_disabled on_checked_change=toggle />
                <PersonAvatar person=person presence=person.presence />
                <span class="flex min-w-0 flex-1 flex-col">
                    <span class="truncate text-[13px] font-medium">{person.name}</span>
                    <span class="text-muted-foreground truncate text-xs">{person.title}</span>
                </span>
            </label>
        </li>
    }
}

#[component]
fn NoMatch(#[prop(into)] query: Signal<String>, on_clear: Callback<()>) -> impl IntoView {
    let title = move || format!("No one in {WORKSPACE_NAME} matches “{}”", query.get());
    let clear = move |_| on_clear.run(());
    view! {
        <div class="flex flex-col items-center gap-3 py-8 text-center">
            <div class="flex flex-col gap-1">
                <p class="text-sm font-medium">{title}</p>
                <p class="text-muted-foreground text-[13px]">
                    "Search by first name, last name or job title"
                </p>
            </div>
            <Button variant=ButtonVariant::Outline size=ButtonSize::Sm on_click=clear>
                <XIcon />
                "Clear search"
            </Button>
        </div>
    }
}

#[component]
fn EveryoneIn() -> impl IntoView {
    let title = format!("Everyone in {WORKSPACE_NAME} is in {TEAM_NAME}");
    view! {
        <div class="flex flex-col items-center gap-1 py-8 text-center">
            <p class="text-sm font-medium">{title}</p>
            <p class="text-muted-foreground text-[13px]">
                "Invite people by e-mail to grow the team"
            </p>
        </div>
    }
}

#[component]
fn AddMembersContent() -> impl IntoView {
    let directory = RwSignal::new(directory_people());
    let picked_ids = RwSignal::new(FIRST_PICKS.to_vec());
    let joined = RwSignal::new(Vec::<Person>::new());
    let query = RwSignal::new(String::new());
    let adding = use_timed_action();
    let should_reduce_motion = use_prefers_reduced_motion();
    let row_variants = Signal::derive(move || row_variants_of(should_reduce_motion.get()));
    let state = adding.state();
    let normalized_query = Memo::new(move |_| query.with(|typed| normalized_of(typed)));
    let has_no_match = move || {
        let has_query = normalized_query.with(|normalized| !normalized.is_empty());
        let match_count = normalized_query
            .with(|normalized| directory.with(|people| match_count_of(people, normalized)));
        has_query && match_count == 0
    };
    let is_directory_empty = move || directory.with(Vec::is_empty);
    let picked = Memo::new(move |_| {
        let people = directory.get();
        picked_ids.with(|ids| picked_of(&people, ids))
    });
    let is_add_disabled = Signal::derive(move || {
        let is_idle = state.get() == ActionState::Idle;
        let has_picked = picked.with(|people| !people.is_empty());
        is_idle && !has_picked
    });
    let is_busy = Signal::derive(move || adding.is_busy());
    let has_joined = move || joined.with(|people| !people.is_empty());
    let note = Signal::derive(move || {
        let available_count = directory.with(Vec::len);
        joined.with(|people| note_of(people, available_count))
    });
    let labels = Signal::derive(move || picked.with(|people| labels_of(people.len())));
    let trimmed_query = Signal::derive(move || query.with(|typed| typed.trim().to_string()));
    let rows = use_presence_list(directory, |person: &Person| person.id, PresenceMode::Sync);
    let value = Signal::derive(move || query.get());
    let change_query = move |next_query: String| query.set(next_query);
    let clear_query = Callback::new(move |()| query.set(String::new()));
    let clear_picks = Callback::new(move |()| picked_ids.set(Vec::new()));
    let toggle_person = Callback::new(move |person_id: &'static str| {
        picked_ids.update(|ids| toggle_id(ids, person_id));
    });
    let add_picked = move |_| {
        let ids = picked_ids.get_untracked();
        let picked_people = picked.get_untracked();
        adding.run(move || {
            directory.update(|people| people.retain(|person| !ids.contains(&person.id)));
            joined.set(picked_people);
            picked_ids.set(Vec::new());
        });
    };
    let title = format!("Add members to {TEAM_NAME}");
    let description =
        format!("People already in {WORKSPACE_NAME} join the team at once, without an e-mail");
    let search_label = format!("Search people in {WORKSPACE_NAME}");
    let list_label = format!("People in {WORKSPACE_NAME} outside {TEAM_NAME}");
    view! {
        <ModalHeader>
            <ModalTitle>{title}</ModalTitle>
            <ModalDescription>{description}</ModalDescription>
        </ModalHeader>
        <div class="relative">
            <SearchIcon class=SEARCH_GLYPH />
            <Input
                attr:r#type="search"
                value=value
                attr:placeholder="Search by name or job title"
                attr:aria-label=search_label
                on_value_change=change_query
                class="pl-8"
            />
        </div>
        <PickedStack picked=picked on_clear=clear_picks />
        <Show when=has_no_match>
            <NoMatch query=trimmed_query on_clear=clear_query />
        </Show>
        <Show when=is_directory_empty>
            <EveryoneIn />
        </Show>
        <ul aria-label=list_label class="-mx-2 -mt-2 flex max-h-64 flex-col overflow-y-auto">
            <For each=move || rows.rows() key=|row| row.key let:row>
                <DirectoryRow
                    person=row.item
                    presence=row.presence
                    motion=row_variants
                    picked_ids=picked_ids
                    query=normalized_query
                    is_disabled=is_busy
                    on_toggle=toggle_person
                />
            </For>
        </ul>
        <ModalFooter>
            <p class=NOTE>
                <Show when=has_joined>
                    <CircleCheckIcon class="text-success-foreground size-3.5 shrink-0" />
                </Show>
                <Swap swap_key=note kind=SwapKind::Label class="min-w-0">
                    <span class="truncate">{move || note.get()}</span>
                </Swap>
            </p>
            <ModalCloseButton variant=ButtonVariant::Ghost>"Done"</ModalCloseButton>
            <ActionButton
                state=state
                labels=labels
                idle_icon=|| view! { <UserRoundPlusIcon /> }
                disabled=is_add_disabled
                on_click=add_picked
            />
        </ModalFooter>
    }
}

/// Adding workspace people to a team: a search, a stack of the people
/// picked, and the list, whose added people collapse out.
#[component]
pub fn Modal08() -> impl IntoView {
    view! {
        <ModalPreview trigger_label="Open add members" size=ModalSize::Md>
            <AddMembersContent />
        </ModalPreview>
    }
}
