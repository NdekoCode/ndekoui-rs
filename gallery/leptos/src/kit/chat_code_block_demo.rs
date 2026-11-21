//! The demo of chat-code-block, as `app/kit/_demos/chat-demos.tsx` draws it
//! in ndekoui.

use leptos::prelude::*;

use crate::components::ui::chat_code_block::{
    CodeBlock, CodeBlockCode, CodeBlockCopyButton, CodeBlockGroup, CodeBlockLanguage,
};

const SDK_SNIPPET: &str = "import { Atlas } from '@atlas/sdk';\n\nconst atlas = new Atlas({ token: process.env.ATLAS_TOKEN });\n\nconst tasks = await atlas.tasks.list({ project: 'website-redesign' });";

/// A snippet of the SDK with its language and a copy button.
#[component]
pub fn CodeBlockDemo() -> impl IntoView {
    view! {
        <CodeBlock class="w-full max-w-md">
            <CodeBlockGroup>
                <CodeBlockLanguage>"typescript"</CodeBlockLanguage>
                <CodeBlockCopyButton code=SDK_SNIPPET />
            </CodeBlockGroup>
            <CodeBlockCode code=SDK_SNIPPET language="typescript" />
        </CodeBlock>
    }
}

/// Draws the demo in the catalogue.
pub fn render() -> AnyView {
    view! { <CodeBlockDemo /> }.into_any()
}
