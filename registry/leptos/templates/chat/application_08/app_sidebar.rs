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

use super::data::{BRAND_NAME, CHATS, DAYS, Day, LIVE_ID, LIVE_TITLE, NEW_ID};
use super::session::{ChatState, Stage, is_busy};

const TITLE_WORDS: usize = 5;

const ROW: &str = "hover:bg-foreground/5 focus-visible:ring-ring/25 flex h-8 w-full min-w-0 cursor-pointer items-center gap-2 rounded-md px-2 text-start text-[13px] outline-none transition-colors duration-150 focus-visible:ring-[3px] focus-visible:ring-inset";

const CLEAR_BUTTON: &str = "text-muted-foreground hover:bg-foreground/[0.07] hover:text-foreground focus-visible:ring-ring/25 absolute end-1.5 top-1/2 flex size-5 -translate-y-1/2 cursor-pointer items-center justify-center rounded-md outline-none focus-visible:ring-[3px]";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RowStatus {
    Running,
    Waiting,
}

impl RowStatus {
    const fn dot(self) -> &'static str {
        match self {
            Self::Running => "bg-info",
            Self::Waiting => "bg-warning",
        }
    }

    const fn word(self) -> &'static str {
        match self {
            Self::Running => "Running",
            Self::Waiting => "Waiting on you",
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SidebarRow {
    pub id: &'static str,
    pub title: String,
    pub day: Day,
    pub status: Option<RowStatus>,
}

fn short_title_of(text: &str) -> String {
    let words = words_of(text);
    let kept: Vec<String> = words.into_iter().take(TITLE_WORDS).collect();
    kept.join(" ")
}

fn live_status_of(state: &ChatState) -> Option<RowStatus> {
    if state.stage == Stage::Asking {
        return Some(RowStatus::Waiting);
    }
    if is_busy(state.stage) {
        return Some(RowStatus::Running);
    }
    None
}

/// The chat the person is in sits first of its day: the new chat, then
/// the one that holds the run, then the older ones.
pub fn rows_of(state: &ChatState) -> Vec<SidebarRow> {
    let mut rows = Vec::new();
    if let Some(first_line) = state.new_lines.first() {
        let title = short_title_of(first_line);
        rows.push(SidebarRow {
            id: NEW_ID,
            title,
            day: Day::Today,
            status: None,
        });
    }
    if state.question.is_some() {
        rows.push(SidebarRow {
            id: LIVE_ID,
            title: LIVE_TITLE.to_string(),
            day: Day::Today,
            status: live_status_of(state),
        });
    }
    for chat in CHATS {
        rows.push(SidebarRow {
            id: chat.id,
            title: chat.title.to_string(),
            day: chat.day,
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

fn rows_of_day(rows: &[SidebarRow], day: Day) -> Vec<SidebarRow> {
    let of_day = rows.iter().filter(|row| row.day == day);
    of_day.cloned().collect()
}

/// The parts of a title around the first match of the query, none when
/// it does not match.
fn highlight_parts_of(title: &str, query: &str) -> Option<(String, String, String)> {
    let needle = needle_of(query);
    if needle.is_empty() {
        return None;
    }
    let lowered = title.to_lowercase();
    let start = lowered.find(&needle)?;
    let end = start + needle.len();
    let before = title.get(..start)?;
    let matched = title.get(start..end)?;
    let after = title.get(end..)?;
    Some((before.to_string(), matched.to_string(), after.to_string()))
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

/// A title with the part that matches the search marked.
fn highlighted_title_of(title: String, query: &str) -> AnyView {
    let parts = highlight_parts_of(&title, query);
    let Some((before, matched, after)) = parts else {
        return title.into_any();
    };
    view! {
        {before}
        <mark class="bg-primary/15 rounded-[3px] text-inherit">{matched}</mark>
        {after}
    }
    .into_any()
}

/// One chat of the list, which opens or closes its height as the search
/// keeps or drops it.
#[component]
fn ChatRow(
    row: SidebarRow,
    presence: PresenceRow,
    motion: Signal<PresenceMotion>,
    rows: Signal<Vec<SidebarRow>>,
    #[prop(into)] query: Signal<String>,
    #[prop(into)] active_id: Signal<&'static str>,
    on_open: Callback<&'static str>,
) -> impl IntoView {
    let presence = use_row_presence(presence, motion);
    let id = row.id;
    // A row that leaves keeps what it showed last.
    let current = Signal::derive(move || {
        let found = rows.with(|rows| rows.iter().find(|candidate| candidate.id == id).cloned());
        found.unwrap_or_else(|| row.clone())
    });
    let is_active = Signal::derive(move || active_id.get() == id);
    let class = move || cn(&[ROW, row_tone_of(is_active.get())]);
    let title = move || query.with(|query| highlighted_title_of(current.get().title, query));
    let status = move || {
        let status = current.get().status?;
        let dot = cn(&["size-1.5 rounded-full", status.dot()]);
        let shown = view! {
            <span class="flex shrink-0 items-center">
                <span aria-hidden="true" class=dot></span>
                <span class="sr-only">{status.word()}</span>
            </span>
        };
        Some(shown)
    };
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
                class=class
            >
                <span class="min-w-0 flex-1 truncate">{title}</span>
                {status}
            </button>
        </li>
    }
}

/// The chats of one day, under its name.
#[component]
fn DaySection(
    day: Day,
    rows: Signal<Vec<SidebarRow>>,
    #[prop(into)] query: Signal<String>,
    #[prop(into)] active_id: Signal<&'static str>,
    on_open: Callback<&'static str>,
) -> impl IntoView {
    let should_reduce_motion = use_prefers_reduced_motion();
    let motion = Signal::derive(move || row_presence_of(should_reduce_motion.get()));
    let of_day = Signal::derive(move || rows.with(|rows| rows_of_day(rows, day)));
    let list = use_presence_list(of_day, |row: &SidebarRow| row.id, PresenceMode::Sync);
    view! {
        <section class="flex flex-col gap-0.5">
            <h2 class="text-muted-foreground flex h-6 items-center px-2 text-xs font-medium">
                {day.label()}
            </h2>
            <ul class="flex flex-col">
                <For each=move || list.rows() key=|row| row.key let:row>
                    <ChatRow
                        row=row.item
                        presence=row.presence
                        motion=motion
                        rows=of_day
                        query=query
                        active_id=active_id
                        on_open=on_open
                    />
                </For>
            </ul>
        </section>
    }
}

/// The search over the chats. The first Escape empties the field; a
/// second one is left to the sheet, which closes.
#[component]
fn SearchField(#[prop(into)] value: Signal<String>, on_change: Callback<String>) -> impl IntoView {
    let has_query = Signal::derive(move || value.with(|value| !value.is_empty()));
    let clear_from_keys = move |event: ev::KeyboardEvent| {
        let is_escape = event.key() == "Escape";
        let clears = is_escape && has_query.get_untracked();
        if !clears {
            return;
        }
        event.stop_propagation();
        on_change.run(String::new());
    };
    view! {
        <div class="relative">
            <SearchIcon class="text-muted-foreground pointer-events-none absolute start-2.5 top-1/2 size-3.5 -translate-y-1/2" />
            <Input
                size=ControlSize::Sm
                value=value
                on_value_change=on_change
                on:keydown=clear_from_keys
                class="ps-8 pe-7"
                attr:r#type="search"
                attr:aria-label="Search chats"
                attr:placeholder="Search chats"
            />
            <Show when=move || has_query.get()>
                <button
                    type="button"
                    aria-label="Clear the search"
                    on:click=move |_| on_change.run(String::new())
                    class=CLEAR_BUTTON
                >
                    <XIcon class="size-3" />
                </button>
            </Show>
        </div>
    }
}

/// The chats, grouped by day under a search, with the new chat button.
#[component]
pub fn AppSidebar(
    #[prop(into)] rows: Signal<Vec<SidebarRow>>,
    #[prop(into)] active_id: Signal<&'static str>,
    #[prop(into)] search: Signal<String>,
    on_search: Callback<String>,
    on_open: Callback<&'static str>,
    on_new_chat: Callback<()>,
) -> impl IntoView {
    let shown = Memo::new(move |_| {
        let query = search.get();
        rows.with(|rows| {
            let matching = rows.iter().filter(|row| matches_query(&row.title, &query));
            matching.cloned().collect::<Vec<_>>()
        })
    });
    let shown_rows = Signal::from(shown);
    let has_no_match = move || shown.with(Vec::is_empty);
    let trimmed_search = move || search.with(|search| search.trim().to_string());
    let sections = DAYS
        .iter()
        .map(|day| {
            let day = *day;
            let has_rows = move || shown.with(|rows| rows.iter().any(|row| row.day == day));
            view! {
                <Show when=has_rows>
                    <DaySection
                        day=day
                        rows=shown_rows
                        query=search
                        active_id=active_id
                        on_open=on_open
                    />
                </Show>
            }
        })
        .collect_view();
    view! {
        <div class="flex min-h-0 w-full flex-col gap-3">
            <div class="flex flex-col gap-2">
                <div class="flex h-9 items-center gap-2 px-1.5">
                    <CompanyMark seed=BRAND_NAME class="size-6 rounded-md" />
                    <span class="text-[13px] font-semibold">{BRAND_NAME}</span>
                </div>
                <Button
                    r#type="button"
                    variant=ButtonVariant::Outline
                    attr:data-new-chat="true"
                    on_click=move |_| on_new_chat.run(())
                    class="w-full justify-start"
                >
                    <PlusIcon />
                    "New chat"
                </Button>
                <SearchField value=search on_change=on_search />
            </div>
            <nav
                aria-label="Chats"
                class="-mx-1 flex min-h-0 flex-1 flex-col gap-4 overflow-y-auto px-1"
            >
                {sections}
                <Show when=has_no_match>
                    <div class="flex flex-col items-start gap-1.5 px-2 text-xs">
                        <p class="text-muted-foreground">
                            "No chat matches \"" {trimmed_search} "\""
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
