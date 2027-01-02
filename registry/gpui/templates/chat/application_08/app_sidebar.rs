use gpui::{KeyDownEvent, Role};
use ndekoui_gpui::control::stop_propagation;
use ndekoui_gpui::drawing::Roots;
use ndekoui_gpui::html;
use ndekoui_gpui::html::WebKey;
use ndekoui_gpui::icons::{PlusIcon, SearchIcon, XIcon};
use ndekoui_gpui::motion::{
    PresenceMode, PresenceMotion, PresenceRow, use_presence_list, use_row_presence,
};
use ndekoui_gpui::prelude::*;

use crate::components::lib::motion_presets::row_presence_of;
use crate::components::lib::recipes::ControlSize;
use crate::components::lib::words::words_of;
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::company_mark::CompanyMark;
use crate::components::ui::input::Input;

use super::data::{BRAND_NAME, CHATS, DAYS, Day, LIVE_ID, LIVE_TITLE, NEW_ID};
use super::session::{ChatState, Stage, is_busy};

const TITLE_WORDS: usize = 5;

fn row_look() -> Look {
    Look::new()
        .flex()
        .h_8()
        .w_full()
        .min_w_0()
        .cursor_pointer()
        .items_center()
        .gap_2()
        .rounded(theme().radius_md)
        .px_2()
        .text_left()
        .text_size(px(13.0))
        .transition(Moves::COLORS, 150, Curve::Default)
        .hover(|look| look.bg(theme().foreground.opacity(0.05)))
        .focus_visible(|look| look.ring(px(3.0), theme().ring.opacity(0.25)).ring_inset())
}

fn clear_button_look() -> Look {
    Look::new()
        .text_color(theme().muted_foreground)
        .absolute()
        .right_1p5()
        .top_1_2()
        .flex()
        .size_5()
        .translate_y(relative(-0.5))
        .cursor_pointer()
        .items_center()
        .justify_center()
        .rounded(theme().radius_md)
        .hover(|look| {
            look.bg(theme().foreground.opacity(0.07))
                .text_color(theme().foreground)
        })
        .focus_visible(|look| look.ring(px(3.0), theme().ring.opacity(0.25)))
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RowStatus {
    Running,
    Waiting,
}

impl RowStatus {
    fn dot(self) -> Look {
        match self {
            Self::Running => Look::new().bg(theme().info),
            Self::Waiting => Look::new().bg(theme().warning),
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

fn row_tone_of(is_active: bool) -> Look {
    if is_active {
        return Look::new()
            .bg(theme().foreground.opacity(0.07))
            .font_weight(FontWeight::MEDIUM);
    }
    Look::new()
}

fn current_of(is_active: bool) -> Option<&'static str> {
    if is_active {
        return Some("page");
    }
    None
}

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

fn highlighted_title_of(title: &str, query: &str) -> Roots {
    let parts = highlight_parts_of(title, query);
    let Some((before, matched, after)) = parts else {
        return Roots::new().child(title.to_string());
    };
    Roots::new()
        .child(before)
        .child(
            div()
                .look(
                    Look::new()
                        .bg(theme().primary.opacity(0.15))
                        .rounded(px(3.0)),
                )
                .child(matched),
        )
        .child(after)
}

fn current_row_of(rows: &[SidebarRow], row: SidebarRow) -> SidebarRow {
    let found = rows.iter().find(|candidate| candidate.id == row.id);
    found.cloned().unwrap_or(row)
}

struct ChatRow {
    key: Key,
    row: SidebarRow,
    presence: PresenceRow,
    motion: PresenceMotion,
    query: String,
    is_active: bool,
    on_open: EventHandler<&'static str>,
}

component!(ChatRow);

impl ChatRow {
    #[track_caller]
    pub fn new(row: SidebarRow, presence: PresenceRow, motion: PresenceMotion) -> Self {
        Self {
            key: Key::here(),
            row,
            presence,
            motion,
            query: String::new(),
            is_active: false,
            on_open: Callback::new(|_| {}),
        }
    }

    pub fn query(mut self, query: impl Into<String>) -> Self {
        self.query = query.into();
        self
    }

    pub fn is_active(mut self, is_active: bool) -> Self {
        self.is_active = is_active;
        self
    }

    pub fn on_open(mut self, on_open: impl Fn(&'static str) + 'static) -> Self {
        self.on_open = Callback::new(on_open);
        self
    }
}

impl RenderOnce for ChatRow {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            row,
            presence,
            motion,
            query,
            is_active,
            on_open,
            ..
        } = self;

        let presence = use_row_presence(window, cx, presence, motion);
        let id = row.id;
        let look = cn([row_look(), row_tone_of(is_active)]);
        div()
            .look(cn([
                Look::new().mx_neg_1().overflow_hidden().px_1(),
                presence.look(),
            ]))
            .child(
                html::button()
                    .look(look)
                    .when_some(current_of(is_active), |parent, text| {
                        parent.aria_current(text)
                    })
                    .on_click(move |_| on_open.call(id))
                    .child(
                        div()
                            .look(Look::new().min_w_0().flex_1().truncate())
                            .children(highlighted_title_of(&row.title, &query)),
                    )
                    .when_some(row.status, |parent, status| {
                        parent.child(
                            div()
                                .look(Look::new().flex().flex_shrink_0().items_center())
                                .child(
                                    div()
                                        .look(cn([
                                            Look::new().size_1p5().rounded_full(),
                                            status.dot(),
                                        ]))
                                        .data("aria-hidden", true),
                                )
                                .child(div().look(Look::new().sr_only()).child(status.word())),
                        )
                    }),
            )
            .carried(presence)
    }
}

struct DaySection {
    key: Key,
    day: Day,
    rows: Vec<SidebarRow>,
    query: String,
    active_id: &'static str,
    on_open: EventHandler<&'static str>,
}

component!(DaySection);

impl DaySection {
    #[track_caller]
    pub fn new(day: Day, rows: Vec<SidebarRow>) -> Self {
        Self {
            key: Key::here(),
            day,
            rows,
            query: String::new(),
            active_id: "",
            on_open: Callback::new(|_| {}),
        }
    }

    pub fn query(mut self, query: impl Into<String>) -> Self {
        self.query = query.into();
        self
    }

    pub fn active_id(mut self, active_id: &'static str) -> Self {
        self.active_id = active_id;
        self
    }

    pub fn on_open(mut self, on_open: impl Fn(&'static str) + 'static) -> Self {
        self.on_open = Callback::new(on_open);
        self
    }
}

impl RenderOnce for DaySection {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            day,
            rows,
            query,
            active_id,
            on_open,
            ..
        } = self;

        let should_reduce_motion = use_prefers_reduced_motion(window, cx);
        let motion = row_presence_of(should_reduce_motion());
        let of_day = rows_of_day(&rows, day);
        let list = use_presence_list(
            window,
            cx,
            &of_day,
            |row: &SidebarRow| row.id,
            PresenceMode::Sync,
        );
        let list_rows = list.rows();
        div()
            .look(Look::new().flex().flex_col().gap_0p5())
            .child(
                div()
                    .look(
                        Look::new()
                            .text_color(theme().muted_foreground)
                            .flex()
                            .h_6()
                            .items_center()
                            .px_2()
                            .text_xs()
                            .line_height(rems(1.0))
                            .font_weight(FontWeight::MEDIUM),
                    )
                    .child(day.label()),
            )
            .child(
                div()
                    .look(Look::new().flex().flex_col())
                    .role(Role::List)
                    .children(list_rows.into_iter().map(|row| {
                        ChatRow::new(
                            current_row_of(&of_day, row.item.clone()),
                            row.presence,
                            motion,
                        )
                        .key(row.key)
                        .query(query.clone())
                        .is_active(row.item.id == active_id)
                        .on_open({
                            let on_open = on_open.clone();
                            move |event| on_open.call(event)
                        })
                    })),
            )
    }
}

struct SearchField {
    key: Key,
    value: String,
    on_change: EventHandler<String>,
}

component!(SearchField);

impl SearchField {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            value: String::new(),
            on_change: Callback::new(|_| {}),
        }
    }

    pub fn value(mut self, value: impl Into<String>) -> Self {
        self.value = value.into();
        self
    }

    pub fn on_change(mut self, on_change: impl Fn(String) + 'static) -> Self {
        self.on_change = Callback::new(on_change);
        self
    }
}

impl RenderOnce for SearchField {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self {
            value, on_change, ..
        } = self;

        let has_query = !value.is_empty();
        let clear_from_keys = {
            let has_query = has_query.clone();
            let on_change = on_change.clone();
            move |event: KeyDownEvent| {
                let is_escape = html::key_of(&event) == WebKey::Escape;
                let clears = is_escape && has_query;
                if !clears {
                    return;
                }
                stop_propagation();
                on_change.call(String::new());
            }
        };
        div()
            .look(Look::new().relative())
            .child(
                SearchIcon::new().look(
                    Look::new()
                        .text_color(theme().muted_foreground)
                        .pointer_events_none()
                        .absolute()
                        .left_2p5()
                        .top_1_2()
                        .size_3p5()
                        .translate_y(relative(-0.5)),
                ),
            )
            .child(
                Input::new()
                    .look(Look::new().pl_8().pr_7())
                    .size(ControlSize::Sm)
                    .value(value)
                    .on_value_change({
                        let on_change = on_change.clone();
                        move |event| on_change.call(event)
                    })
                    .on_key_down(clear_from_keys)
                    .r#type("search")
                    .aria_label("Search chats")
                    .placeholder("Search chats"),
            )
            .when(has_query, |parent| {
                parent.child(
                    html::button()
                        .look(clear_button_look())
                        .aria_label("Clear the search")
                        .on_click(move |_| on_change.call(String::new()))
                        .child(XIcon::new().look(Look::new().size_3())),
                )
            })
    }
}

pub struct AppSidebar {
    key: Key,
    rows: Vec<SidebarRow>,
    active_id: &'static str,
    search: String,
    on_search: EventHandler<String>,
    on_open: EventHandler<&'static str>,
    on_new_chat: EventHandler<()>,
}

component!(AppSidebar);

#[allow(dead_code)]
impl AppSidebar {
    #[track_caller]
    pub fn new(rows: Vec<SidebarRow>) -> Self {
        Self {
            key: Key::here(),
            rows,
            active_id: "",
            search: String::new(),
            on_search: Callback::new(|_| {}),
            on_open: Callback::new(|_| {}),
            on_new_chat: Callback::new(|_| {}),
        }
    }

    pub fn active_id(mut self, active_id: &'static str) -> Self {
        self.active_id = active_id;
        self
    }

    pub fn search(mut self, search: impl Into<String>) -> Self {
        self.search = search.into();
        self
    }

    pub fn on_search(mut self, on_search: impl Fn(String) + 'static) -> Self {
        self.on_search = Callback::new(on_search);
        self
    }

    pub fn on_open(mut self, on_open: impl Fn(&'static str) + 'static) -> Self {
        self.on_open = Callback::new(on_open);
        self
    }

    pub fn on_new_chat(mut self, on_new_chat: impl Fn(()) + 'static) -> Self {
        self.on_new_chat = Callback::new(on_new_chat);
        self
    }
}

impl RenderOnce for AppSidebar {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self {
            rows,
            active_id,
            search,
            on_search,
            on_open,
            on_new_chat,
            ..
        } = self;

        let matching = rows.iter().filter(|row| matches_query(&row.title, &search));
        let shown: Vec<SidebarRow> = matching.cloned().collect();
        let has_no_match = shown.is_empty();
        let trimmed_search = search.trim().to_string();
        div()
            .look(Look::new().flex().min_h_0().w_full().flex_col().gap_3())
            .child(
                div()
                    .look(Look::new().flex().flex_col().gap_2())
                    .child(
                        div()
                            .look(Look::new().flex().h_9().items_center().gap_2().px_1p5())
                            .child(
                                CompanyMark::new()
                                    .look(Look::new().size_6().rounded(theme().radius_md))
                                    .seed(BRAND_NAME),
                            )
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .text_size(px(13.0))
                                            .font_weight(FontWeight::SEMIBOLD),
                                    )
                                    .child(BRAND_NAME),
                            ),
                    )
                    .child(
                        Button::new()
                            .look(Look::new().w_full().justify_start())
                            .r#type("button")
                            .variant(ButtonVariant::Outline)
                            .on_click(move |_| on_new_chat.call(()))
                            .child(PlusIcon::new())
                            .child("New chat"),
                    )
                    .child(SearchField::new().value(search.clone()).on_change({
                        let on_search = on_search.clone();
                        move |event| on_search.call(event)
                    })),
            )
            .child(
                div()
                    .look(
                        Look::new()
                            .mx_neg_1()
                            .flex()
                            .min_h_0()
                            .flex_1()
                            .flex_col()
                            .gap_4()
                            .overflow_y_scroll()
                            .px_1(),
                    )
                    .role(Role::Navigation)
                    .aria_label("Chats")
                    .children(days_with_rows(&shown).into_iter().map(|day| {
                        DaySection::new(day, shown.clone())
                            .key(day.label())
                            .query(search.clone())
                            .active_id(active_id)
                            .on_open({
                                let on_open = on_open.clone();
                                move |event| on_open.call(event)
                            })
                    }))
                    .when(has_no_match, |parent| {
                        parent.child(
                            div()
                                .look(
                                    Look::new()
                                        .flex()
                                        .flex_col()
                                        .items_start()
                                        .gap_1p5()
                                        .px_2()
                                        .text_xs()
                                        .line_height(rems(1.0)),
                                )
                                .child(
                                    div()
                                        .look(Look::new().text_color(theme().muted_foreground))
                                        .child(format!("No chat matches \"{trimmed_search}\"")),
                                )
                                .child(
                                    Button::new()
                                        .look(Look::new().h_6().px_0())
                                        .r#type("button")
                                        .variant(ButtonVariant::Link)
                                        .size(ButtonSize::Sm)
                                        .on_click(move |_| on_search.call(String::new()))
                                        .child("Clear the search"),
                                ),
                        )
                    }),
            )
    }
}
