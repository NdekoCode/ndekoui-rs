use ndekoui_gpui::prelude::*;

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

pub struct PostCardMedia {
    key: Key,
}

component!(PostCardMedia);
ndekoui_gpui::default_new!(PostCardMedia);

#[allow(dead_code)]
impl PostCardMedia {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for PostCardMedia {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        div()
            .look(
                Look::new()
                    .flex()
                    .w_full()
                    .max_w(rems(32.0))
                    .flex_col()
                    .gap_2()
                    .p_4(),
            )
            .child(
                div()
                    .look(
                        Look::new()
                            .text_color(theme().muted_foreground)
                            .text_xs()
                            .line_height(rems(1.0)),
                    )
                    .child("Fictional post, written for this example"),
            )
            .child(
                PostCard::new()
                    .author(author())
                    .text(TEXT)
                    .date("2026-09-02T06:15:00Z")
                    .media(media())
                    .counts(COUNTS)
                    .href("#"),
            )
    }
}
