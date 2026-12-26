use dioxus::prelude::*;
use ndekoui_dioxus::cn;
use ndekoui_dioxus::effect::start_timeout;
use ndekoui_dioxus::icons::{
    CopyIcon, FileTextIcon, FolderIcon, FolderOpenIcon, PencilIcon, Trash2Icon,
};

use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::context_menu::{
    ContextMenu, ContextMenuContent, ContextMenuItem, ContextMenuItemVariant, ContextMenuSeparator,
    ContextMenuShortcut, ContextMenuSub, ContextMenuSubContent, ContextMenuSubTrigger,
    ContextMenuTrigger,
};
use crate::components::ui::empty_state::EmptyState;
use crate::components::ui::input::Input;

const CARD: &str = "bg-card hairline-ring ring-border w-full min-w-0 max-w-sm rounded-xl p-1.5 shadow-[0_1px_2px_rgb(0_0_0/0.04)]";

const ROW: &str = "focus-visible:ring-ring/25 flex h-11 w-full cursor-default items-center gap-3 rounded-lg px-2.5 text-left transition-colors duration-150 outline-none select-none focus-visible:ring-[3px]";

const ROW_ON: &str = "bg-foreground/[0.06]";

const ROW_OFF: &str = "hover:bg-foreground/[0.03]";

const FOCUS_DELAY_MS: u64 = 200;

const FOLDERS: [&str; 3] = ["Contracts", "Invoices", "Archive"];

const NO_ACTION: &str = "Right press a file to act on it.";

#[derive(Clone, Debug, PartialEq)]
struct FileEntry {
    id: u32,
    name: String,
    folder: &'static str,
    size: &'static str,
}

fn first_files() -> Vec<FileEntry> {
    let entries = [
        (1, "Lease renewal.pdf", "Contracts", "412 KB"),
        (2, "Studio quote.pdf", "Invoices", "88 KB"),
        (3, "Site photos notes.txt", "Archive", "6 KB"),
        (4, "Insurance 2026.pdf", "Contracts", "1.2 MB"),
    ];
    let files = entries.map(|(id, name, folder, size)| FileEntry {
        id,
        name: name.to_string(),
        folder,
        size,
    });
    files.to_vec()
}

fn copy_name_of(name: &str) -> String {
    let Some((stem, ending)) = name.rsplit_once('.') else {
        return format!("{name} copy");
    };
    format!("{stem} copy.{ending}")
}

fn duplicated(files: &[FileEntry], id: u32) -> Vec<FileEntry> {
    let mut next = files.to_vec();
    let Some(index) = files.iter().position(|file| file.id == id) else {
        return next;
    };
    let highest = files.iter().map(|file| file.id).max().unwrap_or_default();
    let mut copy = files[index].clone();
    copy.id = highest + 1;
    copy.name = copy_name_of(&copy.name);
    next.insert(index + 1, copy);
    next
}

fn row_tone_of(is_selected: bool) -> &'static str {
    if is_selected {
        return ROW_ON;
    }
    ROW_OFF
}

#[component]
fn RenameRow(name: String, on_save: EventHandler<String>, on_cancel: EventHandler<()>) -> Element {
    let mut text = use_signal(|| name.clone());
    let is_blank = text.read().trim().is_empty();
    let save = move |event: FormEvent| {
        event.prevent_default();
        let wanted = text.read().trim().to_string();
        if !wanted.is_empty() {
            on_save.call(wanted);
        }
    };
    rsx! {
        form { class: "flex h-11 items-center gap-1 px-1", onsubmit: save,
            Input {
                class: "flex-1",
                aria_label: "New name for {name}",
                value: text(),
                on_value_change: move |next: String| text.set(next),
                onkeydown: move |event: KeyboardEvent| {
                    if event.key() == Key::Escape {
                        on_cancel.call(());
                    }
                },
                onmounted: move |event: MountedEvent| {
                    start_timeout(
                        move || {
                            spawn(async move {
                                let _ = event.set_focus(true).await;
                            });
                        },
                        FOCUS_DELAY_MS,
                    );
                },
            }
            Button {
                r#type: "button",
                variant: ButtonVariant::Ghost,
                onclick: move |_| on_cancel.call(()),
                "Cancel"
            }
            Button { r#type: "submit", disabled: is_blank, "Save" }
        }
    }
}

#[component]
pub fn ContextMenu01() -> Element {
    let mut files = use_signal(first_files);
    let mut target = use_signal(|| 1_u32);
    let mut renaming = use_signal(|| None::<u32>);
    let mut before = use_signal(|| None::<Vec<FileEntry>>);
    let mut status = use_signal(|| NO_ACTION.to_string());
    let name_of = move || {
        let id = target();
        let listed = files.read();
        let found = listed.iter().find(|file| file.id == id);
        found.map(|file| file.name.clone()).unwrap_or_default()
    };
    let mut change = move |next: Vec<FileEntry>, text: String| {
        before.set(Some(files.cloned()));
        files.set(next);
        status.set(text);
    };
    let duplicate = move |_: MouseEvent| {
        let name = name_of();
        let next = duplicated(&files.cloned(), target());
        change(next, format!("{name} duplicated"));
    };
    let remove = move |_: MouseEvent| {
        let name = name_of();
        let id = target();
        let mut next = files.cloned();
        next.retain(|file| file.id != id);
        change(next, format!("{name} deleted"));
    };
    let mut move_to = move |folder: &'static str| {
        let name = name_of();
        let id = target();
        let mut next = files.cloned();
        for file in &mut next {
            if file.id == id {
                file.folder = folder;
            }
        }
        change(next, format!("{name} moved to {folder}"));
    };
    let mut rename = move |id: u32, name: String| {
        let mut next = files.cloned();
        for file in &mut next {
            if file.id == id {
                file.name = name.clone();
            }
        }
        renaming.set(None);
        change(next, format!("Renamed to {name}"));
    };
    let restore = move |_: MouseEvent| {
        if let Some(saved) = before.cloned() {
            files.set(saved);
        }
        before.set(None);
        status.set("Last change undone".to_string());
    };
    let listed = files.cloned();
    let is_empty = listed.is_empty();
    let current_folder = listed
        .iter()
        .find(|file| file.id == target())
        .map(|file| file.folder)
        .unwrap_or_default();
    rsx! {
        div { class: CARD,
            ContextMenu {
                ContextMenuTrigger { disabled: is_empty,
                    if is_empty {
                        EmptyState {
                            title: "This folder is empty",
                            description: "Undo the last change to bring the file back.",
                            icon: rsx! {
                                FolderOpenIcon {}
                            },
                        }
                    }
                    ul { class: "flex flex-col",
                        for file in listed {
                            li { key: "{file.id}",
                                if renaming() == Some(file.id) {
                                    RenameRow {
                                        name: file.name.clone(),
                                        on_save: move |name: String| rename(file.id, name),
                                        on_cancel: move |_| renaming.set(None),
                                    }
                                } else {
                                    button {
                                        r#type: "button",
                                        aria_pressed: "{target() == file.id}",
                                        class: cn(&[ROW, row_tone_of(target() == file.id)]),
                                        onclick: move |_| target.set(file.id),
                                        oncontextmenu: move |_| target.set(file.id),
                                        onpointerdown: move |_| target.set(file.id),
                                        onfocus: move |_| target.set(file.id),
                                        FileTextIcon { class: "text-muted-foreground size-4 shrink-0" }
                                        span { class: "min-w-0 flex-1 truncate text-[13px]", "{file.name}" }
                                        span { class: "text-muted-foreground shrink-0 text-xs", "{file.folder}" }
                                        span { class: "text-muted-foreground w-14 shrink-0 text-right text-xs tabular-nums",
                                            "{file.size}"
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
                ContextMenuContent { label: "File actions",
                    ContextMenuItem { onclick: move |_| renaming.set(Some(target())),
                        PencilIcon {}
                        "Rename"
                        ContextMenuShortcut { "R" }
                    }
                    ContextMenuItem { onclick: duplicate,
                        CopyIcon {}
                        "Duplicate"
                        ContextMenuShortcut { "D" }
                    }
                    ContextMenuSub {
                        ContextMenuSubTrigger {
                            FolderIcon {}
                            "Move to"
                        }
                        ContextMenuSubContent {
                            for folder in FOLDERS {
                                ContextMenuItem {
                                    key: "{folder}",
                                    disabled: folder == current_folder,
                                    onclick: move |_| move_to(folder),
                                    "{folder}"
                                }
                            }
                        }
                    }
                    ContextMenuSeparator {}
                    ContextMenuItem { variant: ContextMenuItemVariant::Destructive, onclick: remove,
                        Trash2Icon {}
                        "Delete"
                    }
                }
            }
            div { class: "flex h-9 items-center justify-between gap-2 ps-2.5",
                p { "aria-live": "polite", class: "text-muted-foreground min-w-0 truncate text-xs", "{status}" }
                if before().is_some() {
                    Button {
                        variant: ButtonVariant::Ghost,
                        size: ButtonSize::Sm,
                        onclick: restore,
                        "Undo"
                    }
                }
            }
        }
    }
}
