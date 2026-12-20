//! The code of the documentation, always on the dark card that
//! `components/website/code-preview.tsx` draws, with a button that copies
//! it. The colours are those of the chat code block's highlighter, in its
//! dark theme.

use leptos::prelude::*;
use ndekoui_leptos::cn;
use ndekoui_leptos::highlight::highlighted_html;

use crate::site::copy_button::CopyButton;

const RUST: &str = "rust";

const CODE_FRAME: &str = "inline-block overflow-x-auto p-4 text-[13px] leading-relaxed [&_.shiki]:text-(--shiki-dark) [&_.shiki_span]:text-(--shiki-dark) [&_pre]:!bg-transparent";

/// The command that adds an item to a project.
const ADD_COMMAND: &str = "cargo ndekoui add";

#[component]
pub fn CodePreview(
    code: &'static str,
    #[prop(default = RUST)] language: &'static str,
) -> impl IntoView {
    let html = highlighted_html(code, language);
    view! {
        <div class="dark bg-card text-card-foreground hairline-ring ring-border relative rounded-xl">
            <div class="absolute top-2 right-2 z-10">
                <CopyButton value=code.to_string() label="Copy code" />
            </div>
            <div class="max-h-[650px] overflow-auto rounded-xl">
                <div class=CODE_FRAME>
                    <div class="font-mono">
                        <div inner_html=html></div>
                    </div>
                </div>
            </div>
        </div>
    }
}

/// A piece of code between two paragraphs, as
/// `components/website/code-block.tsx` draws it.
#[component]
pub fn CodeBlock(
    code: &'static str,
    #[prop(default = RUST)] language: &'static str,
    #[prop(optional)] class: &'static str,
) -> impl IntoView {
    let classes = cn(&["not-prose rounded-xl text-[13px]", class]);
    view! {
        <div class=classes>
            <CodePreview code language />
        </div>
    }
}

/// The command that adds a component, on the card of
/// `components/website/installation-cli.tsx`. ndekoui's card has a tab for
/// each command that installs the item: here there is one command, so no
/// tab.
#[component]
pub fn InstallationCli(item: &'static str) -> impl IntoView {
    let command = format!("{ADD_COMMAND} {item}");
    view! {
        <div class="not-prose bg-card hairline-ring ring-border overflow-hidden rounded-xl p-3 shadow-[0_1px_2px_rgb(0_0_0/0.04)]">
            <div class="bg-foreground/[0.04] flex items-center gap-2 rounded-lg py-1 ps-3 pe-1">
                <code class="text-muted-foreground min-w-0 flex-1 overflow-x-auto font-mono text-xs whitespace-nowrap">
                    {command.clone()}
                </code>
                <CopyButton value=command label="Copy install command" />
            </div>
        </div>
    }
}
