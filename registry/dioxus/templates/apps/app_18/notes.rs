use dioxus::prelude::*;
use ndekoui_dioxus::icons::{PlusIcon, TrashIcon};

use crate::components::ui::audio_player::MediaPlayer;
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::empty_state::EmptyState;
use crate::components::ui::textarea::Textarea;

use super::model::{Course, Note, clock_of};

const STAMP: &str = "text-primary-ink hover:bg-primary/10 focus-visible:ring-ring/25 h-6 shrink-0 cursor-pointer rounded-md px-1.5 text-xs font-medium tabular-nums outline-none transition-colors duration-150 focus-visible:ring-[3px]";

#[component]
fn NoteRow(note: Note, course: Signal<Course>, player: MediaPlayer) -> Element {
    let mut course = course;
    let id = note.id;
    let at = note.at;
    let clock = clock_of(at);
    rsx! {
        li { class: "group flex items-start gap-2 rounded-lg p-2 transition-[opacity,translate] duration-200 starting:-translate-y-1 starting:opacity-0 motion-reduce:transition-none",
            button {
                r#type: "button",
                aria_label: "Go to {clock}",
                class: STAMP,
                onclick: move |_| player.seek(at),
                "{clock}"
            }
            p { class: "min-w-0 flex-1 pt-0.5 text-[13px] wrap-anywhere", "{note.text}" }
            Button {
                variant: ButtonVariant::Ghost,
                size: ButtonSize::IconSm,
                aria_label: "Delete the note at {clock}",
                onclick: move |_| course.write().drop_note(id),
                TrashIcon {}
            }
        }
    }
}

#[component]
fn AddLabel(player: MediaPlayer) -> Element {
    let clock = clock_of(player.position());
    rsx! {
        span { class: "tabular-nums", "Add at {clock}" }
    }
}

#[component]
pub fn Notes(course: Signal<Course>, player: MediaPlayer) -> Element {
    let mut course = course;
    let notes = course.read().shown_notes();
    let draft = course.read().draft.clone();
    let is_blank = draft.trim().is_empty();
    let add = move |event: FormEvent| {
        event.prevent_default();
        let at = player.position();
        course.write().add_note(at);
    };
    rsx! {
        div { class: "flex flex-col gap-3",
            form {
                onsubmit: add,
                onkeydown: move |event: KeyboardEvent| event.stop_propagation(),
                class: "flex flex-col gap-2 px-1",
                Textarea {
                    aria_label: "Your note",
                    placeholder: "What do you want to remember",
                    rows: "2",
                    value: draft,
                    on_value_change: move |text: String| course.write().draft = text,
                }
                Button {
                    r#type: "submit",
                    variant: ButtonVariant::Outline,
                    size: ButtonSize::Sm,
                    disabled: is_blank,
                    class: "self-end",
                    PlusIcon {}
                    AddLabel { player }
                }
            }
            if notes.is_empty() {
                EmptyState { title: "No note on this lesson", description: "A note keeps the moment you wrote it." }
            }
            ul { "aria-label": "Notes of this lesson", class: "flex flex-col",
                for note in notes {
                    NoteRow { key: "{note.id}", note, course, player }
                }
            }
        }
    }
}
