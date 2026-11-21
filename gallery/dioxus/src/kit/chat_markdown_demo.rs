//! The demo of chat-markdown, as `app/kit/_demos/chat-demos.tsx` draws it in
//! ndekoui.

use dioxus::prelude::*;

use crate::components::ui::chat_markdown::Markdown;

const RELEASE_NOTES: &str = "### Release 2.4\n\nThree changes reach the public API:\n\n- **Pagination** on `/documents` uses a `cursor`\n- Workspace tokens get 120 requests a minute\n- `DELETE /comments/{id}` is new\n\n```ts\nconst page = await atlas.documents.list({ cursor: next });\n```";

/// Release notes with a heading, a list and a block of code.
#[component]
pub fn MarkdownDemo() -> Element {
    rsx! {
        Markdown { class: "w-full max-w-md", text: RELEASE_NOTES }
    }
}

/// Draws the demo in the catalogue.
pub fn render() -> Element {
    rsx! {
        MarkdownDemo {}
    }
}
