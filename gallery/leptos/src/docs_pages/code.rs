use leptos::prelude::*;
use ndekoui_leptos::cn;
use ndekoui_leptos::highlight::highlighted_html;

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
    #[prop(into)] code: String,
    #[prop(default = RUST)] language: &'static str,
    #[prop(optional)] class: &'static str,
) -> impl IntoView {
    let classes = cn(&[CODE_SURFACE, class]);
    let html = highlighted_html(&code, language);
    view! {
        <div class=classes>
            <div class="absolute top-2 right-2 z-10">
                <CopyButton value=code label="Copy code" />
            </div>
            <div class="max-h-[650px] overflow-auto rounded-[inherit]">
                <div class=CODE_FRAME>
                    <div class="font-mono">
                        <div inner_html=html></div>
                    </div>
                </div>
            </div>
        </div>
    }
}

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

fn files_view(files: Vec<CodeFile>) -> AnyView {
    let files = files.into_iter();
    let files = files.map(|file| {
        view! { <CodePreview code=file.source class="rounded-[inherit]" /> }
    });
    files.collect_view().into_any()
}

#[component]
pub fn FileCode(
    file: &'static str,
    #[prop(default = FILE_SURFACE)] surface: &'static str,
) -> impl IntoView {
    view! {
        <div class="not-prose text-[13px]">
            <FrameworkCode source=CodeSource::Docs(file) draw=files_view surface />
        </div>
    }
}

fn stored_runner() -> Option<String> {
    let storage = window().local_storage().ok().flatten()?;
    storage.get_item(STORAGE_KEY).ok().flatten()
}

fn store_runner(id: &str) {
    let storage = window().local_storage().ok().flatten();
    let Some(storage) = storage else {
        return;
    };
    let _ = storage.set_item(STORAGE_KEY, id);
}

pub fn first_runner() -> String {
    let stored = stored_runner();
    runner_id_of(stored)
}

fn command_line_view(line: String) -> impl IntoView {
    view! {
        <div class="bg-foreground/[0.04] flex items-center gap-2 rounded-lg py-1 ps-3 pe-1">
            <code class="text-muted-foreground min-w-0 flex-1 overflow-x-auto font-mono text-xs whitespace-nowrap">
                {line.clone()}
            </code>
            <CopyButton value=line label="Copy command" />
        </div>
    }
}

#[component]
pub fn CommandTabs(
    #[prop(into)] line: String,
    runner: RwSignal<String>,
    #[prop(optional)] note: &'static str,
) -> impl IntoView {
    let choose = move |id: String| {
        store_runner(&id);
        runner.set(id);
    };
    let triggers = RUNNERS.iter().map(|runner| {
        view! {
            <TabsTrigger value=runner.id>
                <img src=runner.mark alt="" width="14" height="14" class="me-1.5 size-3.5 shrink-0" />
                {runner.id}
            </TabsTrigger>
        }
    });
    let panels = RUNNERS.iter().map(move |runner| {
        let line = runner.line(&line);
        view! {
            <TabsContent value=runner.id class=cn(&[TRAY_CELL, "mt-0 p-3"])>
                {command_line_view(line.clone())}
            </TabsContent>
        }
    });
    let has_note = !note.is_empty();
    view! {
        <Tabs value=runner on_value_change=choose class=cn(&["not-prose", TRAY])>
            <TabsList class="p-0.5 pb-2">{triggers.collect_view()}</TabsList>
            {panels.collect_view()}
            {has_note
                .then(|| {
                    view! {
                        <p class="text-muted-foreground px-4 pt-2.5 pb-1.5 text-xs text-pretty">{note}</p>
                    }
                })}
        </Tabs>
    }
}

#[component]
pub fn InstallationCli(item: &'static str, runner: RwSignal<String>) -> impl IntoView {
    let line = format!("{ADD_COMMAND} {item}");
    view! { <CommandTabs line runner note=install_note_of(item) /> }
}
