use std::rc::Rc;

use dioxus::prelude::*;
use ndekoui_dioxus::icons::{AtSignIcon, ChevronDownIcon, ChevronUpIcon, SearchIcon};
use ndekoui_dioxus::motion::{
    PresenceMode, PresenceMotion, PresenceRow, Transition, TravelGroup, use_presence_list,
    use_row_presence, use_travel, use_travel_group,
};
use ndekoui_dioxus::{cn, use_id, use_prefers_reduced_motion};

use crate::components::lib::recipes::CONTROL_RECIPE;
use crate::components::ui::badge::{Badge, BadgeVariant};
use crate::components::ui::chip::Chip;
use crate::components::ui::kbd::Kbd;
use crate::components::ui::selected_mark::SelectedMark;

use super::parts::modal_frame::{
    ModalDescription, ModalHeader, ModalPreview, ModalSize, ModalTitle,
};
use super::parts::motion::{SwapKind, chip_variants_of};
use super::parts::people::{PEOPLE, Person, Presence};
use super::parts::person_avatar::{AvatarSize, PendingAvatar, PersonAvatar};
use super::parts::swap::Swap;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
enum ResultKind {
    Member,
    Pending,
    Guest,
}

impl ResultKind {
    fn value(self) -> &'static str {
        match self {
            Self::Member => "member",
            Self::Pending => "pending",
            Self::Guest => "guest",
        }
    }

    fn label(self) -> &'static str {
        match self {
            Self::Member => "Members",
            Self::Pending => "Pending invitations",
            Self::Guest => "Guests",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct SearchResult {
    id: &'static str,
    kind: ResultKind,
    name: &'static str,
    email: &'static str,
    person: Option<Person>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct TextPart {
    text: String,
    is_match: bool,
}

const GROUP_ORDER: [ResultKind; 3] = [ResultKind::Member, ResultKind::Pending, ResultKind::Guest];

const GUESTS: [Person; 2] = [
    Person {
        id: "malia",
        name: "Malia Fonoti",
        email: "malia@fernwick.example",
        title: "Client, Fernwick Studio",
        presence: Presence::Offline,
    },
    Person {
        id: "andres",
        name: "Andrés Molina",
        email: "andres@fernwick.example",
        title: "Client, Fernwick Studio",
        presence: Presence::Online,
    },
];

const PENDING_EMAILS: [&str; 3] = [
    "noor.haddad@lattice.example",
    "kofi.mensah@lattice.example",
    "mariam.saleh@northfield.example",
];

const HIGHLIGHT_TRAVEL: Transition = Transition::spring(0.18, 0.0);

const FIRST_QUERY: &str = "ma";

const FIRST_PICK: &str = "priya";

const ROW: &str = "relative isolate flex h-10 cursor-pointer items-center gap-2.5 rounded-md px-2";

const TINT: &str = "bg-foreground/[0.05] absolute inset-0 -z-10 rounded-md";

const FIELD: &str = "flex h-9 cursor-text items-center gap-1.5 px-2";

const FIELD_FOCUS: &str =
    "focus-within:border-foreground/30 focus-within:ring-ring/25 focus-within:ring-[3px]";

const FIELD_INPUT: &str = "placeholder:text-muted-foreground/75 h-7 min-w-0 flex-1 bg-transparent text-base outline-none md:text-[13px]";

const LISTBOX: &str = "-mx-2 flex max-h-72 flex-col gap-3 overflow-y-auto px-2";

fn travel_of(should_reduce_motion: bool) -> Transition {
    if should_reduce_motion {
        return Transition::Instant;
    }
    HIGHLIGHT_TRAVEL
}

fn member_of(person: &Person, kind: ResultKind) -> SearchResult {
    SearchResult {
        id: person.id,
        kind,
        name: person.name,
        email: person.email,
        person: Some(*person),
    }
}

fn pending_of(email: &&'static str) -> SearchResult {
    let address = *email;
    SearchResult {
        id: address,
        kind: ResultKind::Pending,
        name: address,
        email: address,
        person: None,
    }
}

/// The members, the people invited, then the guests.
fn everyone() -> Vec<SearchResult> {
    let members = PEOPLE
        .iter()
        .map(|person| member_of(person, ResultKind::Member));
    let pending = PENDING_EMAILS.iter().map(pending_of);
    let guests = GUESTS
        .iter()
        .map(|person| member_of(person, ResultKind::Guest));
    let all = members.chain(pending).chain(guests);
    all.collect()
}

fn normalized_of(query: &str) -> String {
    let trimmed = query.trim();
    trimmed.to_lowercase()
}

fn matches_query(result: &SearchResult, query: &str) -> bool {
    let name = result.name.to_lowercase();
    let email = result.email.to_lowercase();
    let is_name_match = name.contains(query);
    let is_email_match = email.contains(query);
    is_name_match || is_email_match
}

fn results_of(query: &str) -> Vec<SearchResult> {
    let all = everyone();
    let matching = all
        .into_iter()
        .filter(|result| matches_query(result, query));
    matching.collect()
}

fn plain_part(text: &str) -> TextPart {
    TextPart {
        text: text.to_string(),
        is_match: false,
    }
}

/// `text` cut around the first place it holds `query`, whatever the case.
fn parts_of(text: &str, query: &str) -> Vec<TextPart> {
    let lowered = text.to_lowercase();
    let found = lowered.find(query);
    let has_query = !query.is_empty();
    let Some(start) = found.filter(|_| has_query) else {
        return vec![plain_part(text)];
    };
    let end = start + query.len();
    let pieces = (text.get(..start), text.get(start..end), text.get(end..));
    let (Some(before), Some(matched), Some(after)) = pieces else {
        return vec![plain_part(text)];
    };
    let matched_part = TextPart {
        text: matched.to_string(),
        is_match: true,
    };
    vec![plain_part(before), matched_part, plain_part(after)]
}

fn in_group(results: &[SearchResult], kind: ResultKind) -> Vec<SearchResult> {
    let in_group = results.iter().filter(|result| result.kind == kind);
    in_group.copied().collect()
}

fn has_kind(results: &[SearchResult], kind: ResultKind) -> bool {
    let mut kinds = results.iter().map(|result| result.kind);
    kinds.any(|result_kind| result_kind == kind)
}

/// The kinds that have results, in their order.
fn groups_of(results: &[SearchResult]) -> Vec<ResultKind> {
    let kinds = GROUP_ORDER.into_iter();
    let shown = kinds.filter(|kind| has_kind(results, *kind));
    shown.collect()
}

fn next_index_of(current: i64, step: i64, count: usize) -> usize {
    let count = count as i64;
    let moved = current + step;
    let wrapped = (moved + count) % count;
    wrapped as usize
}

fn result_by_id(results: &[SearchResult], id: Option<&str>) -> Option<SearchResult> {
    let id = id?;
    let mut candidates = results.iter();
    let found = candidates.find(|result| result.id == id);
    found.copied()
}

/// The active result, or the first one while none is.
fn shown_active_of(results: &[SearchResult], active_id: Option<&str>) -> Option<SearchResult> {
    let active = result_by_id(results, active_id);
    let first = results.first().copied();
    active.or(first)
}

fn picked_line_of(picked_id: Option<&str>) -> String {
    let all = everyone();
    let picked = result_by_id(&all, picked_id);
    let Some(picked) = picked else {
        return "Pick someone to mention in the comment".to_string();
    };
    format!("{} is mentioned in the comment", picked.name)
}

fn option_id_of(base_id: &str, result_id: &str) -> String {
    format!("{base_id}-{result_id}")
}

fn index_of(results: &[SearchResult], id: Option<&str>) -> i64 {
    let mut candidates = results.iter();
    let position = candidates.position(|result| Some(result.id) == id);
    position.map_or(-1, |index| index as i64)
}

/// `element.scrollIntoView({ block: 'nearest' })` on the element `id`
/// names.
fn scroll_nearest(id: &str) {
    let script = format!("document.getElementById({id:?})?.scrollIntoView({{ block: 'nearest' }})");
    document::eval(&script);
}

#[component]
fn Highlighted(text: &'static str, query: String) -> Element {
    let parts = parts_of(text, &query);
    rsx! {
        for part in parts {
            if part.is_match {
                mark { class: "bg-primary/15 text-foreground rounded-[3px]", "{part.text}" }
            } else {
                span { "{part.text}" }
            }
        }
    }
}

#[component]
fn ResultAvatar(result: SearchResult) -> Element {
    let Some(person) = result.person else {
        return rsx! {
            PendingAvatar { size: AvatarSize::Sm }
        };
    };
    rsx! {
        PersonAvatar { person, size: AvatarSize::Sm, presence: person.presence }
    }
}

/// The tint behind the active result; it travels to the next one.
#[component]
fn ActiveTint(travel: TravelGroup) -> Element {
    let should_reduce_motion = use_prefers_reduced_motion();
    let transition = travel_of(should_reduce_motion());
    let tint = use_travel(travel, transition);
    rsx! {
        span {
            "aria-hidden": "true",
            class: TINT,
            "data-ndekoui-travel": tint.mark(),
            onmounted: move |event| tint.on_mounted(event),
        }
    }
}

#[component]
fn ResultRow(
    result: SearchResult,
    option_id: String,
    query: String,
    is_active: bool,
    is_picked: bool,
    travel: TravelGroup,
    on_hover: EventHandler<&'static str>,
    on_pick: EventHandler<&'static str>,
) -> Element {
    let is_pending = result.kind == ResultKind::Pending;
    let is_guest = result.kind == ResultKind::Guest;
    let shows_email = !is_pending;
    let result_id = result.id;
    rsx! {
        li {
            id: "{option_id}",
            role: "option",
            aria_selected: is_active.to_string(),
            onpointermove: move |_| on_hover.call(result_id),
            onclick: move |_| on_pick.call(result_id),
            class: ROW,
            if is_active {
                ActiveTint { travel }
            }
            ResultAvatar { result }
            span { class: "flex min-w-0 flex-1 items-baseline gap-2",
                span { class: "truncate text-[13px] font-medium",
                    Highlighted { text: result.name, query: query.clone() }
                }
                if shows_email {
                    span { class: "text-muted-foreground truncate text-xs",
                        Highlighted { text: result.email, query: query.clone() }
                    }
                }
            }
            if is_guest {
                Badge {
                    variant: BadgeVariant::Secondary,
                    class: "text-muted-foreground font-normal",
                    "Guest"
                }
            }
            if is_picked {
                SelectedMark { label: "Mentioned" }
            }
        }
    }
}

#[component]
fn MentionToken(presence: PresenceRow, motion: PresenceMotion) -> Element {
    let presence = use_row_presence(presence, motion);
    rsx! {
        span {
            class: "flex",
            style: presence.style(),
            "data-ndekoui-pop": presence.pop_id(),
            "data-ndekoui-presence": presence.mark(),
            onmounted: move |event| presence.on_mounted(event),
            Chip {
                color: "var(--primary)",
                class: "h-6 gap-0.5 px-1.5 text-[13px]",
                AtSignIcon { class: "size-3.5" }
                "People"
            }
        }
    }
}

#[component]
fn SearchPeopleContent() -> Element {
    let mut query = use_signal(|| FIRST_QUERY.to_string());
    let mut has_token = use_signal(|| true);
    let mut active_id = use_signal(|| None::<&'static str>);
    let mut picked_id = use_signal(|| Some(FIRST_PICK));
    let mut input_ref = use_signal(|| None::<Rc<MountedData>>);
    let base_id = use_id();
    let listbox_id = use_id();
    let travel = use_travel_group();
    let should_reduce_motion = use_prefers_reduced_motion();
    let token_variants = chip_variants_of(should_reduce_motion());
    let typed_query = query();
    let normalized_query = normalized_of(&typed_query);
    let results = results_of(&normalized_query);
    let groups = groups_of(&results);
    let has_results = !results.is_empty();
    let token_shown = has_token();
    let shows_results = token_shown && has_results;
    let shows_no_match = token_shown && !has_results;
    let shown_active = shown_active_of(&results, active_id());
    let shown_active_id = shown_active.map(|result| result.id);
    let current_pick = picked_id();
    let picked_line = picked_line_of(current_pick);
    let active_option_id = shown_active_id.map(|active| option_id_of(&base_id, active));
    let no_match_line = format!("No one matches “{}”", typed_query.trim());
    let mut token_items = Vec::new();
    if token_shown {
        token_items.push("token");
    }
    let token = use_presence_list(
        &token_items,
        |key: &&'static str| *key,
        PresenceMode::PopLayout,
    );
    let token_rows = token.rows();
    let focus_input = move |_| {
        if let Some(element) = input_ref() {
            spawn(async move {
                let _ = element.set_focus(true).await;
            });
        }
    };
    let change_query = move |event: FormEvent| {
        let value = event.value();
        let types_the_token = !*has_token.peek() && value.starts_with('@');
        if types_the_token {
            has_token.set(true);
            query.set(value[1..].to_string());
            return;
        }
        query.set(value);
    };
    let moving_results = results.clone();
    let moving_base = base_id.clone();
    let mut move_active = move |step: i64| {
        if moving_results.is_empty() {
            return;
        }
        let current_index = index_of(&moving_results, shown_active_id);
        let next_index = next_index_of(current_index, step, moving_results.len());
        let next = moving_results[next_index];
        active_id.set(Some(next.id));
        let option_id = option_id_of(&moving_base, next.id);
        scroll_nearest(&option_id);
    };
    let handle_key_down = move |event: KeyboardEvent| {
        let key = event.key();
        if key == Key::ArrowDown {
            event.prevent_default();
            move_active(1);
            return;
        }
        if key == Key::ArrowUp {
            event.prevent_default();
            move_active(-1);
            return;
        }
        let is_enter = key == Key::Enter;
        let picks = shown_active.filter(|_| is_enter);
        if let Some(active) = picks {
            event.prevent_default();
            picked_id.set(Some(active.id));
            return;
        }
        let is_backspace = key == Key::Backspace;
        let is_query_empty = query.peek().is_empty();
        let removes_token = is_backspace && is_query_empty;
        if removes_token {
            has_token.set(false);
        }
    };
    let field_class = cn(&[CONTROL_RECIPE, FIELD, FIELD_FOCUS]);
    rsx! {
        ModalHeader {
            ModalTitle { "Mention someone" }
            ModalDescription { "Members, people invited and guests of the project" }
        }
        div { role: "presentation", onclick: focus_input, class: field_class,
            SearchIcon { class: "text-muted-foreground size-4 shrink-0" }
            for row in token_rows {
                MentionToken {
                    key: "{row.key}",
                    presence: row.presence,
                    motion: token_variants,
                }
            }
            input {
                onmounted: move |event| input_ref.set(Some(event.data())),
                role: "combobox",
                aria_label: "Search people",
                aria_expanded: shows_results.to_string(),
                aria_controls: "{listbox_id}",
                aria_activedescendant: active_option_id,
                autocomplete: "off",
                spellcheck: "false",
                value: "{typed_query}",
                placeholder: "Type @ to search people",
                oninput: change_query,
                onkeydown: handle_key_down,
                class: FIELD_INPUT,
            }
        }
        div {
            id: "{listbox_id}",
            role: "listbox",
            aria_label: "People",
            class: LISTBOX,
            if shows_results {
                for kind in groups {
                    div {
                        key: "{kind.value()}",
                        role: "group",
                        aria_labelledby: option_id_of(&base_id, kind.value()),
                        class: "flex flex-col gap-0.5",
                        div { class: "flex items-center gap-2 px-2 pb-1",
                            span {
                                id: option_id_of(&base_id, kind.value()),
                                class: "text-muted-foreground text-xs font-medium",
                                "{kind.label()}"
                            }
                            Kbd { "{in_group(&results, kind).len()}" }
                        }
                        ul { class: "flex flex-col",
                            for result in in_group(&results, kind) {
                                ResultRow {
                                    key: "{result.id}",
                                    result,
                                    option_id: option_id_of(&base_id, result.id),
                                    query: normalized_query.clone(),
                                    is_active: shown_active_id == Some(result.id),
                                    is_picked: current_pick == Some(result.id),
                                    travel,
                                    on_hover: move |result_id: &'static str| active_id.set(Some(result_id)),
                                    on_pick: move |result_id: &'static str| picked_id.set(Some(result_id)),
                                }
                            }
                        }
                    }
                }
            }
            if shows_no_match {
                div { class: "flex flex-col items-center gap-1 py-8 text-center",
                    p { class: "text-sm font-medium", "{no_match_line}" }
                    p { class: "text-muted-foreground text-[13px]",
                        "Search by name or e-mail address"
                    }
                }
            }
            if !token_shown {
                p { class: "text-muted-foreground py-8 text-center text-[13px]",
                    "Type @ to search the people of the project"
                }
            }
        }
        div { class: "text-muted-foreground flex flex-wrap items-center gap-x-4 gap-y-2 text-xs",
            span { class: "flex items-center gap-1.5",
                Kbd {
                    ChevronUpIcon {}
                    span { class: "sr-only", "Up arrow" }
                }
                Kbd {
                    ChevronDownIcon {}
                    span { class: "sr-only", "Down arrow" }
                }
                "to move"
            }
            span { class: "flex items-center gap-1.5",
                Kbd { "Enter" }
                "to pick"
            }
            span { class: "ml-auto min-w-0",
                Swap { swap_key: picked_line.clone(), kind: SwapKind::Label, "{picked_line}" }
            }
        }
    }
}

fn search_people(_: ()) -> Element {
    rsx! {
        SearchPeopleContent {}
    }
}

/// A mention search: results grouped by kind with the typed text marked, a
/// highlight that travels with the arrow keys, and the pick named below.
#[component]
pub fn Modal11() -> Element {
    rsx! {
        ModalPreview {
            trigger_label: "Open mention search",
            size: ModalSize::Md,
            content: search_people,
        }
    }
}
