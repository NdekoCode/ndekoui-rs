use gpui::Role;
use ndekoui_gpui::motion::{
    PresenceMode, PresenceMotion, PresenceRow, use_presence_list, use_row_presence,
};
use ndekoui_gpui::prelude::*;

use super::data::TaskComment;
use super::motion_parts::height_presence_of;
use super::work_glyphs::{CommentText, PersonAvatar};
use super::work_model::{actor_name_of, person_of, relative_time_of};

fn comment_key_of(comment: &TaskComment) -> String {
    comment.id.clone()
}

struct CommentRow {
    key: Key,
    comment: TaskComment,
    presence: PresenceRow,
    motion: PresenceMotion,
}

component!(CommentRow);

impl CommentRow {
    #[track_caller]
    pub fn new(comment: TaskComment, presence: PresenceRow, motion: PresenceMotion) -> Self {
        Self {
            key: Key::here(),
            comment,
            presence,
            motion,
        }
    }
}

impl RenderOnce for CommentRow {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            comment,
            presence,
            motion,
            ..
        } = self;

        let presence = use_row_presence(window, cx, presence, motion);
        let author = person_of(comment.author_id);
        let name = actor_name_of(comment.author_id);
        let time = relative_time_of(comment.at);
        div()
            .look(cn([Look::new().overflow_hidden(), presence.look()]))
            .child(
                div()
                    .look(Look::new().flex().gap_3().py_2())
                    .child(PersonAvatar::new(author).look(Look::new().size_7().text_size(px(10.0))))
                    .child(
                        div()
                            .look(Look::new().min_w_0().flex_1())
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .flex()
                                            .min_h_7()
                                            .items_center()
                                            .gap_1p5()
                                            .text_size(px(13.0)),
                                    )
                                    .child(
                                        div()
                                            .look(
                                                Look::new()
                                                    .truncate()
                                                    .font_weight(FontWeight::MEDIUM),
                                            )
                                            .child(name),
                                    )
                                    .child(
                                        div()
                                            .look(Look::new().text_color(theme().muted_foreground))
                                            .data("aria-hidden", true)
                                            .child("·"),
                                    )
                                    .child(
                                        div()
                                            .look(
                                                Look::new()
                                                    .text_color(theme().muted_foreground)
                                                    .flex_shrink_0()
                                                    .text_xs()
                                                    .line_height(rems(1.0))
                                                    .tabular(),
                                            )
                                            .child(time),
                                    ),
                            )
                            .child(CommentText::new().body(comment.body.clone())),
                    ),
            )
            .carried(presence)
    }
}

pub struct CommentPanel {
    key: Key,
    comments: Vec<TaskComment>,
}

component!(CommentPanel);

#[allow(dead_code)]
impl CommentPanel {
    #[track_caller]
    pub fn new(comments: Vec<TaskComment>) -> Self {
        Self {
            key: Key::here(),
            comments,
        }
    }
}

impl RenderOnce for CommentPanel {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self { comments, .. } = self;

        let should_reduce_motion = use_prefers_reduced_motion(window, cx);
        let motion = height_presence_of(should_reduce_motion());
        let is_empty = comments.is_empty();
        let list = use_presence_list(window, cx, &comments, comment_key_of, PresenceMode::Sync);
        let rows = list.rows();
        div()
            .when(is_empty, |parent| {
                parent.child(
                    div()
                        .look(
                            Look::new()
                                .text_color(theme().muted_foreground)
                                .py_4()
                                .text_center()
                                .text_size(px(13.0)),
                        )
                        .child("No comments yet. Write the first one below"),
                )
            })
            .child(
                div().look(Look::new()).role(Role::List).children(
                    rows.into_iter()
                        .map(|row| CommentRow::new(row.item, row.presence, motion).key(row.key)),
                ),
            )
    }
}
