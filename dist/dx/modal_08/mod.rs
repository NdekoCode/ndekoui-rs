use std::borrow::Cow;

use dioxus::prelude::*;
use ndekoui_dioxus::icons::{CircleCheckIcon, SearchIcon, UserRoundPlusIcon, XIcon};
use ndekoui_dioxus::motion::{
    CubicBezier, PresenceMode, PresenceMotion, PresenceRow, Transition, use_layout_slide,
    use_presence_list, use_row_presence,
};
use ndekoui_dioxus::use_prefers_reduced_motion;

use crate::components::motion_number::MotionNumber;
use crate::components::button::{Button, ButtonSize, ButtonVariant};
use crate::components::checkbox::Checkbox;
use crate::components::input::Input;

use self::parts::action_button::{ActionButton, ActionLabels, ActionState, use_timed_action};
use self::parts::modal_frame::{
    ModalCloseButton, ModalDescription, ModalFooter, ModalHeader, ModalPreview, ModalSize,
    ModalTitle,
};
use self::parts::motion::{SwapKind, chip_variants_of, row_variants_of};
use self::parts::people::{PEOPLE, Person, Presence, TEAM_NAME, WORKSPACE_NAME, first_name_of};
use self::parts::person_avatar::{AvatarSize, PersonAvatar};
use self::parts::swap::Swap;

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

/// The chips the stack shows, as one text, so a change of it slides them.
fn layout_of(shown: &[Person]) -> String {
    let shown_ids = shown.iter().map(|person| person.id);
    let ids: Vec<&str> = shown_ids.collect();
    ids.join(" ")
}

#[component]
fn StackChip(person: Person, presence: PresenceRow, motion: PresenceMotion) -> Element {
    let presence = use_row_presence(presence, motion);
    rsx! {
        span {
            class: CHIP,
            style: presence.style(),
            "data-ndekoui-pop": presence.pop_id(),
            "data-ndekoui-presence": presence.mark(),
            onmounted: move |event| presence.on_mounted(event),
            PersonAvatar { person, size: AvatarSize::Sm }
        }
    }
}

#[component]
fn PickedStack(picked: Vec<Person>, on_clear: EventHandler<()>) -> Element {
    let should_reduce_motion = use_prefers_reduced_motion();
    let reduces_motion = should_reduce_motion();
    let variants = chip_variants_of(reduces_motion);
    let shown = shown_of(&picked);
    let slide = use_layout_slide();
    let layout = layout_of(&shown);
    // Before the list pops its leaving chips, so the slide reads where the
    // others stood.
    slide.follow(&layout, &STACK_SLIDE, reduces_motion);
    let chips = use_presence_list(&shown, |person: &Person| person.id, PresenceMode::PopLayout);
    let chip_rows = chips.rows();
    let hidden_count = hidden_count_of(&picked);
    let has_hidden = hidden_count > 0;
    let has_picked = !picked.is_empty();
    let line_key = has_picked.to_string();
    let hidden_value = count_value_of(hidden_count);
    let picked_value = count_value_of(picked.len());
    rsx! {
        div { class: "flex h-8 items-center gap-2.5",
            div {
                class: "relative flex items-center -space-x-1.5",
                "data-ndekoui-slide": slide.mark(),
                onmounted: move |event| slide.on_mounted(event),
                for row in chip_rows {
                    StackChip {
                        key: "{row.key}",
                        person: row.item,
                        presence: row.presence,
                        motion: variants,
                    }
                }
                if has_hidden {
                    span { class: OVERFLOW_CHIP,
                        "+"
                        MotionNumber { value: hidden_value }
                    }
                }
            }
            Swap { swap_key: line_key, kind: SwapKind::Label, class: "text-xs",
                if has_picked {
                    span { class: "text-foreground flex items-center gap-1 font-medium",
                        MotionNumber { value: picked_value }
                        "picked"
                    }
                }
                if !has_picked {
                    span { class: "text-muted-foreground", "Pick the people to add" }
                }
            }
            if has_picked {
                Button {
                    variant: ButtonVariant::Ghost,
                    size: ButtonSize::Sm,
                    onclick: move |_| on_clear.call(()),
                    class: "text-muted-foreground ml-auto",
                    "Clear"
                }
            }
        }
    }
}

#[component]
fn DirectoryRow(
    person: Person,
    presence: PresenceRow,
    motion: PresenceMotion,
    is_picked: bool,
    is_hidden: bool,
    is_disabled: bool,
    on_toggle: EventHandler<&'static str>,
) -> Element {
    let presence = use_row_presence(presence, motion);
    let person_id = person.id;
    rsx! {
        li {
            hidden: is_hidden,
            style: presence.style(),
            "data-ndekoui-presence": presence.mark(),
            onmounted: move |event| presence.on_mounted(event),
            label { class: ROW_LABEL,
                Checkbox {
                    checked: is_picked,
                    disabled: is_disabled,
                    on_checked_change: move |_| on_toggle.call(person_id),
                }
                PersonAvatar { person, presence: person.presence }
                span { class: "flex min-w-0 flex-1 flex-col",
                    span { class: "truncate text-[13px] font-medium", "{person.name}" }
                    span { class: "text-muted-foreground truncate text-xs", "{person.title}" }
                }
            }
        }
    }
}

#[component]
fn NoMatch(query: String, on_clear: EventHandler<()>) -> Element {
    let title = format!("No one in {WORKSPACE_NAME} matches “{query}”");
    rsx! {
        div { class: "flex flex-col items-center gap-3 py-8 text-center",
            div { class: "flex flex-col gap-1",
                p { class: "text-sm font-medium", "{title}" }
                p { class: "text-muted-foreground text-[13px]",
                    "Search by first name, last name or job title"
                }
            }
            Button {
                variant: ButtonVariant::Outline,
                size: ButtonSize::Sm,
                onclick: move |_| on_clear.call(()),
                XIcon {}
                "Clear search"
            }
        }
    }
}

#[component]
fn EveryoneIn() -> Element {
    let title = format!("Everyone in {WORKSPACE_NAME} is in {TEAM_NAME}");
    rsx! {
        div { class: "flex flex-col items-center gap-1 py-8 text-center",
            p { class: "text-sm font-medium", "{title}" }
            p { class: "text-muted-foreground text-[13px]",
                "Invite people by e-mail to grow the team"
            }
        }
    }
}

#[component]
fn AddMembersContent() -> Element {
    let mut directory = use_signal(directory_people);
    let mut picked_ids = use_signal(|| FIRST_PICKS.to_vec());
    let mut joined = use_signal(Vec::<Person>::new);
    let mut query = use_signal(String::new);
    let adding = use_timed_action();
    let should_reduce_motion = use_prefers_reduced_motion();
    let row_variants = row_variants_of(should_reduce_motion());
    let state = adding.state();
    let is_busy = adding.is_busy();
    let normalized_query = normalized_of(&query.read());
    let has_query = !normalized_query.is_empty();
    let people = directory();
    let match_count = match_count_of(&people, &normalized_query);
    let has_no_match = has_query && match_count == 0;
    let is_directory_empty = people.is_empty();
    let current_ids = picked_ids();
    let picked = picked_of(&people, &current_ids);
    let has_picked = !picked.is_empty();
    let is_idle = state == ActionState::Idle;
    let is_add_disabled = is_idle && !has_picked;
    let joined_people = joined();
    let has_joined = !joined_people.is_empty();
    let note = note_of(&joined_people, people.len());
    let labels = labels_of(picked.len());
    let typed_query = query();
    let trimmed_query = typed_query.trim().to_string();
    let rows = use_presence_list(&people, |person: &Person| person.id, PresenceMode::Sync);
    let directory_rows = rows.rows();
    let change_query = move |next_query: String| query.set(next_query);
    let clear_query = move |()| query.set(String::new());
    let clear_picks = move |()| picked_ids.set(Vec::new());
    let toggle_person = move |person_id: &'static str| {
        let mut ids = picked_ids.write();
        toggle_id(&mut ids, person_id);
    };
    let picked_people = picked.clone();
    let add_picked = move |_| {
        let ids = picked_ids.peek().clone();
        let added = picked_people.clone();
        adding.run(move || {
            directory.write().retain(|person| !ids.contains(&person.id));
            joined.set(added);
            picked_ids.set(Vec::new());
        });
    };
    let title = format!("Add members to {TEAM_NAME}");
    let description =
        format!("People already in {WORKSPACE_NAME} join the team at once, without an e-mail");
    let search_label = format!("Search people in {WORKSPACE_NAME}");
    let list_label = format!("People in {WORKSPACE_NAME} outside {TEAM_NAME}");
    rsx! {
        ModalHeader {
            ModalTitle { "{title}" }
            ModalDescription { "{description}" }
        }
        div { class: "relative",
            SearchIcon { class: SEARCH_GLYPH }
            Input {
                r#type: "search",
                value: "{query}",
                placeholder: "Search by name or job title",
                aria_label: search_label,
                on_value_change: change_query,
                class: "pl-8",
            }
        }
        PickedStack { picked, on_clear: clear_picks }
        if has_no_match {
            NoMatch { query: trimmed_query, on_clear: clear_query }
        }
        if is_directory_empty {
            EveryoneIn {}
        }
        ul {
            aria_label: list_label,
            class: "-mx-2 -mt-2 flex max-h-64 flex-col overflow-y-auto",
            for row in directory_rows {
                DirectoryRow {
                    key: "{row.key}",
                    person: row.item,
                    presence: row.presence,
                    motion: row_variants,
                    is_picked: current_ids.contains(&row.key),
                    is_hidden: !matches_query(&row.item, &normalized_query),
                    is_disabled: is_busy,
                    on_toggle: toggle_person,
                }
            }
        }
        ModalFooter {
            p { class: NOTE,
                if has_joined {
                    CircleCheckIcon { class: "text-success-foreground size-3.5 shrink-0" }
                }
                Swap {
                    swap_key: note.clone(),
                    kind: SwapKind::Label,
                    class: "min-w-0",
                    span { class: "truncate", "{note}" }
                }
            }
            ModalCloseButton { variant: ButtonVariant::Ghost, "Done" }
            ActionButton {
                state,
                labels,
                idle_icon: rsx! {
                    UserRoundPlusIcon {}
                },
                disabled: is_add_disabled,
                onclick: add_picked,
            }
        }
    }
}

fn add_members(_: ()) -> Element {
    rsx! {
        AddMembersContent {}
    }
}

/// Adding workspace people to a team: a search, a stack of the people
/// picked, and the list, whose added people collapse out.
#[component]
pub fn Modal08() -> Element {
    rsx! {
        ModalPreview {
            trigger_label: "Open add members",
            size: ModalSize::Md,
            content: add_members,
        }
    }
}

/// The parts this component shares with others of its category.
pub mod parts;
