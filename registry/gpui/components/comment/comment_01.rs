use gpui::Role;
use ndekoui_gpui::html;
use ndekoui_gpui::icons::ChevronDownIcon;
use ndekoui_gpui::motion::{
    PresenceMode, PresenceMotion, PresenceRow, use_presence, use_presence_list, use_row_presence,
};
use ndekoui_gpui::prelude::*;

use crate::components::ui::animated_size::{AnimatedSize, AnimatedSizeAs, SizeAxis};

use super::parts::comment_field::CommentField;
use super::parts::comment_model::{CommentItem, comment_of, draft_comment_of, reply_word_of};
use super::parts::comment_parts::{CommentBlock, text_action_look};
use super::parts::motion_parts::{Swap, height_presence_of};

fn chevron_look() -> Look {
    Look::new()
        .size_3p5()
        .transition(Moves::MOVE, 200, Curve::OutStrong)
}

#[derive(Clone, PartialEq)]
struct Thread {
    comment: CommentItem,
    replies: Vec<CommentItem>,
}

fn threads() -> Vec<Thread> {
    let first = Thread {
        comment: comment_of(
            "c1",
            "sana",
            "2026-11-05T08:40:00",
            "Should the export include voided invoices? Finance filters them out by hand today.",
        ),
        replies: vec![
            comment_of(
                "c2",
                "leo",
                "2026-11-05T09:05:00",
                "I would keep them with a Status column, so the totals still match the ledger.",
            ),
            comment_of(
                "c3",
                "tomas",
                "2026-11-05T09:22:00",
                "Agreed. @Sana Iqbal can you confirm with finance before Léo adds the column?",
            ),
        ],
    };
    let second = Thread {
        comment: comment_of(
            "c4",
            "mei",
            "2026-11-05T10:10:00",
            "The download button can sit next to the date filter, since it reads the same range.",
        ),
        replies: Vec::new(),
    };
    vec![first, second]
}

fn fold_label_of(count: usize, shows_replies: bool) -> String {
    let word = reply_word_of(count);
    if shows_replies {
        return format!("Hide {word}");
    }
    format!("Show {count} {word}")
}

fn chevron_look_of(shows_replies: bool) -> Look {
    if shows_replies {
        return cn([chevron_look(), Look::new().rotate(180.0)]);
    }
    chevron_look()
}

fn reply_key_of(reply: &CommentItem) -> String {
    reply.id.clone()
}

struct ReplyRow {
    key: Key,
    reply: CommentItem,
    presence: PresenceRow,
    motion: PresenceMotion,
}

component!(ReplyRow);

impl ReplyRow {
    #[track_caller]
    pub fn new(reply: CommentItem, presence: PresenceRow, motion: PresenceMotion) -> Self {
        Self {
            key: Key::here(),
            reply,
            presence,
            motion,
        }
    }
}

impl RenderOnce for ReplyRow {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            reply,
            presence,
            motion,
            ..
        } = self;

        let presence = use_row_presence(window, cx, presence, motion);
        div()
            .look(cn([Look::new().overflow_hidden(), presence.look()]))
            .child(
                CommentBlock::new(reply)
                    .look(Look::new().pt_3())
                    .avatar_look(Look::new().size_6().text_size(px(9.0))),
            )
            .carried(presence)
    }
}

struct ThreadView {
    key: Key,
    thread: Thread,
}

component!(ThreadView);

impl ThreadView {
    #[track_caller]
    pub fn new(thread: Thread) -> Self {
        Self {
            key: Key::here(),
            thread,
        }
    }
}

impl RenderOnce for ThreadView {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self { thread, .. } = self;

        let should_reduce_motion = use_prefers_reduced_motion(window, cx);
        let motion = height_presence_of(should_reduce_motion());
        let first_replies = thread.replies.clone();
        let replies = use_signal(window, cx, move || first_replies);
        let shows_replies = use_signal(window, cx, || true);
        let is_replying = use_signal(window, cx, || false);
        let reply_count = replies.read().len();
        let has_replies = reply_count > 0;
        let fold_label = fold_label_of(reply_count, shows_replies());
        let list = use_presence_list(
            window,
            cx,
            &replies.read(),
            reply_key_of,
            PresenceMode::Sync,
        );
        let rows = list.rows();
        let replies_presence = use_presence(window, cx, shows_replies(), motion);
        let field_presence = use_presence(window, cx, is_replying(), motion);
        let post_reply = {
            let is_replying = is_replying.clone();
            let shows_replies = shows_replies.clone();
            move |body: String| {
                let reply = draft_comment_of(&body);
                replies.write().push(reply);
                shows_replies.set(true);
                is_replying.set(false);
            }
        };
        div()
            .look(Look::new().py_3())
            .child(CommentBlock::new(thread.comment))
            .child(
                div()
                    .look(Look::new().mt_1().flex().items_center().gap_3().pl_10())
                    .child(
                        html::button()
                            .look(text_action_look())
                            .aria_expanded(is_replying())
                            .on_click({
                                let is_replying = is_replying.clone();
                                move |_| is_replying.set(true)
                            })
                            .child("Reply"),
                    )
                    .when(has_replies, |parent| {
                        parent.child(
                            html::button()
                                .look(text_action_look())
                                .aria_expanded(shows_replies())
                                .on_click({
                                    let shows_replies = shows_replies.clone();
                                    move |_| shows_replies.toggle()
                                })
                                .child(
                                    ChevronDownIcon::new().look(chevron_look_of(shows_replies())),
                                )
                                .child(
                                    AnimatedSize::new()
                                        .r#as(AnimatedSizeAs::Span)
                                        .axis(SizeAxis::Width)
                                        .child(
                                            Swap::new()
                                                .swap_key(fold_label.clone())
                                                .content(move || fold_label.clone()),
                                        ),
                                ),
                        )
                    }),
            )
            .child(
                div()
                    .look(Look::new().pl_10())
                    .when(replies_presence.is_mounted(), |parent| {
                        parent.child(
                            div()
                                .look(cn([Look::new().overflow_hidden(), replies_presence.look()]))
                                .role(Role::List)
                                .children(rows.into_iter().map(|row| {
                                    ReplyRow::new(row.item, row.presence, motion)
                                        .key(row.key.clone())
                                }))
                                .carried(replies_presence),
                        )
                    })
                    .when(field_presence.is_mounted(), |parent| {
                        parent.child(
                            div()
                                .look(cn([
                                    Look::new().mx_neg_1().overflow_hidden().px_1().pb_1(),
                                    field_presence.look(),
                                ]))
                                .child(
                                    CommentField::new()
                                        .look(Look::new().pt_3())
                                        .auto_focus(true)
                                        .placeholder("Write a reply")
                                        .submit_label("Reply")
                                        .on_submit(post_reply)
                                        .on_cancel(move |_| is_replying.set(false)),
                                )
                                .carried(field_presence),
                        )
                    }),
            )
    }
}

pub struct Comment01 {
    key: Key,
}

component!(Comment01);
ndekoui_gpui::default_new!(Comment01);

#[allow(dead_code)]
impl Comment01 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Comment01 {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let threads = threads();
        div()
            .look(Look::new().w_full().max_w(rems(28.0)))
            .role(Role::Region)
            .aria_label("Comments")
            .child(
                div()
                    .look(
                        Look::new()
                            .text_sm()
                            .line_height(rems(1.25))
                            .font_weight(FontWeight::MEDIUM),
                    )
                    .child("Comments"),
            )
            .child(
                div().look(Look::new().mt_1()).role(Role::List).children(
                    threads.into_iter().map(|thread| {
                        ThreadView::new(thread.clone()).key(thread.comment.id.clone())
                    }),
                ),
            )
    }
}
