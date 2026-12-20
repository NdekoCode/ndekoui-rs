//! The written post of ndekoui's Post card page, as
//! `app/docs/post-card/post-card-text.tsx` draws it.

use leptos::prelude::*;

use crate::components::core::post_card::{PostAuthor, PostCard, PostCounts};

const COUNTS: PostCounts = PostCounts {
    replies: Some(18),
    reposts: Some(41),
    likes: Some(362),
    bookmarks: Some(57),
    views: Some(12_480),
};

const TEXT: &str = "Shipped dark mode for the planner today. The trick was keeping every grey as a share of the text colour, so one hover works on the page and on a card.\n\nNotes in #design-systems if you want them.";

fn author() -> PostAuthor {
    PostAuthor {
        name: "Amani Diallo".to_string(),
        handle: "amani_builds".to_string(),
        avatar: None,
        verified: true,
    }
}

#[component]
pub fn PostCardText() -> impl IntoView {
    view! {
        <div class="flex w-full max-w-lg flex-col gap-2 p-4">
            <p class="text-muted-foreground text-xs">"Fictional post, written for this example"</p>
            <PostCard author=author() text=TEXT date="2026-10-14T09:42:00Z" counts=COUNTS />
        </div>
    }
}
