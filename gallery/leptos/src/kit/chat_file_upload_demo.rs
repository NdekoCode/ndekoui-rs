//! The demo of chat-file-upload, as `app/kit/_demos/chat-live.tsx` draws it
//! in ndekoui.

use leptos::prelude::*;
use ndekoui_leptos::file_drop::File;
use ndekoui_leptos::icons::{FileIcon, PaperclipIcon, UploadCloudIcon};

use crate::components::ui::button::{ButtonSize, ButtonVariant, button_variants};
use crate::components::ui::chat_file_upload::{FileUpload, FileUploadContent, FileUploadTrigger};

const BYTES_PER_KILOBYTE: f64 = 1024.0;

const BYTES_PER_MEGABYTE: f64 = BYTES_PER_KILOBYTE * 1024.0;

/// A file the demo lists once it is added.
#[derive(Clone)]
struct AttachedFile {
    id: String,
    name: String,
    size: f64,
}

/// The size of a file in KB, or in MB with one decimal from 1 MB, rounded
/// half up as JavaScript's `toFixed` rounds it.
fn size_label_of(bytes: f64) -> String {
    let is_large = bytes >= BYTES_PER_MEGABYTE;
    if is_large {
        let megabytes = bytes / BYTES_PER_MEGABYTE;
        let tenths = (megabytes * 10.0).round();
        let rounded_megabytes = tenths / 10.0;
        return format!("{rounded_megabytes:.1} MB");
    }
    let kilobytes = bytes / BYTES_PER_KILOBYTE;
    let whole_kilobytes = kilobytes.round();
    let rounded_kilobytes = whole_kilobytes.max(1.0);
    format!("{rounded_kilobytes} KB")
}

fn attached_file_of(file: &File, position: usize) -> AttachedFile {
    AttachedFile {
        id: format!("file-{position}"),
        name: file.name(),
        size: file.size(),
    }
}

fn file_row(file: AttachedFile) -> impl IntoView {
    let size_label = size_label_of(file.size);

    view! {
        <li class="hairline-ring ring-border flex items-center gap-2 rounded-lg px-3 py-2">
            <FileIcon class="text-muted-foreground size-4 shrink-0" />
            <span class="min-w-0 flex-1 truncate">{file.name}</span>
            <span class="text-muted-foreground text-xs tabular-nums">{size_label}</span>
        </li>
    }
}

/// A trigger for the file picker, the files added so far, and the layer a
/// drag of files shows over the page.
#[component]
pub fn FileUploadDemo() -> impl IntoView {
    let files = RwSignal::new(Vec::<AttachedFile>::new());
    let added_count = RwSignal::new(0_usize);
    let has_files = move || files.with(|files| !files.is_empty());
    let add_files = move |added: Vec<File>| {
        let first_position = added_count.get_untracked();
        let mut attached = Vec::new();
        for (index, file) in added.iter().enumerate() {
            let position = first_position + index;
            attached.push(attached_file_of(file, position));
        }
        files.update(|current| current.extend(attached));
        added_count.update(|count| *count += added.len());
    };

    let trigger_class = button_variants(ButtonVariant::Outline, ButtonSize::Default);

    view! {
        <FileUpload on_files_added=add_files>
            <div class="flex w-full max-w-xs flex-col items-center gap-3">
                <FileUploadTrigger class=trigger_class>
                    <PaperclipIcon />
                    "Attach files"
                </FileUploadTrigger>
                <p class="text-muted-foreground text-xs">"Or drop files anywhere on the page"</p>
                <Show when=has_files>
                    <ul class="flex w-full flex-col gap-1.5 text-[13px]">
                        <For each=move || files.get() key=|file| file.id.clone() children=file_row />
                    </ul>
                </Show>
            </div>
            <FileUploadContent>
                <div class="bg-card hairline-border border-foreground/25 flex flex-col items-center gap-2 rounded-2xl border-dashed px-10 py-8 text-center shadow-[0_1px_2px_rgb(0_0_0/0.04)]">
                    <UploadCloudIcon class="text-muted-foreground size-6" />
                    <p class="text-sm font-medium">"Drop files to attach them"</p>
                </div>
            </FileUploadContent>
        </FileUpload>
    }
}

/// Draws the demo in the catalogue.
pub fn render() -> AnyView {
    view! { <FileUploadDemo /> }.into_any()
}
