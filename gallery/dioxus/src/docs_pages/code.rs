//! The code of the documentation, always on the dark card that
//! `components/website/code-preview.tsx` draws, with a button that copies
//! it. The colours are those of the chat code block's highlighter, in its
//! dark theme.

use dioxus::prelude::*;
use ndekoui_dioxus::cn;
use ndekoui_dioxus::highlight::highlighted_html;

use crate::site::code_files::{CodeFile, CodeSource};
use crate::site::copy_button::CopyButton;
use crate::site::framework_code::FrameworkCode;
use crate::site::frameworks::INSTALL_NOTE;

const RUST: &str = "rust";

const CODE_FRAME: &str = "inline-block overflow-x-auto p-4 text-[13px] leading-relaxed [&_.shiki]:text-(--shiki-dark) [&_.shiki_span]:text-(--shiki-dark) [&_pre]:!bg-transparent";

/// The command that adds an item to a project.
const ADD_COMMAND: &str = "cargo ndekoui add";

#[component]
pub fn CodePreview(
    #[props(into)] code: String,
    #[props(default = RUST)] language: &'static str,
) -> Element {
    let html = highlighted_html(&code, language);
    rsx! {
        div { class: "dark bg-card text-card-foreground hairline-ring ring-border relative rounded-xl",
            div { class: "absolute top-2 right-2 z-10",
                CopyButton { value: code, label: "Copy code" }
            }
            div { class: "max-h-[650px] overflow-auto rounded-xl",
                div { class: CODE_FRAME,
                    div { class: "font-mono",
                        div { dangerous_inner_html: html }
                    }
                }
            }
        }
    }
}

/// A piece of code between two paragraphs, as
/// `components/website/code-block.tsx` draws it.
#[component]
pub fn CodeBlock(
    code: &'static str,
    #[props(default = RUST)] language: &'static str,
    #[props(default)] class: &'static str,
) -> Element {
    let classes = cn(&["not-prose rounded-xl text-[13px]", class]);
    rsx! {
        div { class: "{classes}",
            CodePreview { code, language }
        }
    }
}

fn files_view(files: Vec<CodeFile>) -> Element {
    rsx! {
        for file in files {
            CodePreview { key: "{file.label}", code: file.source }
        }
    }
}

/// A Rust file of the documentation, in Leptos or in Dioxus.
#[component]
pub fn FileCode(file: &'static str) -> Element {
    rsx! {
        div { class: "not-prose text-[13px]",
            FrameworkCode {
                source: CodeSource::Docs(file),
                draw: files_view,
                surface: "rounded-xl bg-[hsl(240_6%_8%)]",
            }
        }
    }
}

/// The command that adds a component, on the card of
/// `components/website/installation-cli.tsx`. ndekoui's card has a tab for
/// each command that installs the item: here there is one command, so no
/// tab.
#[component]
pub fn InstallationCli(item: &'static str) -> Element {
    let command = format!("{ADD_COMMAND} {item}");
    rsx! {
        div { class: "not-prose bg-card hairline-ring ring-border overflow-hidden rounded-xl p-3 shadow-[0_1px_2px_rgb(0_0_0/0.04)]",
            div { class: "bg-foreground/[0.04] flex items-center gap-2 rounded-lg py-1 ps-3 pe-1",
                code { class: "text-muted-foreground min-w-0 flex-1 overflow-x-auto font-mono text-xs whitespace-nowrap",
                    "{command}"
                }
                CopyButton { value: command, label: "Copy install command" }
            }
            p { class: "text-muted-foreground px-1 pt-2 text-xs text-pretty", {INSTALL_NOTE} }
        }
    }
}
