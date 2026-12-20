//! The post with pictures of ndekoui's Post card page, as
//! `app/docs/post-card/post-card-media.tsx` draws it.

use dioxus::prelude::*;

use crate::components::core::post_card::{PostAuthor, PostCard, PostCounts, PostMedia};

const COUNTS: PostCounts = PostCounts {
    replies: Some(1),
    reposts: Some(3),
    likes: Some(27),
    bookmarks: None,
    views: None,
};

const TEXT: &str =
    "Two mornings on the same ridge, one week apart. @tomas_i guessed the second one first.";

fn author() -> PostAuthor {
    PostAuthor {
        name: "Lea Moreau".to_string(),
        handle: "leamoreau".to_string(),
        avatar: None,
        verified: false,
    }
}

fn media() -> Vec<PostMedia> {
    let first = PostMedia {
        src: "/images/scenes/scene-02.svg".to_string(),
        alt: "Flat landscape of a ridge in early light".to_string(),
    };
    let second = PostMedia {
        src: "/images/scenes/scene-06.svg".to_string(),
        alt: "The same ridge a week later under a paler sky".to_string(),
    };
    vec![first, second]
}

#[component]
pub fn PostCardMedia() -> Element {
    rsx! {
        div { class: "flex w-full max-w-lg flex-col gap-2 p-4",
            p { class: "text-muted-foreground text-xs", "Fictional post, written for this example" }
            PostCard { author: author(), text: TEXT, date: "2026-09-02T06:15:00Z", media: media(), counts: COUNTS, href: "#" }
        }
    }
}
