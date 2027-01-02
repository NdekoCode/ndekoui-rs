use dioxus::prelude::*;
use ndekoui_dioxus::cn;
use ndekoui_dioxus::highlight::highlighted_html;
use web_sys::Storage;

use super::runners::{RUNNERS, STORAGE_KEY, runner_id_of};
use super::tabs::{Tabs, TabsContent, TabsList, TabsTrigger};
use crate::site::code_files::{CodeFile, CodeSource};
use crate::site::copy_button::CopyButton;
use crate::site::framework_code::FrameworkCode;
use crate::site::frameworks::install_note_of;
use crate::site::tray_style::{TRAY, TRAY_CELL};

const CODE_SURFACE: &str =
    "dark bg-card text-card-foreground hairline-ring ring-border relative rounded-xl";

const FILE_SURFACE: &str = "rounded-xl bg-[hsl(240_6%_8%)]";

pub const TRAY_FILE_SURFACE: &str = "rounded-[calc(1.75rem-0.375rem)] bg-[hsl(240_6%_8%)]";

const RUST: &str = "rust";

const CODE_FRAME: &str = "inline-block overflow-x-auto p-4 text-[13px] leading-relaxed [&_.shiki]:text-(--shiki-dark) [&_.shiki_span]:text-(--shiki-dark) [&_pre]:!bg-transparent";

const ADD_COMMAND: &str = "ndekoui add";

#[component]
pub fn CodePreview(
    #[props(into)] code: String,
    #[props(default = RUST)] language: &'static str,
    #[props(default)] class: &'static str,
) -> Element {
    let classes = cn(&[CODE_SURFACE, class]);
    let html = highlighted_html(&code, language);
    rsx! {
        div { class: classes,
            div { class: "absolute top-2 right-2 z-10",
                CopyButton { value: code, label: "Copy code" }
            }
            div { class: "max-h-[650px] overflow-auto rounded-[inherit]",
                div { class: CODE_FRAME,
                    div { class: "font-mono",
                        div { dangerous_inner_html: html }
                    }
                }
            }
        }
    }
}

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
            CodePreview {
                key: "{file.label}",
                code: file.source,
                class: "rounded-[inherit]",
            }
        }
    }
}

#[component]
pub fn FileCode(
    file: &'static str,
    #[props(default = FILE_SURFACE)] surface: &'static str,
) -> Element {
    rsx! {
        div { class: "not-prose text-[13px]",
            FrameworkCode {
                source: CodeSource::Docs(file),
                draw: files_view,
                surface,
            }
        }
    }
}

fn storage() -> Option<Storage> {
    let window = web_sys::window()?;
    window.local_storage().ok().flatten()
}

fn stored_runner() -> Option<String> {
    let storage = storage()?;
    storage.get_item(STORAGE_KEY).ok().flatten()
}

fn store_runner(id: &str) {
    let Some(storage) = storage() else {
        return;
    };
    let _ = storage.set_item(STORAGE_KEY, id);
}

pub fn first_runner() -> String {
    let stored = stored_runner();
    runner_id_of(stored)
}

#[component]
fn CommandLine(line: String) -> Element {
    rsx! {
        div { class: "bg-foreground/[0.04] flex items-center gap-2 rounded-lg py-1 ps-3 pe-1",
            code { class: "text-muted-foreground min-w-0 flex-1 overflow-x-auto font-mono text-xs whitespace-nowrap",
                "{line}"
            }
            CopyButton { value: line, label: "Copy command" }
        }
    }
}

#[component]
pub fn CommandTabs(
    #[props(into)] line: String,
    mut runner: Signal<String>,
    #[props(default)] note: &'static str,
) -> Element {
    let choose = move |id: String| {
        store_runner(&id);
        runner.set(id);
    };
    let has_note = !note.is_empty();
    let tray_class = cn(&["not-prose", TRAY]);
    let panel_class = cn(&[TRAY_CELL, "mt-0 p-3"]);
    rsx! {
        Tabs { value: runner(), on_value_change: choose, class: tray_class,
            TabsList { class: "p-0.5 pb-2",
                for choice in RUNNERS {
                    TabsTrigger { key: "{choice.id}", value: choice.id,
                        img {
                            src: choice.mark,
                            alt: "",
                            width: "14",
                            height: "14",
                            class: "me-1.5 size-3.5 shrink-0",
                        }
                        "{choice.id}"
                    }
                }
            }
            for choice in RUNNERS {
                TabsContent {
                    key: "{choice.id}",
                    value: choice.id,
                    class: panel_class.clone(),
                    CommandLine { line: choice.line(&line) }
                }
            }
            if has_note {
                p { class: "text-muted-foreground px-4 pt-2.5 pb-1.5 text-xs text-pretty", {note} }
            }
        }
    }
}

#[component]
pub fn InstallationCli(item: &'static str, runner: Signal<String>) -> Element {
    let line = format!("{ADD_COMMAND} {item}");
    rsx! {
        CommandTabs { line, runner, note: install_note_of(item) }
    }
}
