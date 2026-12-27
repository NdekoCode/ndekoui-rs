use dioxus::prelude::*;
use ndekoui_dioxus::cn;
use ndekoui_dioxus::icons::{ArrowLeftIcon, SearchIcon, StickyNoteIcon};

use crate::components::words::count_of;
use crate::components::badge::{Badge, BadgeVariant};
use crate::components::button::{Button, ButtonSize, ButtonVariant};
use crate::components::input::Input;
use crate::components::live_region::LiveRegion;

use self::parts::library::{CARD, ENTER, NOTES, Note, has_text, stepped};
use self::parts::marked_text::MarkedText;

const SHELL: &str =
    "w-full max-w-3xl overflow-hidden sm:grid sm:h-[26rem] sm:grid-cols-[17rem_1fr]";

const ROW: &str = "flex w-full cursor-pointer flex-col gap-0.5 rounded-md px-2.5 py-2 text-left outline-none transition-colors duration-150 hover:bg-foreground/[0.04] focus-visible:ring-[3px] focus-visible:ring-ring/25 data-selected:bg-foreground/[0.06]";

const LIST_PANE: &str = "flex min-h-0 flex-col gap-2 p-2 sm:bg-foreground/[0.02] data-covered:hidden sm:data-covered:flex";

const READ_PANE: &str =
    "flex min-h-0 flex-col overflow-y-auto p-5 data-closed:hidden sm:data-closed:flex";

fn found_notes(query: &str) -> Vec<&'static Note> {
    NOTES.iter().filter(|note| has_text(note, query)).collect()
}

fn shown_note(found: &[&'static Note], selected: &str) -> Option<&'static Note> {
    let kept = found.iter().find(|note| note.id == selected);
    kept.or(found.first()).copied()
}

fn stepped_id(found: &[&'static Note], selected: &str, is_down: bool) -> Option<&'static str> {
    let shown = shown_note(found, selected)?;
    let index = found.iter().position(|note| note.id == shown.id)?;
    let next = stepped(index, found.len(), is_down);
    found.get(next).map(|note| note.id)
}

fn result_text_of(query: &str, count: usize) -> String {
    if query.trim().is_empty() {
        return String::new();
    }
    let counted = count_of(count, "note", None);
    format!("{counted} found")
}

#[component]
fn NoteRow(note: Note, query: String, is_selected: bool, on_open: EventHandler<()>) -> Element {
    rsx! {
        button {
            r#type: "button",
            class: ROW,
            "data-selected": is_selected.then_some("true"),
            aria_current: is_selected.then_some("true"),
            onclick: move |_| on_open.call(()),
            span { class: "w-full truncate text-[13px] font-medium",
                MarkedText { text: note.title, query: query.clone() }
            }
            span { class: "text-muted-foreground line-clamp-2 text-xs",
                MarkedText { text: note.body, query }
            }
            span { class: "text-muted-foreground mt-0.5 text-[11px] tabular-nums", {note.edited} }
        }
    }
}

#[component]
fn NotePage(note: Note, query: String) -> Element {
    rsx! {
        article { class: cn(&[ENTER, "flex flex-col gap-3"]),
            p { class: "text-muted-foreground text-xs", "Edited {note.edited}" }
            h3 { class: "text-lg font-semibold text-balance",
                MarkedText { text: note.title, query: query.clone() }
            }
            div { class: "flex flex-wrap gap-1.5",
                for tag in note.tags {
                    Badge { key: "{tag}", variant: BadgeVariant::Secondary, "{tag}" }
                }
            }
            p { class: "text-sm leading-6 whitespace-pre-line",
                MarkedText { text: note.body, query }
            }
        }
    }
}

#[component]
pub fn Notes01() -> Element {
    let mut query = use_signal(String::new);
    let mut selected = use_signal(|| NOTES[0].id);
    let mut is_reading = use_signal(|| false);
    let found = found_notes(&query.read());
    let shown = shown_note(&found, selected());
    let shown_id = shown.map(|note| note.id);
    let result_text = result_text_of(&query.read(), found.len());
    let press_key = move |event: KeyboardEvent| {
        let key = event.key();
        if key == Key::Escape {
            query.set(String::new());
            return;
        }
        if key == Key::Enter {
            is_reading.set(true);
            return;
        }
        let is_down = key == Key::ArrowDown;
        let is_arrow = is_down || key == Key::ArrowUp;
        if !is_arrow {
            return;
        }
        event.prevent_default();
        let found = found_notes(&query.peek());
        let next = stepped_id(&found, *selected.peek(), is_down);
        if let Some(next) = next {
            selected.set(next);
        }
    };
    rsx! {
        section { aria_label: "Notes", class: cn(&[CARD, SHELL]),
            div { class: LIST_PANE, "data-covered": is_reading().then_some("true"),
                div { class: "relative",
                    SearchIcon { class: "text-muted-foreground pointer-events-none absolute top-1/2 left-2.5 size-3.5 -translate-y-1/2" }
                    Input {
                        class: "pl-8",
                        r#type: "search",
                        placeholder: "Search notes",
                        aria_label: "Search notes",
                        value: query(),
                        on_value_change: move |text: String| query.set(text),
                        onkeydown: press_key,
                    }
                }
                LiveRegion { message: result_text }
                if found.is_empty() {
                    div { class: "flex flex-1 flex-col items-center justify-center gap-3 px-4 py-10 text-center",
                        p { class: "text-muted-foreground text-[13px] text-pretty",
                            "No note mentions this. Try a shorter word."
                        }
                        Button {
                            variant: ButtonVariant::Outline,
                            size: ButtonSize::Sm,
                            onclick: move |_| query.set(String::new()),
                            "Clear the search"
                        }
                    }
                }
                ul { class: "flex min-h-0 flex-col gap-0.5 overflow-y-auto",
                    for note in found.iter().copied() {
                        li { key: "{note.id}",
                            NoteRow {
                                note: *note,
                                query: query(),
                                is_selected: shown_id == Some(note.id),
                                on_open: move |_| {
                                    selected.set(note.id);
                                    is_reading.set(true);
                                },
                            }
                        }
                    }
                }
            }
            div { class: READ_PANE, "data-closed": (!is_reading()).then_some("true"),
                Button {
                    variant: ButtonVariant::Ghost,
                    size: ButtonSize::Sm,
                    class: "mb-3 -ml-2 w-fit sm:hidden",
                    onclick: move |_| is_reading.set(false),
                    ArrowLeftIcon {}
                    "All notes"
                }
                for note in shown {
                    NotePage { key: "{note.id}", note: *note, query: query() }
                }
                if shown.is_none() {
                    div { class: "text-muted-foreground m-auto flex flex-col items-center gap-2 text-[13px]",
                        StickyNoteIcon { class: "size-5" }
                        "Nothing to preview"
                    }
                }
            }
        }
    }
}

/// The parts this component shares with others of its category.
pub mod parts;
