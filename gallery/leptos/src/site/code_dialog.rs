//! The Code button of an item and the dialog it opens, as
//! `app/_site/code-dialog.tsx` draws them: the item's title and description,
//! the command that adds it, then its Rust files, each with a button that
//! copies it.
//!
//! The files are shown in Leptos or in Dioxus (`framework_code.rs`). Beside
//! its Code button, ndekoui offers to open the item in an app builder such
//! as v0. Those install React items with the shadcn CLI, so the menu is left
//! out.

use leptos::prelude::*;
use ndekoui_leptos::icons::CodeIcon;

use super::code_files::{CodeFile, CodeSource};
use super::copy_button::CopyButton;
use super::framework_code::FrameworkCode;
use super::frameworks::INSTALL_NOTE;
use super::install_command::install_command_of;
use super::rust_tones::{Run, Tone, runs_of};
use crate::components::ui::button::{ButtonSize, ButtonVariant, button_variants};
use crate::components::ui::dialog::{
    Dialog, DialogContent, DialogDescription, DialogHeader, DialogTitle, DialogTrigger,
};
use crate::registry::registry_item_of;

const CODE_SURFACE: &str =
    "relative rounded-xl bg-[hsl(240_6%_8%)] text-[13px] leading-relaxed ring-1 ring-white/10";

fn tone_class_of(tone: Tone) -> &'static str {
    match tone {
        Tone::Name => "text-white",
        Tone::Quiet => "text-[#a7a7a7]",
        Tone::Comment => "text-[#666666]",
    }
}

fn run_view(run: Run<'_>) -> impl IntoView + use<> {
    let tone_class = tone_class_of(run.tone);
    view! { <span class=tone_class>{run.text.to_string()}</span> }
}

fn file_view(file: CodeFile, has_several_files: bool) -> impl IntoView {
    let CodeFile { label, source } = file;
    let copy_label = format!("Copy {label}");
    let label = has_several_files.then(|| {
        view! { <p class="font-mono text-[11px]">{label}</p> }
    });
    let runs = runs_of(&source);
    let runs = runs.into_iter().map(run_view).collect_view();
    view! {
        <div class="relative flex flex-col gap-2">
            <div class="flex items-center justify-between gap-2 text-white/60">
                {label} <div class="ms-auto">
                    <CopyButton value=source label=copy_label />
                </div>
            </div>
            <div class="font-mono">
                <pre tabindex="0">
                    <code>{runs}</code>
                </pre>
            </div>
        </div>
    }
}

fn files_view(files: Vec<CodeFile>) -> AnyView {
    let has_several_files = files.len() > 1;
    let files = files.into_iter();
    let files = files.map(|file| file_view(file, has_several_files));
    view! {
        <div class="max-h-[50dvh] overflow-auto p-4">
            <div class="flex flex-col gap-6">{files.collect_view()}</div>
        </div>
    }
    .into_any()
}

/// Shows an item's install command and its code. An item the registry's
/// index does not list yet has no description.
#[component]
pub fn CodeDialog(
    /// The item's title, such as `Button`.
    title: &'static str,
    /// The item's name, such as `button`.
    item_name: &'static str,
) -> impl IntoView {
    let trigger_label = format!("Code of {title}");
    let trigger_class = button_variants(ButtonVariant::Outline, ButtonSize::Sm);
    let content = move || {
        let item = registry_item_of(item_name);
        let description = item.map(|item| {
            view! { <DialogDescription>{item.description}</DialogDescription> }
        });
        let install_command = install_command_of(item_name);
        let copied_command = install_command.clone();
        view! {
            <DialogHeader>
                <DialogTitle>{title}</DialogTitle>
                {description}
            </DialogHeader>
            <div class="flex flex-col gap-1.5">
                <div class="bg-foreground/[0.04] flex items-center gap-2 rounded-lg py-1 pr-1 pl-3">
                    <code class="text-muted-foreground min-w-0 flex-1 truncate font-mono text-xs">
                        {install_command}
                    </code>
                    <CopyButton value=copied_command label="Copy install command" />
                </div>
                <p class="text-muted-foreground text-xs text-pretty">{INSTALL_NOTE}</p>
            </div>
            <FrameworkCode
                source=CodeSource::Item(item_name)
                draw=files_view
                surface=CODE_SURFACE
            />
        }
    };
    view! {
        <div class="flex shrink-0 items-center gap-0.5">
            <Dialog>
                <DialogTrigger class=trigger_class attr:aria-label=trigger_label>
                    <CodeIcon />
                    "Code"
                </DialogTrigger>
                <DialogContent class="max-w-3xl">{content}</DialogContent>
            </Dialog>
        </div>
    }
}
