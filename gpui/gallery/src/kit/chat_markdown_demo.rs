use ndekoui_gpui::prelude::*;

use crate::components::ui::chat_markdown::Markdown;

const RELEASE_NOTES: &str = "### Release 2.4\n\nThree changes reach the public API:\n\n- **Pagination** on `/documents` uses a `cursor`\n- Workspace tokens get 120 requests a minute\n- `DELETE /comments/{id}` is new\n\n```ts\nconst page = await atlas.documents.list({ cursor: next });\n```";

pub struct MarkdownDemo {
    key: Key,
}

component!(MarkdownDemo);
ndekoui_gpui::default_new!(MarkdownDemo);

#[allow(dead_code)]
impl MarkdownDemo {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for MarkdownDemo {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        Markdown::new()
            .look(Look::new().w_full().max_w(rems(28.0)))
            .text(RELEASE_NOTES)
    }
}
