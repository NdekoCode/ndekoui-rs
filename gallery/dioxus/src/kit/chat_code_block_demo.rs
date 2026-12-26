use dioxus::prelude::*;

use crate::components::ui::chat_code_block::{
    CodeBlock, CodeBlockCode, CodeBlockCopyButton, CodeBlockGroup, CodeBlockLanguage,
};

const SDK_SNIPPET: &str = "import { Atlas } from '@atlas/sdk';\n\nconst atlas = new Atlas({ token: process.env.ATLAS_TOKEN });\n\nconst tasks = await atlas.tasks.list({ project: 'website-redesign' });";

#[component]
pub fn CodeBlockDemo() -> Element {
    rsx! {
        CodeBlock { class: "w-full max-w-md",
            CodeBlockGroup {
                CodeBlockLanguage { "typescript" }
                CodeBlockCopyButton { code: SDK_SNIPPET }
            }
            CodeBlockCode { code: SDK_SNIPPET, language: "typescript" }
        }
    }
}

pub fn render() -> Element {
    rsx! {
        CodeBlockDemo {}
    }
}
