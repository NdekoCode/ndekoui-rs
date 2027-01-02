use ndekoui_gpui::prelude::*;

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

pub struct PostCardText {
    key: Key,
}

component!(PostCardText);
ndekoui_gpui::default_new!(PostCardText);

#[allow(dead_code)]
impl PostCardText {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for PostCardText {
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
                    .date("2026-10-14T09:42:00Z")
                    .counts(COUNTS),
            )
    }
}
