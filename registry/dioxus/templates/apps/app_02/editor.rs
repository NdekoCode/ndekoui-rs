use dioxus::prelude::*;
use ndekoui_dioxus::cn;
use ndekoui_dioxus::icons::{
    ArchiveRestoreIcon, CheckIcon, ChevronLeftIcon, FolderIcon, IconProps, PinIcon, PinOffIcon,
    StickyNoteIcon, TrashIcon, XIcon,
};
use ndekoui_dioxus::toast::{self, ToastAction, ToastOptions};

use crate::components::lib::words::count_of;
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant, button_variants};
use crate::components::ui::dropdown_menu::{
    DropdownMenu, DropdownMenuContent, DropdownMenuItem, DropdownMenuTrigger,
};

use super::block_row::{BlockRow, kind_icon_of};
use super::dom::{Caret, block_field, focus_later, hold_typing};
use super::model::{BLOCK_KINDS, BlockKind, Doomed, Note, kind_name_of, words_in};
use super::store::{Store, act};

const TAG_FIELD: &str = "placeholder:text-muted-foreground focus-visible:ring-ring/25 h-6 w-24 rounded-full bg-transparent px-2 text-xs outline-none focus-visible:ring-[3px]";

fn pin_label_of(is_pinned: bool) -> &'static str {
    if is_pinned {
        return "Unpin this note";
    }
    "Pin this note"
}

fn trash_note(store: Store, id: u32) {
    act(store, |notebook| notebook.trash(id));
    let restore = move |_: &MouseEvent| act(store, |notebook| notebook.restore(id));
    let options = ToastOptions::new().action(ToastAction::new("Undo", restore));
    toast::message("Note moved to the trash", options);
}

fn append_block(store: Store, kind: BlockKind) {
    let mut added = None;
    act(store, |notebook| added = notebook.append(kind));
    if let Some(id) = added {
        focus_later(block_field(id), Caret::Start);
    }
}

fn enter_text(store: Store) {
    let notebook = store.peek();
    let first = notebook.open_note().and_then(|note| note.blocks.first());
    if let Some(block) = first {
        focus_later(block_field(block.id), Caret::End);
    }
}

#[component]
fn FolderMenu(store: Store, id: u32, folder: Option<u32>) -> Element {
    let folders = store.read().folders.clone();
    let name = store.read().folder_name(folder);
    let trigger = button_variants(ButtonVariant::Ghost, ButtonSize::Sm);
    rsx! {
        DropdownMenu {
            DropdownMenuTrigger {
                class: cn(&[&trigger, "text-muted-foreground min-w-0"]),
                aria_label: "Move to another folder, now in {name}",
                FolderIcon {}
                span { class: "truncate", "{name}" }
            }
            DropdownMenuContent { class: "w-52",
                for choice in folders {
                    DropdownMenuItem {
                        key: "{choice.id}",
                        onclick: move |_| act(store, |notebook| notebook.move_to(id, Some(choice.id))),
                        FolderIcon {}
                        span { class: "min-w-0 flex-1 truncate", "{choice.name}" }
                        if folder == Some(choice.id) {
                            CheckIcon {}
                        }
                    }
                }
                DropdownMenuItem {
                    disabled: folder.is_none(),
                    onclick: move |_| act(store, |notebook| notebook.move_to(id, None)),
                    XIcon {}
                    "Take out of the folder"
                }
            }
        }
    }
}

#[component]
fn LiveTools(store: Store, id: u32, is_pinned: bool) -> Element {
    rsx! {
        Button {
            variant: ButtonVariant::Ghost,
            size: ButtonSize::IconSm,
            aria_label: pin_label_of(is_pinned),
            aria_pressed: "{is_pinned}",
            class: "aria-pressed:text-primary-ink",
            onclick: move |_| act(store, |notebook| notebook.toggle_pin(id)),
            if is_pinned {
                PinOffIcon {}
            } else {
                PinIcon {}
            }
        }
        Button {
            variant: ButtonVariant::Ghost,
            size: ButtonSize::IconSm,
            aria_label: "Move this note to the trash",
            onclick: move |_| trash_note(store, id),
            TrashIcon {}
        }
    }
}

#[component]
fn TrashTools(store: Store, id: u32) -> Element {
    rsx! {
        Button {
            variant: ButtonVariant::Ghost,
            size: ButtonSize::Sm,
            class: "text-destructive-ink",
            onclick: move |_| act(store, |notebook| notebook.doomed = Some(Doomed::Note(id))),
            "Delete for good"
        }
        Button {
            variant: ButtonVariant::Outline,
            size: ButtonSize::Sm,
            onclick: move |_| act(store, |notebook| notebook.restore(id)),
            ArchiveRestoreIcon {}
            "Restore note"
        }
    }
}

#[component]
fn Tags(store: Store, tags: Vec<String>, is_locked: bool) -> Element {
    let mut typed = use_signal(String::new);
    let mut keep = move || {
        let tag = typed.peek().clone();
        typed.set(String::new());
        let is_blank = tag.trim().is_empty();
        if !is_blank {
            act(store, |notebook| notebook.add_tag(&tag));
        }
    };
    let press = move |event: KeyboardEvent| {
        hold_typing(&event);
        let is_comma = event.key().to_string() == ",";
        let ends_tag = is_comma || event.key() == Key::Enter;
        if ends_tag {
            event.prevent_default();
            keep();
        }
    };
    rsx! {
        ul { aria_label: "Tags on this note", class: "flex flex-wrap items-center gap-1",
            for tag in tags {
                li {
                    key: "{tag}",
                    class: "bg-foreground/[0.05] text-muted-foreground flex h-6 items-center gap-0.5 rounded-full ps-2.5 pe-1 text-xs transition-opacity duration-150 starting:opacity-0",
                    span { class: "max-w-32 truncate", "{tag}" }
                    if !is_locked {
                        button {
                            r#type: "button",
                            aria_label: "Remove the tag {tag}",
                            class: "hover:text-foreground focus-visible:ring-ring/25 grid size-5 cursor-pointer place-items-center rounded-full outline-none focus-visible:ring-[3px]",
                            onclick: {
                                let tag = tag.clone();
                                move |_| act(store, |notebook| notebook.remove_tag(&tag))
                            },
                            XIcon { class: "size-3" }
                        }
                    }
                }
            }
            if !is_locked {
                li {
                    input {
                        r#type: "text",
                        aria_label: "Add a tag",
                        placeholder: "Add a tag",
                        maxlength: "24",
                        class: TAG_FIELD,
                        value: "{typed}",
                        oninput: move |event| typed.set(event.value()),
                        onblur: move |_| keep(),
                        onkeydown: press,
                    }
                }
            }
        }
    }
}

#[component]
fn AddBlocks(store: Store) -> Element {
    rsx! {
        div { role: "group", aria_label: "Add a block", class: "-ms-2 flex flex-wrap gap-0.5 pt-4",
            for kind in BLOCK_KINDS {
                Button {
                    key: "{kind_name_of(kind)}",
                    variant: ButtonVariant::Ghost,
                    size: ButtonSize::Sm,
                    class: "text-muted-foreground",
                    onclick: move |_| append_block(store, kind),
                    {(kind_icon_of(kind))(IconProps::default())}
                    {kind_name_of(kind)}
                }
            }
        }
    }
}

#[component]
fn NoteEditor(store: Store, note: Note) -> Element {
    let id = note.id;
    let is_locked = note.is_trashed;
    let words = count_of(words_in(&note), "word", None);
    let press_title = move |event: KeyboardEvent| {
        hold_typing(&event);
        if event.key() == Key::Enter {
            event.prevent_default();
            enter_text(store);
        }
    };
    rsx! {
        header { class: "flex h-14 shrink-0 items-center gap-1 px-3",
            Button {
                variant: ButtonVariant::Ghost,
                size: ButtonSize::IconSm,
                class: "@4xl:hidden",
                aria_label: "Back to the list",
                onclick: move |_| leave_note(store),
                ChevronLeftIcon {}
            }
            if is_locked {
                p { class: "text-muted-foreground min-w-0 flex-1 truncate ps-2 text-[13px]", "In the trash" }
                TrashTools { store, id }
            } else {
                div { class: "flex min-w-0 flex-1", FolderMenu { store, id, folder: note.folder } }
                LiveTools { store, id, is_pinned: note.is_pinned }
            }
        }
        div { class: "min-h-0 flex-1 overflow-y-auto",
            article { class: "mx-auto flex w-full max-w-2xl flex-col px-10 pt-2 pb-24",
                input {
                    "data-note-title": "true",
                    r#type: "text",
                    aria_label: "Title",
                    placeholder: "Untitled note",
                    readonly: is_locked,
                    class: "placeholder:text-muted-foreground w-full min-w-0 bg-transparent text-2xl font-semibold outline-none",
                    value: "{note.title}",
                    oninput: move |event| act(store, |notebook| notebook.rename_note(event.value())),
                    onkeydown: press_title,
                }
                p { class: "text-muted-foreground pt-1 pb-3 text-xs tabular-nums", "Edited {note.edited}, {words}" }
                Tags { store, tags: note.tags.clone(), is_locked }
                ul { class: "flex flex-col pt-4",
                    for block in note.blocks {
                        BlockRow { key: "{block.id}", store, block, is_locked }
                    }
                }
                if !is_locked {
                    AddBlocks { store }
                }
            }
        }
    }
}

fn leave_note(store: Store) {
    act(store, |notebook| notebook.is_reading = false);
    focus_later(
        "[aria-label=\"Notes\"] [aria-current=\"true\"]".to_string(),
        Caret::Kept,
    );
}

#[component]
pub fn Editor(store: Store) -> Element {
    let note = store.read().open_note().cloned();
    let Some(note) = note else {
        return rsx! {
            div { class: "text-muted-foreground flex flex-1 flex-col items-center justify-center gap-2 p-6 text-center",
                StickyNoteIcon { class: "size-6" }
                p { class: "text-[13px]", "Pick a note in the list to read it here." }
            }
        };
    };
    rsx! {
        for note in [note] {
            NoteEditor { key: "{note.id}", store, note }
        }
    }
}
