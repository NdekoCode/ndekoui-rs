use dioxus::prelude::*;
use ndekoui_dioxus::cn;
use ndekoui_dioxus::icons::{ListChecksIcon, MenuIcon, PenIcon, PinIcon, SearchIcon};

use crate::components::lib::words::count_of;
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::input::Input;

use super::dom::{Caret, focus_later, hold_typing};
use super::model::{Doomed, Note, View, progress_of, snippet_of, title_of};
use super::store::{Store, act};

const ROW: &str = "flex w-full min-w-0 cursor-pointer flex-col gap-0.5 rounded-lg px-3 py-2.5 text-start outline-none transition-colors duration-150 focus-visible:ring-[3px] focus-visible:ring-ring/25";

fn row_tone_of(is_open: bool) -> &'static str {
    if is_open {
        return "bg-primary/10";
    }
    "hover:bg-foreground/[0.04]"
}

fn empty_words_of(view: &View, is_searching: bool) -> (&'static str, &'static str) {
    if is_searching {
        return ("No note matches", "Try another word, or clear the search.");
    }
    match view {
        View::Trash => (
            "The trash is empty",
            "Deleted notes wait here until you clear them.",
        ),
        View::Tag(_) => ("No note has this tag", "Add it from the top of a note."),
        View::Folder(_) => (
            "This folder is empty",
            "Write the first note, or move one here.",
        ),
        View::All => ("No notes yet", "Write the first one."),
    }
}

fn read_note(store: Store, id: u32) {
    act(store, |notebook| notebook.read(id));
    focus_later("[aria-label=\"Back to the list\"]".to_string(), Caret::Kept);
}

pub fn write_note(store: Store) {
    act(store, |notebook| notebook.create());
    focus_later("[data-note-title]".to_string(), Caret::Kept);
}

#[component]
fn NoteRow(store: Store, note: Note, is_open: bool, query: String) -> Element {
    let id = note.id;
    let progress = progress_of(&note);
    let snippet = snippet_of(&note, &query);
    rsx! {
        li {
            button {
                r#type: "button",
                "aria-current": is_open.then_some("true"),
                class: cn(&[ROW, row_tone_of(is_open)]),
                onclick: move |_| read_note(store, id),
                span { class: "flex min-w-0 items-center gap-1.5",
                    span { class: "min-w-0 flex-1 truncate text-[13px] font-medium", {title_of(&note)} }
                    if note.is_pinned {
                        PinIcon { class: "text-primary-ink size-3.5 shrink-0" }
                        span { class: "sr-only", "Pinned" }
                    }
                }
                span { class: "text-muted-foreground line-clamp-2 text-xs", "{snippet}" }
                span { class: "text-muted-foreground flex items-center gap-2 pt-0.5 text-xs tabular-nums",
                    span { "{note.edited}" }
                    if let Some((done, all)) = progress {
                        span { class: "inline-flex items-center gap-1",
                            ListChecksIcon { class: "size-3" }
                            "{done} of {all} done"
                        }
                    }
                }
            }
        }
    }
}

#[component]
fn EmptyList(store: Store, is_searching: bool) -> Element {
    let view = store.read().view.clone();
    let is_trash = view == View::Trash;
    let (title, line) = empty_words_of(&view, is_searching);
    rsx! {
        div { class: "flex flex-col items-center gap-1 px-6 py-16 text-center",
            p { class: "text-sm font-medium", "{title}" }
            p { class: "text-muted-foreground text-[13px] text-balance", "{line}" }
            if is_searching {
                Button {
                    variant: ButtonVariant::Outline,
                    size: ButtonSize::Sm,
                    class: "mt-3",
                    onclick: move |_| act(store, |notebook| notebook.query = String::new()),
                    "Clear search"
                }
            } else if !is_trash {
                Button {
                    variant: ButtonVariant::Outline,
                    size: ButtonSize::Sm,
                    class: "mt-3",
                    onclick: move |_| write_note(store),
                    "Write a note"
                }
            }
        }
    }
}

#[component]
pub fn NoteList(store: Store, on_open_nav: EventHandler<()>) -> Element {
    let notebook = store.read();
    let listed = notebook.listed();
    let query = notebook.query.clone();
    let is_searching = !query.trim().is_empty();
    let is_trash = notebook.view == View::Trash;
    let count = listed.len();
    let notes: Vec<Note> = listed
        .iter()
        .filter_map(|id| notebook.note(*id).cloned())
        .collect();
    let press = move |event: KeyboardEvent| {
        hold_typing(&event);
        if event.key() == Key::Escape {
            act(store, |notebook| notebook.query = String::new());
        }
    };
    rsx! {
        div { class: "flex min-h-0 w-full flex-1 flex-col",
            header { class: "flex shrink-0 flex-col gap-2 p-3 pb-2",
                div { class: "flex h-9 items-center gap-1.5",
                    Button {
                        variant: ButtonVariant::Ghost,
                        size: ButtonSize::Icon,
                        class: "@4xl:hidden",
                        aria_label: "Open folders and tags",
                        "data-sheet-open": "folders",
                        onclick: move |_| on_open_nav.call(()),
                        MenuIcon {}
                    }
                    div { class: "min-w-0 flex-1 ps-1",
                        h1 { class: "truncate text-sm font-semibold", {notebook.view_name()} }
                        p { class: "text-muted-foreground text-xs tabular-nums", {count_of(count, "note", None)} }
                    }
                    if is_trash {
                        Button {
                            variant: ButtonVariant::Ghost,
                            size: ButtonSize::Sm,
                            disabled: notebook.count_in(&View::Trash) == 0,
                            onclick: move |_| act(store, |notebook| notebook.doomed = Some(Doomed::Trash)),
                            "Empty trash"
                        }
                    } else {
                        Button {
                            variant: ButtonVariant::Ghost,
                            size: ButtonSize::Icon,
                            aria_label: "New note",
                            onclick: move |_| write_note(store),
                            PenIcon {}
                        }
                    }
                }
                div { role: "search", class: "relative",
                    SearchIcon { class: "text-muted-foreground pointer-events-none absolute top-1/2 left-2.5 size-4 -translate-y-1/2" }
                    Input {
                        r#type: "search",
                        "data-note-search": "true",
                        aria_label: "Search in these notes",
                        placeholder: "Search in these notes",
                        class: "ps-8",
                        value: query.clone(),
                        on_value_change: move |text: String| act(store, |notebook| notebook.query = text),
                        onkeydown: press,
                    }
                }
            }
            if notes.is_empty() {
                EmptyList { store, is_searching }
            }
            ul { class: "flex min-h-0 flex-1 flex-col gap-px overflow-y-auto px-2 pb-3",
                for note in notes {
                    NoteRow {
                        key: "{note.id}",
                        store,
                        is_open: notebook.open == Some(note.id),
                        query: query.clone(),
                        note,
                    }
                }
            }
        }
    }
}
