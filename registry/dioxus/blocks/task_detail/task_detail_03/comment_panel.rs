use dioxus::prelude::*;
use ndekoui_dioxus::motion::{
    PresenceMode, PresenceMotion, PresenceRow, use_presence_list, use_row_presence,
};
use ndekoui_dioxus::use_prefers_reduced_motion;

use super::data::TaskComment;
use super::motion_parts::height_presence_of;
use super::work_glyphs::{CommentText, PersonAvatar};
use super::work_model::{actor_name_of, person_of, relative_time_of};

fn comment_key_of(comment: &TaskComment) -> String {
    comment.id.clone()
}

/// A comment: its author's face, name, time and words.
#[component]
fn CommentRow(comment: TaskComment, presence: PresenceRow, motion: PresenceMotion) -> Element {
    let presence = use_row_presence(presence, motion);
    let author = person_of(comment.author_id);
    let name = actor_name_of(comment.author_id);
    let time = relative_time_of(comment.at);
    rsx! {
        li {
            class: "overflow-hidden",
            style: presence.style(),
            "data-ndekoui-presence": presence.mark(),
            onmounted: move |event| presence.on_mounted(event),
            div { class: "flex gap-3 py-2",
                PersonAvatar { person: author, class: "size-7 text-[10px]" }
                div { class: "min-w-0 flex-1",
                    p { class: "flex min-h-7 items-center gap-1.5 text-[13px]",
                        span { class: "truncate font-medium", "{name}" }
                        span {
                            aria_hidden: "true",
                            class: "text-muted-foreground",
                            "·"
                        }
                        time {
                            datetime: "{comment.at}",
                            class: "text-muted-foreground shrink-0 text-xs tabular-nums",
                            "{time}"
                        }
                    }
                    CommentText { body: comment.body.clone() }
                }
            }
        }
    }
}

/// The task's comments, each new one opening in place.
#[component]
pub fn CommentPanel(comments: Vec<TaskComment>) -> Element {
    let should_reduce_motion = use_prefers_reduced_motion();
    let motion = height_presence_of(should_reduce_motion());
    let is_empty = comments.is_empty();
    let list = use_presence_list(&comments, comment_key_of, PresenceMode::Sync);
    let rows = list.rows();
    rsx! {
        div {
            if is_empty {
                p { class: "text-muted-foreground py-4 text-center text-[13px]",
                    "No comments yet. Write the first one below"
                }
            }
            ul {
                for row in rows {
                    CommentRow {
                        key: "{row.key}",
                        comment: row.item,
                        presence: row.presence,
                        motion,
                    }
                }
            }
        }
    }
}
