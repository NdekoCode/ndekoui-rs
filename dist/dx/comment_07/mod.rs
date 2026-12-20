use dioxus::prelude::*;
use ndekoui_dioxus::motion::{
    PresenceMode, PresenceMotion, PresenceRow, use_presence_list, use_row_presence,
};
use ndekoui_dioxus::{cn, use_prefers_reduced_motion};

use crate::components::animated_size::{AnimatedSize, AnimatedSizeAs, SizeAxis};
use crate::components::button::{Button, ButtonSize, ButtonVariant};

use self::parts::comment_model::{CommentItem, comment_of, comment_word_of};
use self::parts::comment_parts::CommentBlock;
use self::parts::motion_parts::{Swap, height_presence_of};

const LAST_READ_AT: &str = "2026-11-05T09:30:00";

const ROW: &str = "-mx-2 mb-1 rounded-lg px-2 py-2 transition-colors duration-300";

const UNREAD_ROW: &str = "bg-primary/[0.05] dark:bg-primary/[0.08]";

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

/// A row of the list: the marker before the first unread comment, or a
/// comment.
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

/// When the newest comment was written.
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

fn row_class_of(is_unread: bool) -> String {
    if is_unread {
        return cn(&[ROW, UNREAD_ROW]);
    }
    ROW.to_string()
}

#[component]
fn NewMarker(count: usize, presence: PresenceRow, motion: PresenceMotion) -> Element {
    let presence = use_row_presence(presence, motion);
    rsx! {
        li {
            class: "overflow-hidden",
            style: presence.style(),
            "data-ndekoui-presence": presence.mark(),
            onmounted: move |mounted| presence.on_mounted(mounted),
            p { class: "flex items-center gap-2 pt-1 pb-2",
                span { class: "bg-primary/10 text-primary-ink dark:bg-primary/20 inline-flex h-5 items-center rounded-full px-2 text-xs font-medium tabular-nums",
                    "{count} new"
                }
                span { class: "text-muted-foreground text-xs", "since your last visit" }
            }
        }
    }
}

#[component]
fn CommentRow(comment: CommentItem, is_unread: bool) -> Element {
    rsx! {
        li { class: row_class_of(is_unread),
            CommentBlock { comment }
            if is_unread {
                span { class: "sr-only", "Unread" }
            }
        }
    }
}

/// Comments with the unread ones tinted under a "new" marker, and a button
/// that marks them all as read.
#[component]
pub fn Comment07() -> Element {
    let mut last_read_at = use_signal(|| LAST_READ_AT);
    let should_reduce_motion = use_prefers_reduced_motion();
    let motion = height_presence_of(should_reduce_motion());
    let read_at = last_read_at();
    let unread_count = unread_of(read_at).len();
    let has_unread = unread_count > 0;
    let word = comment_word_of(unread_count);
    let rows = rows_of(read_at);
    let list = use_presence_list(&rows, row_key_of, PresenceMode::Sync);
    let shown_rows = list.rows();
    let total = comments().len();
    rsx! {
        section { aria_label: "Comments", class: "w-full max-w-md",
            header { class: "flex min-h-8 items-center justify-between gap-3",
                h3 { class: "text-sm font-medium",
                    "Comments "
                    span { class: "text-muted-foreground font-normal tabular-nums", "{total}" }
                }
                AnimatedSize { r#as: AnimatedSizeAs::Span, axis: SizeAxis::Width,
                    Swap { swap_key: read_state_key_of(has_unread),
                        if has_unread {
                            Button {
                                variant: ButtonVariant::Ghost,
                                size: ButtonSize::Sm,
                                onclick: move |_| last_read_at.set(latest_at()),
                                "Mark {unread_count} {word} as read"
                            }
                        } else {
                            span {
                                role: "status",
                                class: "text-muted-foreground inline-flex h-7 items-center text-xs",
                                "All caught up"
                            }
                        }
                    }
                }
            }
            ul { class: "mt-2",
                for row in shown_rows {
                    {
                        match row.item {
                            Row::Marker(count) => rsx! {
                                NewMarker {
                                    key: "{row.key}",
                                    count,
                                    presence: row.presence,
                                    motion,
                                }
                            },
                            Row::Comment(comment) => rsx! {
                                CommentRow { key: "{row.key}", is_unread: is_after(comment.at, read_at), comment }
                            },
                        }
                    }
                }
            }
        }
    }
}

/// The parts this component shares with others of its category.
pub mod parts;
