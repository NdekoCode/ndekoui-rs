use dioxus::prelude::*;
use ndekoui_dioxus::icons::ChevronDownIcon;
use ndekoui_dioxus::motion::{
    PresenceMode, PresenceMotion, PresenceRow, use_presence, use_presence_list, use_row_presence,
};
use ndekoui_dioxus::{cn, use_id, use_prefers_reduced_motion};

use crate::components::animated_size::{AnimatedSize, AnimatedSizeAs, SizeAxis};

use self::parts::comment_field::CommentField;
use self::parts::comment_model::{CommentItem, comment_of, draft_comment_of, reply_word_of};
use self::parts::comment_parts::{CommentBlock, TEXT_ACTION};
use self::parts::motion_parts::{Swap, height_presence_of};

const CHEVRON: &str = "size-3.5 transition-transform duration-200 ease-(--ease-out-strong)";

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

fn chevron_class_of(shows_replies: bool) -> String {
    if shows_replies {
        return cn(&[CHEVRON, "rotate-180"]);
    }
    CHEVRON.to_string()
}

fn reply_key_of(reply: &CommentItem) -> String {
    reply.id.clone()
}

#[component]
fn ReplyRow(reply: CommentItem, presence: PresenceRow, motion: PresenceMotion) -> Element {
    let presence = use_row_presence(presence, motion);
    rsx! {
        li {
            class: "overflow-hidden",
            style: presence.style(),
            "data-ndekoui-presence": presence.mark(),
            onmounted: move |mounted| presence.on_mounted(mounted),
            CommentBlock {
                comment: reply,
                avatar_class: "size-6 text-[9px]",
                class: "pt-3",
            }
        }
    }
}

/// A comment, its replies that fold away, and a field to answer it.
#[component]
fn ThreadView(thread: Thread) -> Element {
    let should_reduce_motion = use_prefers_reduced_motion();
    let motion = height_presence_of(should_reduce_motion());
    let first_replies = thread.replies.clone();
    let mut replies = use_signal(move || first_replies);
    let mut shows_replies = use_signal(|| true);
    let mut is_replying = use_signal(|| false);
    let replies_id = use_id();
    let reply_count = replies.read().len();
    let has_replies = reply_count > 0;
    let fold_label = fold_label_of(reply_count, shows_replies());
    let list = use_presence_list(&replies.read(), reply_key_of, PresenceMode::Sync);
    let rows = list.rows();
    let replies_presence = use_presence(shows_replies(), motion);
    let field_presence = use_presence(is_replying(), motion);
    let post_reply = move |body: String| {
        let reply = draft_comment_of(&body);
        replies.write().push(reply);
        shows_replies.set(true);
        is_replying.set(false);
    };
    rsx! {
        li { class: "py-3",
            CommentBlock { comment: thread.comment }
            div { class: "mt-1 flex items-center gap-3 ps-10",
                button {
                    r#type: "button",
                    aria_expanded: "{is_replying()}",
                    onclick: move |_| is_replying.set(true),
                    class: TEXT_ACTION,
                    "Reply"
                }
                if has_replies {
                    button {
                        r#type: "button",
                        aria_expanded: "{shows_replies()}",
                        aria_controls: "{replies_id}",
                        onclick: move |_| shows_replies.toggle(),
                        class: TEXT_ACTION,
                        ChevronDownIcon { class: chevron_class_of(shows_replies()) }
                        AnimatedSize { r#as: AnimatedSizeAs::Span, axis: SizeAxis::Width,
                            Swap { swap_key: fold_label.clone(), "{fold_label}" }
                        }
                    }
                }
            }
            div { id: "{replies_id}", class: "ps-10",
                if replies_presence.is_mounted() {
                    ul {
                        class: "overflow-hidden",
                        style: replies_presence.style(),
                        "data-ndekoui-presence": replies_presence.mark(),
                        onmounted: move |mounted| replies_presence.on_mounted(mounted),
                        for row in rows {
                            ReplyRow {
                                key: "{row.key}",
                                reply: row.item,
                                presence: row.presence,
                                motion,
                            }
                        }
                    }
                }
                if field_presence.is_mounted() {
                    div {
                        class: "-mx-1 overflow-hidden px-1 pb-1",
                        style: field_presence.style(),
                        "data-ndekoui-presence": field_presence.mark(),
                        onmounted: move |mounted| field_presence.on_mounted(mounted),
                        CommentField {
                            auto_focus: true,
                            placeholder: "Write a reply",
                            submit_label: "Reply",
                            on_submit: post_reply,
                            on_cancel: move |_| is_replying.set(false),
                            class: "pt-3",
                        }
                    }
                }
            }
        }
    }
}

/// Comment threads whose replies fold away, each with a field to answer it.
#[component]
pub fn Comment01() -> Element {
    let threads = threads();
    rsx! {
        section { aria_label: "Comments", class: "w-full max-w-md",
            h3 { class: "text-sm font-medium", "Comments" }
            ul { class: "mt-1",
                for thread in threads {
                    ThreadView { key: "{thread.comment.id}", thread }
                }
            }
        }
    }
}

/// The parts this component shares with others of its category.
pub mod parts;
