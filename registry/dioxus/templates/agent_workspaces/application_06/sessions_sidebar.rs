use dioxus::prelude::*;
use ndekoui_dioxus::icons::{PlusIcon, SearchIcon, XIcon};
use ndekoui_dioxus::motion::{
    PresenceMode, PresenceMotion, PresenceRow, use_presence_list, use_row_presence,
};
use ndekoui_dioxus::{cn, use_prefers_reduced_motion};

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

fn has_match_in(rows: &[SessionRow], query: &str) -> bool {
    rows.iter().any(|row| matches_query(&row.title, query))
}

fn is_shown_on(row: &SessionRow, day: Day, query: &str) -> bool {
    let is_of_day = row.day == day;
    is_of_day && matches_query(&row.title, query)
}

fn rows_on(rows: &[SessionRow], day: Day, query: &str) -> Vec<SessionRow> {
    let mut shown = rows.to_vec();
    shown.retain(|row| is_shown_on(row, day, query));
    shown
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

fn highlighted_title_of(title: &str, query: &str) -> Element {
    let Some((before, found, after)) = split_on_match(title, query) else {
        return rsx! { "{title}" };
    };
    rsx! {
        "{before}"
        mark { class: "bg-primary/15 rounded-[3px] text-inherit", "{found}" }
        "{after}"
    }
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

fn row_key_of(row: &SessionRow) -> String {
    row.id.to_string()
}

/// A session of the list.
#[component]
fn SessionButton(
    row: SessionRow,
    query: String,
    is_active: bool,
    on_open: EventHandler<&'static str>,
    presence: PresenceRow,
    motion: PresenceMotion,
) -> Element {
    let presence = use_row_presence(presence, motion);
    let id = row.id;
    let classes = cn(&[ROW, row_tone_of(is_active)]);

    rsx! {
        li {
            class: "-mx-1 overflow-hidden px-1",
            style: presence.style(),
            "data-ndekoui-presence": presence.mark(),
            onmounted: move |event| presence.on_mounted(event),
            button {
                r#type: "button",
                "aria-current": current_of(is_active),
                onclick: move |_| on_open.call(id),
                class: classes,
                span { class: "min-w-0 flex-1 truncate", {highlighted_title_of(&row.title, &query)} }
                if let Some(status) = row.status {
                    span { class: "flex shrink-0 items-center",
                        span {
                            "aria-hidden": "true",
                            class: cn(&["size-1.5 rounded-full", status_dot_of(status)]),
                        }
                        span { class: "sr-only", "{status_word_of(status)}" }
                    }
                }
            }
        }
    }
}

/// The sessions of one day, hidden while the search leaves none of them.
#[component]
fn DaySection(
    day: Day,
    rows: Vec<SessionRow>,
    search: String,
    active_id: &'static str,
    on_open: EventHandler<&'static str>,
    motion: PresenceMotion,
) -> Element {
    let of_day = rows_on(&rows, day, &search);
    let has_rows = !of_day.is_empty();
    let list = use_presence_list(&of_day, row_key_of, PresenceMode::Sync);
    let shown = list.rows();

    rsx! {
        if has_rows {
            section { class: "flex flex-col gap-0.5",
                h2 { class: "text-muted-foreground flex h-6 items-center px-2 text-xs font-medium",
                    "{day.label()}"
                }
                ul { class: "flex flex-col",
                    for row in shown {
                        SessionButton {
                            key: "{row.key}",
                            row: row.item.clone(),
                            query: search.clone(),
                            is_active: row.item.id == active_id,
                            on_open,
                            presence: row.presence,
                            motion,
                        }
                    }
                }
            }
        }
    }
}

/// The first Escape empties the field. A second one is left to the sheet,
/// which closes.
#[component]
fn SearchField(value: String, on_change: EventHandler<String>) -> Element {
    let has_query = !value.is_empty();
    let clear_from_keys = move |event: KeyboardEvent| {
        let is_escape = event.key() == Key::Escape;
        let can_clear = is_escape && has_query;
        if !can_clear {
            return;
        }
        event.stop_propagation();
        on_change.call(String::new());
    };

    rsx! {
        div { class: "relative",
            SearchIcon { class: "text-muted-foreground pointer-events-none absolute start-2.5 top-1/2 size-3.5 -translate-y-1/2" }
            Input {
                size: ControlSize::Sm,
                value,
                on_value_change: on_change,
                r#type: "search",
                aria_label: "Search sessions",
                placeholder: "Search sessions",
                onkeydown: clear_from_keys,
                class: "ps-8 pe-7",
            }
            if has_query {
                button {
                    r#type: "button",
                    "aria-label": "Clear the search",
                    onclick: move |_| on_change.call(String::new()),
                    class: CLEAR,
                    XIcon { class: "size-3" }
                }
            }
        }
    }
}

/// The brand, New session, the search and the sessions grouped by day.
#[component]
pub fn SessionsSidebar(
    rows: Vec<SessionRow>,
    active_id: &'static str,
    search: String,
    on_search: EventHandler<String>,
    on_open: EventHandler<&'static str>,
    on_new_session: EventHandler<()>,
) -> Element {
    let should_reduce_motion = use_prefers_reduced_motion();
    let motion = row_presence_of(should_reduce_motion());
    let has_match = has_match_in(&rows, &search);
    let trimmed_search = search.trim().to_string();

    rsx! {
        div { class: "flex min-h-0 w-full flex-col gap-3",
            div { class: "flex flex-col gap-2",
                div { class: "flex h-9 items-center gap-2 px-1.5",
                    CompanyMark { seed: BRAND.name, class: "size-6 rounded-md" }
                    span { class: "text-[13px] font-semibold", "{BRAND.name}" }
                }
                Button {
                    r#type: "button",
                    variant: ButtonVariant::Outline,
                    "data-new-session": "true",
                    onclick: move |_| on_new_session.call(()),
                    class: "w-full justify-start",
                    PlusIcon {}
                    "New session"
                }
                SearchField { value: search.clone(), on_change: on_search }
            }
            nav {
                "aria-label": "Sessions",
                class: "-mx-1 flex min-h-0 flex-1 flex-col gap-4 overflow-y-auto px-1",
                for day in DAYS {
                    DaySection {
                        key: "{day.label()}",
                        day,
                        rows: rows.clone(),
                        search: search.clone(),
                        active_id,
                        on_open,
                        motion,
                    }
                }
                if !has_match {
                    div { class: "flex flex-col items-start gap-1.5 px-2 text-xs",
                        p { class: "text-muted-foreground", "No session matches \"{trimmed_search}\"" }
                        Button {
                            r#type: "button",
                            variant: ButtonVariant::Link,
                            size: ButtonSize::Sm,
                            onclick: move |_| on_search.call(String::new()),
                            class: "h-6 px-0",
                            "Clear the search"
                        }
                    }
                }
            }
        }
    }
}
