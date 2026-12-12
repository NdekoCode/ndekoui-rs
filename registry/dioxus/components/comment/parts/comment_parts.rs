use dioxus::prelude::*;
use ndekoui_dioxus::cn;

use crate::components::ui::avatar::Avatar;

use super::comment_model::{CommentItem, segments_of};
use super::people::{Person, actor_name_of, person_of};
use super::time::relative_time_of;

pub const MENTION_CHIP: &str =
    "rounded-[4px] bg-primary/10 px-0.5 font-medium text-primary-ink dark:bg-primary/20";

pub const TEXT_ACTION: &str = "text-muted-foreground hover:text-foreground focus-visible:ring-ring/25 inline-flex h-6 cursor-pointer items-center gap-1 rounded-md text-xs font-medium transition-colors outline-none focus-visible:ring-[3px]";

const COMMENT_TEXT: &str = "text-[13px] leading-5 [overflow-wrap:anywhere] whitespace-pre-wrap";

#[component]
pub fn PersonAvatar(person: Person, #[props(default)] class: &'static str) -> Element {
    let classes = cn(&["size-7 text-[10px]", class]);
    rsx! {
        Avatar { class: classes, seed: person.name }
    }
}

/// A comment's words, with each mention of a known person drawn as a
/// tinted chip.
#[component]
pub fn CommentText(#[props(into)] body: String, #[props(default)] class: &'static str) -> Element {
    let segments = segments_of(&body);
    let classes = cn(&[COMMENT_TEXT, class]);
    rsx! {
        p { class: classes,
            for (index, segment) in segments.iter().enumerate() {
                if segment.is_mention {
                    span { key: "{index}-{segment.text}", class: MENTION_CHIP, "{segment.text}" }
                } else {
                    span { key: "{index}-{segment.text}", "{segment.text}" }
                }
            }
        }
    }
}

/// The author's name and how long ago they wrote, then `children`.
#[component]
pub fn CommentMeta(comment: CommentItem, children: Option<Element>) -> Element {
    rsx! {
        p { class: "flex min-w-0 items-baseline gap-1.5 text-[13px]",
            span { class: "truncate font-medium", {actor_name_of(comment.author_id)} }
            span { aria_hidden: "true", class: "text-muted-foreground", "·" }
            time {
                datetime: comment.at,
                class: "text-muted-foreground shrink-0 text-xs tabular-nums",
                {relative_time_of(comment.at)}
            }
            {children}
        }
    }
}

/// Avatar, author and time, then the words aligned under the name.
/// `children` replaces the words.
#[component]
pub fn CommentBlock(
    comment: CommentItem,
    #[props(default)] avatar_class: &'static str,
    meta: Option<Element>,
    actions: Option<Element>,
    #[props(default)] class: &'static str,
    children: Option<Element>,
) -> Element {
    let classes = cn(&["flex gap-3", class]);
    let person = person_of(comment.author_id);
    let body = comment.body.clone();
    rsx! {
        div { class: classes,
            PersonAvatar { person, class: avatar_class }
            div { class: "min-w-0 flex-1",
                div { class: "flex min-h-7 items-center justify-between gap-2",
                    CommentMeta { comment, {meta} }
                    {actions}
                }
                if let Some(children) = children {
                    {children}
                } else {
                    CommentText { body }
                }
            }
        }
    }
}
