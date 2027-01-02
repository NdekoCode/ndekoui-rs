use ndekoui_gpui::prelude::*;

use crate::components::ui::chat_code_block::{
    CodeBlock, CodeBlockCode, CodeBlockCopyButton, CodeBlockGroup, CodeBlockLanguage,
};

const SDK_SNIPPET: &str = "import { Atlas } from '@atlas/sdk';\n\nconst atlas = new Atlas({ token: process.env.ATLAS_TOKEN });\n\nconst tasks = await atlas.tasks.list({ project: 'website-redesign' });";

pub struct CodeBlockDemo {
    key: Key,
}

component!(CodeBlockDemo);
ndekoui_gpui::default_new!(CodeBlockDemo);

#[allow(dead_code)]
impl CodeBlockDemo {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for CodeBlockDemo {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        CodeBlock::new()
            .look(Look::new().w_full().max_w(rems(28.0)))
            .child(
                CodeBlockGroup::new()
                    .child(CodeBlockLanguage::new().child("typescript"))
                    .child(CodeBlockCopyButton::new().code(SDK_SNIPPET)),
            )
            .child(
                CodeBlockCode::new()
                    .code(SDK_SNIPPET)
                    .language("typescript"),
            )
    }
}
