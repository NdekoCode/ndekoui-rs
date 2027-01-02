use gpui::Role;
use ndekoui_gpui::html;
use ndekoui_gpui::icons::{HistoryIcon, PlusIcon};
use ndekoui_gpui::motion::{
    PresenceMode, PresenceMotion, PresenceRow, use_presence_list, use_row_presence,
};
use ndekoui_gpui::prelude::*;

use crate::components::lib::motion_presets::row_presence_of;
use crate::components::ui::button::{Button, ButtonVariant};
use crate::components::ui::company_mark::CompanyMark;

use super::data::{BRAND_NAME, DAYS, Day, PastSession, day_label_of};

fn row_look() -> Look {
    Look::new()
        .flex()
        .h_7()
        .w_full()
        .min_w_0()
        .cursor_pointer()
        .items_center()
        .gap_2()
        .rounded(theme().radius_md)
        .px_2()
        .text_left()
        .text_size(px(13.0))
        .font_weight(FontWeight::MEDIUM)
        .transition(Moves::COLORS, 150, Curve::Default)
        .hover(|look| look.bg(theme().foreground.opacity(0.05)))
        .focus_visible(|look| look.ring(px(3.0), theme().ring.opacity(0.25)).ring_inset())
}

fn sessions_of_day(sessions: &[PastSession], day: Day) -> Vec<PastSession> {
    let of_day = sessions.iter().filter(|session| session.day == day);
    of_day.cloned().collect()
}

fn session_id_of(session: &PastSession) -> String {
    session.id.clone()
}

struct SessionRow {
    key: Key,
    session: PastSession,
    presence: PresenceRow,
    motion: PresenceMotion,
    on_ask_again: EventHandler<String>,
}

component!(SessionRow);

impl SessionRow {
    #[track_caller]
    pub fn new(session: PastSession, presence: PresenceRow, motion: PresenceMotion) -> Self {
        Self {
            key: Key::here(),
            session,
            presence,
            motion,
            on_ask_again: Callback::new(|_| {}),
        }
    }

    pub fn on_ask_again(mut self, on_ask_again: impl Fn(String) + 'static) -> Self {
        self.on_ask_again = Callback::new(on_ask_again);
        self
    }
}

impl RenderOnce for SessionRow {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            session,
            presence,
            motion,
            on_ask_again,
            ..
        } = self;

        let presence = use_row_presence(window, cx, presence, motion);
        let label = format!("Ask again: {}", session.title);
        let prompt = session.prompt.clone();
        div()
            .look(cn([
                Look::new().mx_neg_1().overflow_hidden().px_1(),
                presence.look(),
            ]))
            .child(
                html::button()
                    .look(row_look())
                    .aria_label(label)
                    .on_click(move |_| on_ask_again.call(prompt.clone()))
                    .child(
                        HistoryIcon::new().look(
                            Look::new()
                                .text_color(theme().muted_foreground)
                                .size_4()
                                .flex_shrink_0(),
                        ),
                    )
                    .child(
                        div()
                            .look(Look::new().min_w_0().flex_1().truncate())
                            .child(session.title.clone()),
                    ),
            )
            .carried(presence)
    }
}

struct DaySection {
    key: Key,
    day: Day,
    sessions: Vec<PastSession>,
    motion: PresenceMotion,
    on_ask_again: EventHandler<String>,
}

component!(DaySection);

impl DaySection {
    #[track_caller]
    pub fn new(day: Day, sessions: Vec<PastSession>, motion: PresenceMotion) -> Self {
        Self {
            key: Key::here(),
            day,
            sessions,
            motion,
            on_ask_again: Callback::new(|_| {}),
        }
    }

    pub fn on_ask_again(mut self, on_ask_again: impl Fn(String) + 'static) -> Self {
        self.on_ask_again = Callback::new(on_ask_again);
        self
    }
}

impl RenderOnce for DaySection {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            day,
            sessions,
            motion,
            on_ask_again,
            ..
        } = self;

        let of_day = sessions_of_day(&sessions, day);
        let list = use_presence_list(window, cx, &of_day, session_id_of, PresenceMode::Sync);
        let rows = list.rows();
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
                    .child(day_label_of(day)),
            )
            .child(
                div()
                    .look(Look::new().flex().flex_col())
                    .role(Role::List)
                    .children(rows.into_iter().map(|row| {
                        SessionRow::new(row.item, row.presence, motion)
                            .key(row.key.clone())
                            .on_ask_again({
                                let on_ask_again = on_ask_again.clone();
                                move |event| on_ask_again.call(event)
                            })
                    })),
            )
    }
}

pub struct SessionSidebar {
    key: Key,
    sessions: Vec<PastSession>,
    on_new_session: EventHandler<()>,
    on_ask_again: EventHandler<String>,
}

component!(SessionSidebar);

#[allow(dead_code)]
impl SessionSidebar {
    #[track_caller]
    pub fn new(sessions: Vec<PastSession>) -> Self {
        Self {
            key: Key::here(),
            sessions,
            on_new_session: Callback::new(|_| {}),
            on_ask_again: Callback::new(|_| {}),
        }
    }

    pub fn on_new_session(mut self, on_new_session: impl Fn(()) + 'static) -> Self {
        self.on_new_session = Callback::new(on_new_session);
        self
    }

    pub fn on_ask_again(mut self, on_ask_again: impl Fn(String) + 'static) -> Self {
        self.on_ask_again = Callback::new(on_ask_again);
        self
    }
}

impl RenderOnce for SessionSidebar {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            sessions,
            on_new_session,
            on_ask_again,
            ..
        } = self;

        let should_reduce_motion = use_prefers_reduced_motion(window, cx);
        let motion = row_presence_of(should_reduce_motion());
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
                            .on_click(move |_| on_new_session.call(()))
                            .child(PlusIcon::new())
                            .child("New session"),
                    ),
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
                    .aria_label("Recent sessions")
                    .children(DAYS.into_iter().map(|day| {
                        DaySection::new(day, sessions.clone(), motion)
                            .key(day_label_of(day))
                            .on_ask_again({
                                let on_ask_again = on_ask_again.clone();
                                move |event| on_ask_again.call(event)
                            })
                    })),
            )
    }
}
