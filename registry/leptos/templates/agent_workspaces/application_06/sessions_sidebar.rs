use leptos::ev;
use leptos::prelude::*;
use ndekoui_leptos::icons::{PlusIcon, SearchIcon, XIcon};
use ndekoui_leptos::motion::{
    PresenceMode, PresenceMotion, PresenceRow, use_presence_list, use_row_presence,
};
use ndekoui_leptos::{cn, use_prefers_reduced_motion};

use crate::components::lib::motion_presets::row_presence_of;
use crate::components::lib::recipes::ControlSize;
use crate::components::lib::words::words_of;
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::company_mark::CompanyMark;
use crate::components::ui::input::Input;

use super::data::{BRAND, DAYS, Day, LIVE_ID, LIVE_TITLE, NEW_ID, PAST_SESSIONS};
use super::session::{TurnStage, WorkspaceState};

const TITLE_WORDS: usize = 5;

const ROW: &str = "hover:bg-foreground/5 focus-visible:ring-ring/25 flex h-8 w-full min-w-0 cursor-pointer items-center gap-2 rounded-md px-2 text-start text-[13px] outline-none transition-colors duration-150 focus-visible:ring-[3px] focus-visible:ring-inset";

const CLEAR: &str = "text-muted-foreground hover:bg-foreground/[0.07] hover:text-foreground focus-visible:ring-ring/25 absolute end-1.5 top-1/2 flex size-5 -translate-y-1/2 cursor-pointer items-center justify-center rounded-md outline-none focus-visible:ring-[3px]";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RowStatus {
    Running,
    Waiting,
}

/// A session in the list.
#[derive(Clone, Debug, PartialEq)]
pub struct SessionRow {
    pub id: &'static str,
    pub title: String,
    pub day: Day,
    pub status: Option<RowStatus>,
}

fn short_title_of(text: &str) -> String {
    let words = words_of(text);
    let kept = words.len().min(TITLE_WORDS);
    words[..kept].join(" ")
}

fn live_status_of(state: &WorkspaceState) -> Option<RowStatus> {
    let last = state.turns.last()?;
    match last.stage {
        TurnStage::Asking => Some(RowStatus::Waiting),
        TurnStage::Thinking | TurnStage::Working | TurnStage::Answering => Some(RowStatus::Running),
        TurnStage::Done | TurnStage::Declined => None,
    }
}

/// The session the person works in sits first of its day: a new one, then
/// the one that holds the run, then the older ones.
pub fn rows_of(state: &WorkspaceState) -> Vec<SessionRow> {
    let mut rows = Vec::new();
    if let Some(first) = state.new_lines.first() {
        let title = short_title_of(first);
        rows.push(SessionRow {
            id: NEW_ID,
            title,
            day: Day::Today,
            status: None,
        });
    }
    if !state.turns.is_empty() {
        let status = live_status_of(state);
        rows.push(SessionRow {
            id: LIVE_ID,
            title: LIVE_TITLE.to_string(),
            day: Day::Today,
            status,
        });
    }
    for session in PAST_SESSIONS {
        rows.push(SessionRow {
            id: session.id,
            title: session.title.to_string(),
            day: session.day,
            status: None,
        });
    }
    rows
}

fn needle_of(query: &str) -> String {
    let trimmed = query.trim();
    trimmed.to_lowercase()
}

fn matches_query(title: &str, query: &str) -> bool {
    let needle = needle_of(query);
    if needle.is_empty() {
        return true;
    }
    let lowered = title.to_lowercase();
    lowered.contains(&needle)
}

/// The title cut around the first match: before, the match, after. None
/// when nothing matches.
fn split_on_match<'a>(title: &'a str, query: &str) -> Option<(&'a str, &'a str, &'a str)> {
    let needle = needle_of(query);
    if needle.is_empty() {
        return None;
    }
    let lowered = title.to_lowercase();
    let index = lowered.find(&needle)?;
    let end = index + needle.len();
    let before = title.get(..index)?;
    let found = title.get(index..end)?;
    let after = title.get(end..)?;
    Some((before, found, after))
}

fn highlighted_title_of(title: &str, query: &str) -> AnyView {
    let Some((before, found, after)) = split_on_match(title, query) else {
        return title.to_string().into_any();
    };
    let before = before.to_string();
    let found = found.to_string();
    let after = after.to_string();
    view! {
        {before}
        <mark class="bg-primary/15 rounded-[3px] text-inherit">{found}</mark>
        {after}
    }
    .into_any()
}

fn row_tone_of(is_active: bool) -> &'static str {
    if is_active {
        return "bg-foreground/[0.07] font-medium";
    }
    ""
}

fn current_of(is_active: bool) -> Option<&'static str> {
    if is_active {
        return Some("page");
    }
    None
}

fn status_dot_of(status: RowStatus) -> &'static str {
    match status {
        RowStatus::Running => "bg-info animate-pulse",
        RowStatus::Waiting => "bg-warning",
    }
}

fn status_word_of(status: RowStatus) -> &'static str {
    match status {
        RowStatus::Running => "Running",
        RowStatus::Waiting => "Waiting on you",
    }
}

fn status_of(status: Option<RowStatus>) -> Option<AnyView> {
    let status = status?;
    let dot_class = cn(&["size-1.5 rounded-full", status_dot_of(status)]);
    let shown = view! {
        <span class="flex shrink-0 items-center">
            <span aria-hidden="true" class=dot_class></span>
            <span class="sr-only">{status_word_of(status)}</span>
        </span>
    };
    Some(shown.into_any())
}

fn has_match_in(rows: &[SessionRow], query: &str) -> bool {
    rows.iter().any(|row| matches_query(&row.title, query))
}

fn row_key_of(row: &SessionRow) -> String {
    row.id.to_string()
}

fn live_row_in(rows: &[SessionRow], id: &str) -> Option<SessionRow> {
    let found = rows.iter().find(|row| row.id == id);
    found.cloned()
}

/// A session of the list. It reads its row live, so a status that changes
/// shows without the row coming back.
#[component]
fn SessionButton(
    first: SessionRow,
    rows: Signal<Vec<SessionRow>>,
    search: Signal<String>,
    active_id: Signal<&'static str>,
    on_open: Callback<&'static str>,
    presence: PresenceRow,
    motion: Signal<PresenceMotion>,
) -> impl IntoView {
    let presence = use_row_presence(presence, motion);
    let id = first.id;
    let row = Memo::new(move |_| {
        let found = rows.with(|current| live_row_in(current, id));
        found.unwrap_or_else(|| first.clone())
    });
    let is_active = Memo::new(move |_| active_id.get() == id);
    let classes = move || cn(&[ROW, row_tone_of(is_active.get())]);
    let title = move || {
        let query = search.get();
        row.with(|current| highlighted_title_of(&current.title, &query))
    };
    let status = move || row.with(|current| status_of(current.status));

    view! {
        <li
            class="-mx-1 overflow-hidden px-1"
            style=move || presence.style()
            node_ref=presence.node()
        >
            <button
                type="button"
                aria-current=move || current_of(is_active.get())
                on:click=move |_| on_open.run(id)
                class=classes
            >
                <span class="min-w-0 flex-1 truncate">{title}</span>
                {status}
            </button>
        </li>
    }
}

/// The sessions of one day, hidden while the search leaves none of them.
#[component]
fn DaySection(
    day: Day,
    rows: Signal<Vec<SessionRow>>,
    search: Signal<String>,
    active_id: Signal<&'static str>,
    on_open: Callback<&'static str>,
    motion: Signal<PresenceMotion>,
) -> impl IntoView {
    let of_day = Signal::derive(move || {
        let query = search.get();
        let mut shown = rows.get();
        shown.retain(|row| row.day == day && matches_query(&row.title, &query));
        shown
    });
    let has_rows = move || of_day.with(|shown| !shown.is_empty());
    let list = use_presence_list(of_day, row_key_of, PresenceMode::Sync);

    view! {
        <Show when=has_rows>
            <section class="flex flex-col gap-0.5">
                <h2 class="text-muted-foreground flex h-6 items-center px-2 text-xs font-medium">
                    {day.label()}
                </h2>
                <ul class="flex flex-col">
                    <For each=move || list.rows() key=|row| row.key.clone() let:row>
                        <SessionButton
                            first=row.item
                            rows=rows
                            search=search
                            active_id=active_id
                            on_open=on_open
                            presence=row.presence
                            motion=motion
                        />
                    </For>
                </ul>
            </section>
        </Show>
    }
}

/// The first Escape empties the field. A second one is left to the sheet,
/// which closes.
#[component]
fn SearchField(value: Signal<String>, on_change: Callback<String>) -> impl IntoView {
    let has_query = move || value.with(|text| !text.is_empty());
    let clear = move || on_change.run(String::new());
    let clear_from_keys = move |event: ev::KeyboardEvent| {
        let is_escape = event.key() == "Escape";
        let can_clear = is_escape && has_query();
        if !can_clear {
            return;
        }
        event.stop_propagation();
        clear();
    };

    view! {
        <div class="relative">
            <SearchIcon class="text-muted-foreground pointer-events-none absolute start-2.5 top-1/2 size-3.5 -translate-y-1/2"
            />
            <Input
                size=ControlSize::Sm
                value=value
                on_value_change=on_change
                attr:r#type="search"
                attr:aria-label="Search sessions"
                attr:placeholder="Search sessions"
                on:keydown=clear_from_keys
                class="ps-8 pe-7"
            />
            <Show when=has_query>
                <button
                    type="button"
                    aria-label="Clear the search"
                    on:click=move |_| clear()
                    class=CLEAR
                >
                    <XIcon class="size-3" />
                </button>
            </Show>
        </div>
    }
}

/// The brand, New session, the search and the sessions grouped by day.
#[component]
pub fn SessionsSidebar(
    #[prop(into)] rows: Signal<Vec<SessionRow>>,
    #[prop(into)] active_id: Signal<&'static str>,
    #[prop(into)] search: Signal<String>,
    on_search: Callback<String>,
    on_open: Callback<&'static str>,
    on_new_session: Callback<()>,
) -> impl IntoView {
    let should_reduce_motion = use_prefers_reduced_motion();
    let motion = Signal::derive(move || row_presence_of(should_reduce_motion.get()));
    let has_no_match = move || {
        let query = search.get();
        let has_match = rows.with(|current| has_match_in(current, &query));
        !has_match
    };
    let trimmed_search = move || search.with(|text| text.trim().to_string());
    let sections = DAYS.into_iter().map(|day| {
        view! {
            <DaySection
                day=day
                rows=rows
                search=search
                active_id=active_id
                on_open=on_open
                motion=motion
            />
        }
    });
    let sections = sections.collect_view();

    view! {
        <div class="flex min-h-0 w-full flex-col gap-3">
            <div class="flex flex-col gap-2">
                <div class="flex h-9 items-center gap-2 px-1.5">
                    <CompanyMark seed=BRAND.name class="size-6 rounded-md" />
                    <span class="text-[13px] font-semibold">{BRAND.name}</span>
                </div>
                <Button
                    r#type="button"
                    variant=ButtonVariant::Outline
                    attr:data-new-session="true"
                    on_click=move |_| on_new_session.run(())
                    class="w-full justify-start"
                >
                    <PlusIcon />
                    "New session"
                </Button>
                <SearchField value=search on_change=on_search />
            </div>
            <nav
                aria-label="Sessions"
                class="-mx-1 flex min-h-0 flex-1 flex-col gap-4 overflow-y-auto px-1"
            >
                {sections}
                <Show when=has_no_match>
                    <div class="flex flex-col items-start gap-1.5 px-2 text-xs">
                        <p class="text-muted-foreground">
                            "No session matches \"" {trimmed_search} "\""
                        </p>
                        <Button
                            r#type="button"
                            variant=ButtonVariant::Link
                            size=ButtonSize::Sm
                            on_click=move |_| on_search.run(String::new())
                            class="h-6 px-0"
                        >
                            "Clear the search"
                        </Button>
                    </div>
                </Show>
            </nav>
        </div>
    }
}
