use leptos::prelude::*;
use ndekoui_leptos::cn;

use crate::components::ui::avatar::Avatar;

use super::comment_model::{CommentItem, Segment, segments_of};
use super::people::{Person, actor_name_of, person_of};
use super::time::relative_time_of;

pub const MENTION_CHIP: &str =
    "rounded-[4px] bg-primary/10 px-0.5 font-medium text-primary-ink dark:bg-primary/20";

pub const TEXT_ACTION: &str = "text-muted-foreground hover:text-foreground focus-visible:ring-ring/25 inline-flex h-6 cursor-pointer items-center gap-1 rounded-md text-xs font-medium transition-colors outline-none focus-visible:ring-[3px]";

const COMMENT_TEXT: &str = "text-[13px] leading-5 [overflow-wrap:anywhere] whitespace-pre-wrap";

#[component]
pub fn PersonAvatar(person: Person, #[prop(optional)] class: &'static str) -> impl IntoView {
    let classes = cn(&["size-7 text-[10px]", class]);
    view! { <Avatar class=classes seed=person.name /> }
}

fn segment_view_of(segment: Segment) -> AnyView {
    if segment.is_mention {
        return view! { <span class=MENTION_CHIP>{segment.text}</span> }.into_any();
    }
    view! { <span>{segment.text}</span> }.into_any()
}

/// A comment's words, with each mention of a known person drawn as a
/// tinted chip.
#[component]
pub fn CommentText(
    #[prop(into)] body: String,
    #[prop(optional)] class: &'static str,
) -> impl IntoView {
    let segments = segments_of(&body);
    let classes = cn(&[COMMENT_TEXT, class]);
    let pieces = segments.into_iter().map(segment_view_of).collect_view();
    view! { <p class=classes>{pieces}</p> }
}

/// The author's name and how long ago they wrote, then `children`.
#[component]
pub fn CommentMeta(
    comment: CommentItem,
    #[prop(optional)] children: Option<Children>,
) -> impl IntoView {
    let extra = children.map(|children| children());
    view! {
        <p class="flex min-w-0 items-baseline gap-1.5 text-[13px]">
            <span class="truncate font-medium">{actor_name_of(comment.author_id)}</span>
            <span aria-hidden="true" class="text-muted-foreground">
                "·"
            </span>
            <time datetime=comment.at class="text-muted-foreground shrink-0 text-xs tabular-nums">
                {relative_time_of(comment.at)}
            </time>
            {extra}
        </p>
    }
}

/// The caller's content, or the comment's own words.
fn content_of(children: Option<Children>, body: String) -> AnyView {
    if let Some(children) = children {
        return children();
    }
    view! { <CommentText body=body /> }.into_any()
}

/// Avatar, author and time, then the words aligned under the name.
/// `children` replaces the words.
#[component]
pub fn CommentBlock(
    comment: CommentItem,
    #[prop(optional)] avatar_class: &'static str,
    #[prop(optional, into)] meta: Option<ViewFn>,
    #[prop(optional, into)] actions: Option<ViewFn>,
    #[prop(optional)] class: &'static str,
    #[prop(optional)] children: Option<Children>,
) -> impl IntoView {
    let classes = cn(&["flex gap-3", class]);
    let person = person_of(comment.author_id);
    let body = comment.body.clone();
    let meta_view = meta.map(|meta| meta.run());
    let actions_view = actions.map(|actions| actions.run());
    let content = content_of(children, body);
    view! {
        <div class=classes>
            <PersonAvatar person=person class=avatar_class />
            <div class="min-w-0 flex-1">
                <div class="flex min-h-7 items-center justify-between gap-2">
                    <CommentMeta comment=comment>{meta_view}</CommentMeta>
                    {actions_view}
                </div>
                {content}
            </div>
        </div>
    }
}
