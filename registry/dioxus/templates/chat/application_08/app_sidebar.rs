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

/// The days that hold at least one of `rows`, in order.
fn days_with_rows(rows: &[SidebarRow]) -> Vec<Day> {
    let mut days = Vec::new();
    for day in DAYS {
        let has_rows = rows.iter().any(|row| row.day == day);
        if has_rows {
            days.push(day);
        }
    }
    days
}

/// A title with the part that matches the search marked.
fn highlighted_title_of(title: &str, query: &str) -> Element {
    let parts = highlight_parts_of(title, query);
    let Some((before, matched, after)) = parts else {
        return rsx! { "{title}" };
    };
    rsx! {
        "{before}"
        mark { class: "bg-primary/15 rounded-[3px] text-inherit", "{matched}" }
        "{after}"
    }
}

/// The row as the list holds it now; a row that leaves keeps what it
/// showed last.
fn current_row_of(rows: &[SidebarRow], row: SidebarRow) -> SidebarRow {
    let found = rows.iter().find(|candidate| candidate.id == row.id);
    found.cloned().unwrap_or(row)
}

/// One chat of the list, which opens or closes its height as the search
/// keeps or drops it.
#[component]
fn ChatRow(
    row: SidebarRow,
    presence: PresenceRow,
    motion: PresenceMotion,
    query: String,
    is_active: bool,
    on_open: EventHandler<&'static str>,
) -> Element {
    let presence = use_row_presence(presence, motion);
    let id = row.id;
    let class = cn(&[ROW, row_tone_of(is_active)]);
    rsx! {
        li {
            class: "-mx-1 overflow-hidden px-1",
            style: presence.style(),
            "data-ndekoui-pop": presence.pop_id(),
            "data-ndekoui-presence": presence.mark(),
            onmounted: move |event| presence.on_mounted(event),
            button {
                r#type: "button",
                aria_current: current_of(is_active),
                onclick: move |_| on_open.call(id),
                class,
                span { class: "min-w-0 flex-1 truncate", {highlighted_title_of(&row.title, &query)} }
                if let Some(status) = row.status {
                    span { class: "flex shrink-0 items-center",
                        span {
                            aria_hidden: "true",
                            class: cn(&["size-1.5 rounded-full", status.dot()]),
                        }
                        span { class: "sr-only", "{status.word()}" }
                    }
                }
            }
        }
    }
}

/// The chats of one day, under its name.
#[component]
fn DaySection(
    day: Day,
    rows: Vec<SidebarRow>,
    query: String,
    active_id: &'static str,
    on_open: EventHandler<&'static str>,
) -> Element {
    let should_reduce_motion = use_prefers_reduced_motion();
    let motion = row_presence_of(should_reduce_motion());
    let of_day = rows_of_day(&rows, day);
    let list = use_presence_list(&of_day, |row: &SidebarRow| row.id, PresenceMode::Sync);
    let list_rows = list.rows();
    rsx! {
        section { class: "flex flex-col gap-0.5",
            h2 { class: "text-muted-foreground flex h-6 items-center px-2 text-xs font-medium",
                "{day.label()}"
            }
            ul { class: "flex flex-col",
                for row in list_rows {
                    ChatRow {
                        key: "{row.key}",
                        row: current_row_of(&of_day, row.item.clone()),
                        presence: row.presence,
                        motion,
                        query: query.clone(),
                        is_active: row.item.id == active_id,
                        on_open,
                    }
                }
            }
        }
    }
}

/// The search over the chats. The first Escape empties the field; a
/// second one is left to the sheet, which closes.
#[component]
fn SearchField(value: String, on_change: EventHandler<String>) -> Element {
    let has_query = !value.is_empty();
    let clear_from_keys = move |event: KeyboardEvent| {
        let is_escape = event.key() == Key::Escape;
        let clears = is_escape && has_query;
        if !clears {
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
                onkeydown: clear_from_keys,
                class: "ps-8 pe-7",
                r#type: "search",
                aria_label: "Search chats",
                placeholder: "Search chats",
            }
            if has_query {
                button {
                    r#type: "button",
                    aria_label: "Clear the search",
                    onclick: move |_| on_change.call(String::new()),
                    class: CLEAR_BUTTON,
                    XIcon { class: "size-3" }
                }
            }
        }
    }
}

/// The chats, grouped by day under a search, with the new chat button.
#[component]
pub fn AppSidebar(
    rows: Vec<SidebarRow>,
    active_id: &'static str,
    search: String,
    on_search: EventHandler<String>,
    on_open: EventHandler<&'static str>,
    on_new_chat: EventHandler<()>,
) -> Element {
    let matching = rows.iter().filter(|row| matches_query(&row.title, &search));
    let shown: Vec<SidebarRow> = matching.cloned().collect();
    let has_no_match = shown.is_empty();
    let trimmed_search = search.trim().to_string();
    rsx! {
        div { class: "flex min-h-0 w-full flex-col gap-3",
            div { class: "flex flex-col gap-2",
                div { class: "flex h-9 items-center gap-2 px-1.5",
                    CompanyMark { seed: BRAND_NAME, class: "size-6 rounded-md" }
                    span { class: "text-[13px] font-semibold", "{BRAND_NAME}" }
                }
                Button {
                    r#type: "button",
                    variant: ButtonVariant::Outline,
                    "data-new-chat": "true",
                    onclick: move |_| on_new_chat.call(()),
                    class: "w-full justify-start",
                    PlusIcon {}
                    "New chat"
                }
                SearchField { value: search.clone(), on_change: on_search }
            }
            nav {
                aria_label: "Chats",
                class: "-mx-1 flex min-h-0 flex-1 flex-col gap-4 overflow-y-auto px-1",
                for day in days_with_rows(&shown) {
                    DaySection {
                        key: "{day.label()}",
                        day,
                        rows: shown.clone(),
                        query: search.clone(),
                        active_id,
                        on_open,
                    }
                }
                if has_no_match {
                    div { class: "flex flex-col items-start gap-1.5 px-2 text-xs",
                        p { class: "text-muted-foreground", "No chat matches \"{trimmed_search}\"" }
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
