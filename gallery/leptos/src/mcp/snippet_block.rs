//! Code to paste, as `app/mcp/_components/snippet-block.tsx` draws it: the
//! docs code surface, with the file or place the snippet belongs to above it.

use leptos::prelude::*;
use ndekoui_leptos::highlight::highlighted_html;

use super::content::Snippet;
use crate::site::copy_button::CopyButton;

#[component]
pub fn SnippetBlock(snippet: &'static Snippet) -> impl IntoView {
    let html = highlighted_html(snippet.code, snippet.language);
    let copy_label = format!("Copy {}", snippet.label);
    view! {
        <div class="dark bg-card text-card-foreground hairline-ring ring-border min-w-0 rounded-lg">
            <div class="flex items-center gap-2 ps-3.5 pe-1 pt-1">
                <p class="text-muted-foreground min-w-0 flex-1 truncate font-mono text-[11px]">
                    {snippet.label}
                </p>
                <CopyButton value=snippet.code label=copy_label />
            </div>
            <div class="overflow-x-auto px-3.5 pt-1 pb-3.5 font-mono text-[13px] leading-relaxed [&_.shiki]:text-(--shiki-dark) [&_.shiki_span]:text-(--shiki-dark) [&_pre]:!bg-transparent">
                <div inner_html=html></div>
            </div>
        </div>
    }
}
