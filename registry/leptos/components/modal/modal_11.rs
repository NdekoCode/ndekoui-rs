use leptos::ev;
use leptos::html;
use leptos::prelude::*;
use leptos::wasm_bindgen::JsCast;
use leptos::web_sys::js_sys::{Function, Object, Reflect};
use ndekoui_leptos::icons::{AtSignIcon, ChevronDownIcon, ChevronUpIcon, SearchIcon};
use ndekoui_leptos::motion::{
    PresenceMode, PresenceMotion, PresenceRow, Transition, TravelGroup, use_presence_list,
    use_row_presence, use_travel, use_travel_group,
};
use ndekoui_leptos::{cn, use_id, use_prefers_reduced_motion};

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
    let Some(element) = document().get_element_by_id(id) else {
        return;
    };
    let options = Object::new();
    let _ = Reflect::set(&options, &"block".into(), &"nearest".into());
    let method = Reflect::get(&element, &"scrollIntoView".into());
    let Ok(method) = method else {
        return;
    };
    let Ok(scroll) = method.dyn_into::<Function>() else {
        return;
    };
    let _ = scroll.call1(&element, &options);
}

fn part_view_of(part: TextPart) -> AnyView {
    if part.is_match {
        return view! { <mark class="bg-primary/15 text-foreground rounded-[3px]">{part.text}</mark> }
            .into_any();
    }
    // An empty text would be written as a space.
    if part.text.is_empty() {
        return view! { <span></span> }.into_any();
    }
    view! { <span>{part.text}</span> }.into_any()
}

#[component]
fn Highlighted(text: &'static str, query: Memo<String>) -> impl IntoView {
    move || {
        let parts = query.with(|typed| parts_of(text, typed));
        let views = parts.into_iter().map(part_view_of);
        views.collect_view()
    }
}

#[component]
fn ResultAvatar(result: SearchResult) -> impl IntoView {
    let Some(person) = result.person else {
        return view! { <PendingAvatar size=AvatarSize::Sm /> }.into_any();
    };
    view! { <PersonAvatar person=person size=AvatarSize::Sm presence=person.presence /> }.into_any()
}

/// The tint behind the active result; it travels to the next one.
#[component]
fn ActiveTint(travel: TravelGroup) -> impl IntoView {
    let should_reduce_motion = use_prefers_reduced_motion();
    let transition = Signal::derive(move || travel_of(should_reduce_motion.get()));
    let tint = use_travel(travel, transition);
    view! { <span node_ref=tint.node() aria-hidden="true" class=TINT></span> }
}

#[component]
fn ResultRow(
    result: SearchResult,
    option_id: String,
    query: Memo<String>,
    #[prop(into)] is_active: Signal<bool>,
    #[prop(into)] is_picked: Signal<bool>,
    travel: TravelGroup,
    on_hover: Callback<&'static str>,
    on_pick: Callback<&'static str>,
) -> impl IntoView {
    let is_pending = result.kind == ResultKind::Pending;
    let is_guest = result.kind == ResultKind::Guest;
    let shows_email = !is_pending;
    let result_id = result.id;
    let hover = move |_| on_hover.run(result_id);
    let pick = move |_| on_pick.run(result_id);
    let selected = move || is_active.get().to_string();
    let email = shows_email.then(|| {
        view! {
            <span class="text-muted-foreground truncate text-xs">
                <Highlighted text=result.email query=query />
            </span>
        }
    });
    let guest_badge = is_guest.then(|| {
        view! {
            <Badge variant=BadgeVariant::Secondary class="text-muted-foreground font-normal">
                "Guest"
            </Badge>
        }
    });
    view! {
        <li
            id=option_id
            role="option"
            aria-selected=selected
            on:pointermove=hover
            on:click=pick
            class=ROW
        >
            <Show when=move || is_active.get()>
                <ActiveTint travel=travel />
            </Show>
            <ResultAvatar result=result />
            <span class="flex min-w-0 flex-1 items-baseline gap-2">
                <span class="truncate text-[13px] font-medium">
                    <Highlighted text=result.name query=query />
                </span>
                {email}
            </span>
            {guest_badge}
            <Show when=move || is_picked.get()>
                <SelectedMark label="Mentioned" />
            </Show>
        </li>
    }
}

#[component]
fn MentionToken(presence: PresenceRow, motion: Signal<PresenceMotion>) -> impl IntoView {
    let presence = use_row_presence(presence, motion);
    view! {
        <span class="flex" style=move || presence.style() node_ref=presence.node()>
            <Chip color="var(--primary)" class="h-6 gap-0.5 px-1.5 text-[13px]">
                <AtSignIcon class="size-3.5" />
                "People"
            </Chip>
        </span>
    }
}

/// Everything a group of results needs from the search.
#[derive(Clone, Copy)]
struct GroupContext {
    base_id: StoredValue<String>,
    results: Memo<Vec<SearchResult>>,
    query: Memo<String>,
    shown_active_id: Signal<Option<&'static str>>,
    picked_id: RwSignal<Option<&'static str>>,
    travel: TravelGroup,
    on_hover: Callback<&'static str>,
    on_pick: Callback<&'static str>,
}

fn result_row_of(result: SearchResult, context: GroupContext) -> impl IntoView {
    let result_id = result.id;
    let option_id = context
        .base_id
        .with_value(|base_id| option_id_of(base_id, result_id));
    let shown_active_id = context.shown_active_id;
    let picked_id = context.picked_id;
    let is_active = Signal::derive(move || shown_active_id.get() == Some(result_id));
    let is_picked = Signal::derive(move || picked_id.get() == Some(result_id));
    view! {
        <ResultRow
            result=result
            option_id=option_id
            query=context.query
            is_active=is_active
            is_picked=is_picked
            travel=context.travel
            on_hover=context.on_hover
            on_pick=context.on_pick
        />
    }
}

fn group_of(kind: ResultKind, context: GroupContext) -> impl IntoView {
    let results = context.results;
    let group_results = Memo::new(move |_| results.with(|all| in_group(all, kind)));
    let heading_id = context
        .base_id
        .with_value(|base_id| option_id_of(base_id, kind.value()));
    let labelled_by = heading_id.clone();
    let count = move || group_results.with(Vec::len);
    view! {
        <div role="group" aria-labelledby=labelled_by class="flex flex-col gap-0.5">
            <div class="flex items-center gap-2 px-2 pb-1">
                <span id=heading_id class="text-muted-foreground text-xs font-medium">
                    {kind.label()}
                </span>
                <Kbd>{count}</Kbd>
            </div>
            <ul class="flex flex-col">
                <For each=move || group_results.get() key=|result| result.id let:result>
                    {result_row_of(result, context)}
                </For>
            </ul>
        </div>
    }
}

#[component]
fn SearchPeopleContent() -> impl IntoView {
    let query = RwSignal::new(FIRST_QUERY.to_string());
    let has_token = RwSignal::new(true);
    let active_id = RwSignal::new(None::<&'static str>);
    let picked_id = RwSignal::new(Some(FIRST_PICK));
    let input_ref = NodeRef::<html::Input>::new();
    let base_id = StoredValue::new(use_id());
    let listbox_id = use_id();
    let controls = listbox_id.clone();
    let travel = use_travel_group();
    let should_reduce_motion = use_prefers_reduced_motion();
    let token_variants = Signal::derive(move || chip_variants_of(should_reduce_motion.get()));
    let normalized_query = Memo::new(move |_| query.with(|typed| normalized_of(typed)));
    let results = Memo::new(move |_| normalized_query.with(|normalized| results_of(normalized)));
    let groups = Memo::new(move |_| results.with(|all| groups_of(all)));
    let has_results = move || results.with(|all| !all.is_empty());
    let shows_results = move || has_token.get() && has_results();
    let shows_no_match = move || has_token.get() && !has_results();
    let has_no_token = move || !has_token.get();
    let shown_active = Memo::new(move |_| {
        let active = active_id.get();
        results.with(|all| shown_active_of(all, active))
    });
    let shown_active_id = Signal::derive(move || shown_active.get().map(|result| result.id));
    let picked_line = Signal::derive(move || picked_line_of(picked_id.get()));
    let active_option_id = move || {
        let active = shown_active_id.get()?;
        let option_id = base_id.with_value(|base| option_id_of(base, active));
        Some(option_id)
    };
    let expanded = move || shows_results().to_string();
    let no_match_line = move || query.with(|typed| format!("No one matches “{}”", typed.trim()));
    let token_items = Signal::derive(move || {
        if has_token.get() {
            return vec!["token"];
        }
        Vec::new()
    });
    let token = use_presence_list(
        token_items,
        |key: &&'static str| *key,
        PresenceMode::PopLayout,
    );
    let focus_input = move |_| {
        if let Some(input) = input_ref.get_untracked() {
            let _ = input.focus();
        }
    };
    let change_query = move |event: ev::Event| {
        let value = event_target_value(&event);
        let types_the_token = !has_token.get_untracked() && value.starts_with('@');
        if types_the_token {
            has_token.set(true);
            query.set(value[1..].to_string());
            return;
        }
        query.set(value);
    };
    let move_active = move |step: i64| {
        let all = results.get_untracked();
        if all.is_empty() {
            return;
        }
        let current_id = shown_active_id.get_untracked();
        let current_index = index_of(&all, current_id);
        let next_index = next_index_of(current_index, step, all.len());
        let next = all[next_index];
        active_id.set(Some(next.id));
        let option_id = base_id.with_value(|base| option_id_of(base, next.id));
        scroll_nearest(&option_id);
    };
    let handle_key_down = move |event: ev::KeyboardEvent| {
        let key = event.key();
        if key == "ArrowDown" {
            event.prevent_default();
            move_active(1);
            return;
        }
        if key == "ArrowUp" {
            event.prevent_default();
            move_active(-1);
            return;
        }
        let is_enter = key == "Enter";
        let active = shown_active.get_untracked();
        let picks = active.filter(|_| is_enter);
        if let Some(active) = picks {
            event.prevent_default();
            picked_id.set(Some(active.id));
            return;
        }
        let is_backspace = key == "Backspace";
        let is_query_empty = query.with_untracked(String::is_empty);
        let removes_token = is_backspace && is_query_empty;
        if removes_token {
            has_token.set(false);
        }
    };
    let hover = Callback::new(move |result_id: &'static str| active_id.set(Some(result_id)));
    let pick = Callback::new(move |result_id: &'static str| picked_id.set(Some(result_id)));
    let context = GroupContext {
        base_id,
        results,
        query: normalized_query,
        shown_active_id,
        picked_id,
        travel,
        on_hover: hover,
        on_pick: pick,
    };
    let field_class = cn(&[CONTROL_RECIPE, FIELD, FIELD_FOCUS]);
    view! {
        <ModalHeader>
            <ModalTitle>"Mention someone"</ModalTitle>
            <ModalDescription>"Members, people invited and guests of the project"</ModalDescription>
        </ModalHeader>
        <div role="presentation" on:click=focus_input class=field_class>
            <SearchIcon class="text-muted-foreground size-4 shrink-0" />
            <For each=move || token.rows() key=|row| row.key let:row>
                <MentionToken presence=row.presence motion=token_variants />
            </For>
            <input
                node_ref=input_ref
                role="combobox"
                aria-label="Search people"
                aria-expanded=expanded
                aria-controls=controls
                aria-activedescendant=active_option_id
                autocomplete="off"
                spellcheck="false"
                value=FIRST_QUERY
                prop:value=move || query.get()
                placeholder="Type @ to search people"
                on:input=change_query
                on:keydown=handle_key_down
                class=FIELD_INPUT
            />
        </div>
        <div id=listbox_id role="listbox" aria-label="People" class=LISTBOX>
            <Show when=shows_results>
                <For each=move || groups.get() key=|kind| *kind let:kind>
                    {group_of(kind, context)}
                </For>
            </Show>
            <Show when=shows_no_match>
                <div class="flex flex-col items-center gap-1 py-8 text-center">
                    <p class="text-sm font-medium">{no_match_line}</p>
                    <p class="text-muted-foreground text-[13px]">"Search by name or e-mail address"</p>
                </div>
            </Show>
            <Show when=has_no_token>
                <p class="text-muted-foreground py-8 text-center text-[13px]">
                    "Type @ to search the people of the project"
                </p>
            </Show>
        </div>
        <div class="text-muted-foreground flex flex-wrap items-center gap-x-4 gap-y-2 text-xs">
            <span class="flex items-center gap-1.5">
                <Kbd>
                    <ChevronUpIcon />
                    <span class="sr-only">"Up arrow"</span>
                </Kbd>
                <Kbd>
                    <ChevronDownIcon />
                    <span class="sr-only">"Down arrow"</span>
                </Kbd>
                "to move"
            </span>
            <span class="flex items-center gap-1.5">
                <Kbd>"Enter"</Kbd>
                "to pick"
            </span>
            <span class="ml-auto min-w-0">
                <Swap swap_key=picked_line kind=SwapKind::Label>
                    {move || picked_line.get()}
                </Swap>
            </span>
        </div>
    }
}

/// A mention search: results grouped by kind with the typed text marked, a
/// highlight that travels with the arrow keys, and the pick named below.
#[component]
pub fn Modal11() -> impl IntoView {
    view! {
        <ModalPreview trigger_label="Open mention search" size=ModalSize::Md>
            <SearchPeopleContent />
        </ModalPreview>
    }
}
