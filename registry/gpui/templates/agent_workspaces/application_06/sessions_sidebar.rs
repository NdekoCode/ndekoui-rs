use gpui::{Empty, KeyDownEvent, Role};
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

use super::data::{BRAND, DAYS, Day, LIVE_ID, LIVE_TITLE, NEW_ID, PAST_SESSIONS};
use super::session::{TurnStage, WorkspaceState};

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

fn clear_look() -> Look {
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

fn highlighted_title_of(title: &str, query: &str) -> Roots {
    let Some((before, found, after)) = split_on_match(title, query) else {
        return Roots::new().child(title.to_string());
    };
    Roots::new()
        .child(before.to_string())
        .child(
            div()
                .look(
                    Look::new()
                        .bg(theme().primary.opacity(0.15))
                        .rounded(px(3.0)),
                )
                .child(found.to_string()),
        )
        .child(after.to_string())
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

fn status_dot_of(status: RowStatus) -> Look {
    match status {
        RowStatus::Running => Look::new().bg(theme().info).animate(Animation::Pulse),
        RowStatus::Waiting => Look::new().bg(theme().warning),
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

struct SessionButton {
    key: Key,
    row: SessionRow,
    query: String,
    is_active: bool,
    on_open: EventHandler<&'static str>,
    presence: PresenceRow,
    motion: PresenceMotion,
}

component!(SessionButton);

impl SessionButton {
    #[track_caller]
    pub fn new(row: SessionRow, presence: PresenceRow, motion: PresenceMotion) -> Self {
        Self {
            key: Key::here(),
            row,
            query: String::new(),
            is_active: false,
            on_open: Callback::new(|_| {}),
            presence,
            motion,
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

impl RenderOnce for SessionButton {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            row,
            query,
            is_active,
            on_open,
            presence,
            motion,
            ..
        } = self;

        let presence = use_row_presence(window, cx, presence, motion);
        let id = row.id;
        let looks = cn([row_look(), row_tone_of(is_active)]);

        div()
            .look(cn([
                Look::new().mx_neg_1().overflow_hidden().px_1(),
                presence.look(),
            ]))
            .child(
                html::button()
                    .look(looks)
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
                                            status_dot_of(status),
                                        ]))
                                        .data("aria-hidden", true),
                                )
                                .child(
                                    div()
                                        .look(Look::new().sr_only())
                                        .child(status_word_of(status)),
                                ),
                        )
                    }),
            )
            .carried(presence)
    }
}

struct DaySection {
    key: Key,
    day: Day,
    rows: Vec<SessionRow>,
    search: String,
    active_id: &'static str,
    on_open: EventHandler<&'static str>,
    motion: PresenceMotion,
}

component!(DaySection);

impl DaySection {
    #[track_caller]
    pub fn new(day: Day, rows: Vec<SessionRow>, motion: PresenceMotion) -> Self {
        Self {
            key: Key::here(),
            day,
            rows,
            search: String::new(),
            active_id: "",
            on_open: Callback::new(|_| {}),
            motion,
        }
    }

    pub fn search(mut self, search: impl Into<String>) -> Self {
        self.search = search.into();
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
            search,
            active_id,
            on_open,
            motion,
            ..
        } = self;

        let of_day = rows_on(&rows, day, &search);
        let has_rows = !of_day.is_empty();
        let list = use_presence_list(window, cx, &of_day, row_key_of, PresenceMode::Sync);
        let shown = list.rows();

        if has_rows {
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
                        .children(shown.into_iter().map(|row| {
                            SessionButton::new(row.item.clone(), row.presence, motion)
                                .key(row.key.clone())
                                .query(search.clone())
                                .is_active(row.item.id == active_id)
                                .on_open({
                                    let on_open = on_open.clone();
                                    move |event| on_open.call(event)
                                })
                        })),
                )
                .into_any_element()
        } else {
            Empty.into_any_element()
        }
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
                let can_clear = is_escape && has_query;
                if !can_clear {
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
                    .r#type("search")
                    .aria_label("Search sessions")
                    .placeholder("Search sessions")
                    .on_key_down(clear_from_keys),
            )
            .when(has_query, |parent| {
                parent.child(
                    html::button()
                        .look(clear_look())
                        .aria_label("Clear the search")
                        .on_click(move |_| on_change.call(String::new()))
                        .child(XIcon::new().look(Look::new().size_3())),
                )
            })
    }
}

pub struct SessionsSidebar {
    key: Key,
    rows: Vec<SessionRow>,
    active_id: &'static str,
    search: String,
    on_search: EventHandler<String>,
    on_open: EventHandler<&'static str>,
    on_new_session: EventHandler<()>,
}

component!(SessionsSidebar);

#[allow(dead_code)]
impl SessionsSidebar {
    #[track_caller]
    pub fn new(rows: Vec<SessionRow>) -> Self {
        Self {
            key: Key::here(),
            rows,
            active_id: "",
            search: String::new(),
            on_search: Callback::new(|_| {}),
            on_open: Callback::new(|_| {}),
            on_new_session: Callback::new(|_| {}),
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

    pub fn on_new_session(mut self, on_new_session: impl Fn(()) + 'static) -> Self {
        self.on_new_session = Callback::new(on_new_session);
        self
    }
}

impl RenderOnce for SessionsSidebar {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            rows,
            active_id,
            search,
            on_search,
            on_open,
            on_new_session,
            ..
        } = self;

        let should_reduce_motion = use_prefers_reduced_motion(window, cx);
        let motion = row_presence_of(should_reduce_motion());
        let has_match = has_match_in(&rows, &search);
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
                                    .seed(BRAND.name),
                            )
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .text_size(px(13.0))
                                            .font_weight(FontWeight::SEMIBOLD),
                                    )
                                    .child(BRAND.name),
                            ),
                    )
                    .child(
                        Button::new()
                            .look(Look::new().w_full().justify_start())
                            .r#type("button")
                            .variant(ButtonVariant::Outline)
                            .on_click(move |_| on_new_session.call(()))
                            .child(PlusIcon::new())
                            .child("New session"),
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
                    .aria_label("Sessions")
                    .children(DAYS.into_iter().map(|day| {
                        DaySection::new(day, rows.clone(), motion)
                            .key(day.label())
                            .search(search.clone())
                            .active_id(active_id)
                            .on_open({
                                let on_open = on_open.clone();
                                move |event| on_open.call(event)
                            })
                    }))
                    .when(!has_match, |parent| {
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
                                        .child(format!("No session matches \"{trimmed_search}\"")),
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
