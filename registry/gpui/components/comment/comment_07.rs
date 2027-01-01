use gpui::Role;
use ndekoui_gpui::html;
use ndekoui_gpui::motion::{
    PresenceMode, PresenceMotion, PresenceRow, use_presence_list, use_row_presence,
};
use ndekoui_gpui::prelude::*;

use crate::components::ui::animated_size::{AnimatedSize, AnimatedSizeAs, SizeAxis};
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};

use super::parts::comment_model::{CommentItem, comment_of, comment_word_of};
use super::parts::comment_parts::CommentBlock;
use super::parts::motion_parts::{Swap, height_presence_of};

const LAST_READ_AT: &str = "2026-11-05T09:30:00";

fn row_look() -> Look {
    Look::new()
        .mx_neg_2()
        .mb_1()
        .rounded(theme().radius_lg)
        .px_2()
        .py_2()
        .transition(Moves::COLORS, 300, Curve::Default)
}

fn unread_row_look() -> Look {
    Look::new()
        .bg(theme().primary.opacity(0.05))
        .dark(|look| look.bg(theme().primary.opacity(0.08)))
}

fn comments() -> Vec<CommentItem> {
    vec![
        comment_of(
            "u1",
            "sana",
            "2026-11-05T08:55:00",
            "I put the column picker behind a setting for now.",
        ),
        comment_of(
            "u2",
            "leo",
            "2026-11-05T09:12:00",
            "Thanks, I will turn it on for the billing team only.",
        ),
        comment_of(
            "u3",
            "tomas",
            "2026-11-05T10:05:00",
            "@Amara Okafor the time zone fix is in review. Dates now follow the account setting.",
        ),
        comment_of(
            "u4",
            "mei",
            "2026-11-05T10:40:00",
            "The download button is in. It reads the range from the filter above the table.",
        ),
    ]
}

#[derive(Clone, PartialEq)]
enum Row {
    Marker(usize),
    Comment(CommentItem),
}

fn is_after(at: &str, reference: &str) -> bool {
    at > reference
}

fn read_state_key_of(has_unread: bool) -> String {
    if has_unread {
        return "unread".to_string();
    }
    "read".to_string()
}

fn unread_of(last_read_at: &str) -> Vec<CommentItem> {
    let mut unread = comments();
    unread.retain(|comment| is_after(comment.at, last_read_at));
    unread
}

fn rows_of(last_read_at: &str) -> Vec<Row> {
    let unread = unread_of(last_read_at);
    let unread_count = unread.len();
    let first_unread_id = unread.first().map(|comment| comment.id.clone());
    let mut rows = Vec::new();
    for comment in comments() {
        let is_first_unread = first_unread_id.as_ref() == Some(&comment.id);
        if is_first_unread {
            rows.push(Row::Marker(unread_count));
        }
        rows.push(Row::Comment(comment));
    }
    rows
}

fn latest_at() -> &'static str {
    let all = comments();
    let latest = all.last();
    latest.map_or(LAST_READ_AT, |comment| comment.at)
}

fn row_key_of(row: &Row) -> String {
    match row {
        Row::Marker(_) => "new-marker".to_string(),
        Row::Comment(comment) => comment.id.clone(),
    }
}

fn row_look_of(is_unread: bool) -> Look {
    if is_unread {
        return cn([row_look(), unread_row_look()]);
    }
    row_look()
}

struct NewMarker {
    key: Key,
    count: usize,
    presence: PresenceRow,
    motion: PresenceMotion,
}

component!(NewMarker);

impl NewMarker {
    #[track_caller]
    pub fn new(presence: PresenceRow, motion: PresenceMotion) -> Self {
        Self {
            key: Key::here(),
            count: 0,
            presence,
            motion,
        }
    }

    pub fn count(mut self, count: usize) -> Self {
        self.count = count;
        self
    }
}

impl RenderOnce for NewMarker {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            count,
            presence,
            motion,
            ..
        } = self;

        let presence = use_row_presence(window, cx, presence, motion);
        div()
            .look(cn([Look::new().overflow_hidden(), presence.look()]))
            .child(
                div()
                    .look(Look::new().flex().items_center().gap_2().pt_1().pb_2())
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .bg(theme().primary.opacity(0.1))
                                    .text_color(theme().primary_ink)
                                    .flex()
                                    .h_5()
                                    .items_center()
                                    .rounded_full()
                                    .px_2()
                                    .text_xs()
                                    .line_height(rems(1.0))
                                    .font_weight(FontWeight::MEDIUM)
                                    .tabular()
                                    .dark(|look| look.bg(theme().primary.opacity(0.2))),
                            )
                            .child(format!("{count} new")),
                    )
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .text_color(theme().muted_foreground)
                                    .text_xs()
                                    .line_height(rems(1.0)),
                            )
                            .child("since your last visit"),
                    ),
            )
            .carried(presence)
    }
}

struct CommentRow {
    key: Key,
    comment: CommentItem,
    is_unread: bool,
}

component!(CommentRow);

impl CommentRow {
    #[track_caller]
    pub fn new(comment: CommentItem) -> Self {
        Self {
            key: Key::here(),
            comment,
            is_unread: false,
        }
    }

    pub fn is_unread(mut self, is_unread: bool) -> Self {
        self.is_unread = is_unread;
        self
    }
}

impl RenderOnce for CommentRow {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self {
            comment, is_unread, ..
        } = self;

        div()
            .look(row_look_of(is_unread))
            .child(CommentBlock::new(comment))
            .when(is_unread, |parent| {
                parent.child(div().look(Look::new().sr_only()).child("Unread"))
            })
    }
}

pub struct Comment07 {
    key: Key,
}

component!(Comment07);
ndekoui_gpui::default_new!(Comment07);

#[allow(dead_code)]
impl Comment07 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Comment07 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let last_read_at = use_signal(window, cx, || LAST_READ_AT);
        let should_reduce_motion = use_prefers_reduced_motion(window, cx);
        let motion = height_presence_of(should_reduce_motion());
        let read_at = last_read_at();
        let unread_count = unread_of(read_at).len();
        let has_unread = unread_count > 0;
        let word = comment_word_of(unread_count);
        let rows = rows_of(read_at);
        let list = use_presence_list(window, cx, &rows, row_key_of, PresenceMode::Sync);
        let shown_rows = list.rows();
        let total = comments().len();
        div()
            .look(Look::new().w_full().max_w(rems(28.0)))
            .role(Role::Region)
            .aria_label("Comments")
            .child(
                div()
                    .look(
                        Look::new()
                            .flex()
                            .min_h_8()
                            .items_center()
                            .justify_between()
                            .gap_3(),
                    )
                    .child(
                        html::inline()
                            .look(
                                Look::new()
                                    .text_sm()
                                    .line_height(rems(1.25))
                                    .font_weight(FontWeight::MEDIUM),
                            )
                            .child("Comments ")
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .text_color(theme().muted_foreground)
                                            .font_weight(FontWeight::NORMAL)
                                            .tabular(),
                                    )
                                    .child(total.to_string()),
                            ),
                    )
                    .child(
                        AnimatedSize::new()
                            .r#as(AnimatedSizeAs::Span)
                            .axis(SizeAxis::Width)
                            .child(Swap::new().swap_key(read_state_key_of(has_unread)).content(
                                move || {
                                    if has_unread {
                                        Button::new()
                                            .variant(ButtonVariant::Ghost)
                                            .size(ButtonSize::Sm)
                                            .on_click({
                                                let last_read_at = last_read_at.clone();
                                                move |_| last_read_at.set(latest_at())
                                            })
                                            .child(format!("Mark {unread_count} {word} as read"))
                                            .into_any_element()
                                    } else {
                                        div()
                                            .look(
                                                Look::new()
                                                    .text_color(theme().muted_foreground)
                                                    .flex()
                                                    .h_7()
                                                    .items_center()
                                                    .text_xs()
                                                    .line_height(rems(1.0)),
                                            )
                                            .role(Role::Status)
                                            .child("All caught up")
                                            .into_any_element()
                                    }
                                },
                            )),
                    ),
            )
            .child(div().look(Look::new().mt_2()).role(Role::List).children(
                shown_rows.into_iter().map(|row| {
                    match row.item {
                        Row::Marker(count) => NewMarker::new(row.presence, motion)
                            .key(row.key.clone())
                            .count(count)
                            .into_any_element(),
                        Row::Comment(comment) => CommentRow::new(comment.clone())
                            .key(row.key.clone())
                            .is_unread(is_after(comment.at, read_at))
                            .into_any_element(),
                    }
                }),
            ))
    }
}
