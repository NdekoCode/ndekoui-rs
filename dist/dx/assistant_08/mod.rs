use dioxus::prelude::*;

use ndekoui_dioxus::icons::{CheckIcon, PencilIcon, PlusIcon, Trash2Icon, UndoIcon, XIcon};
use ndekoui_dioxus::{cn, use_id};

use crate::components::words::count_of;
use crate::components::button::{Button, ButtonSize, ButtonVariant};
use crate::components::input::Input;
use crate::components::label::Label;
use crate::components::page_moves::focus_on;
use crate::components::switch::Switch;

use self::parts::panel::{ENTER, HINT, PanelCard, WELL, focus_on_mount};

const START: [(&str, &str); 5] = [
    ("Prefers short replies", "You said it on 3 June"),
    (
        "Works from Bergen, Monday to Thursday",
        "From your calendar, 28 May",
    ),
    ("Eats no nuts", "You said it on 12 May"),
    ("Writes to clients in English", "Noticed in 14 emails"),
    ("Visits the workshop this Friday", "Forgotten after Friday"),
];

#[derive(Clone, PartialEq)]
struct Memory {
    id: usize,
    text: String,
    origin: String,
}

#[derive(Clone, PartialEq)]
struct Forgotten {
    place: usize,
    memory: Memory,
}

fn starting_memories() -> Vec<Memory> {
    let entries = START.into_iter().enumerate();
    let memories = entries.map(|(id, (text, origin))| Memory {
        id,
        text: text.to_string(),
        origin: origin.to_string(),
    });
    memories.collect()
}

fn next_id_of(memories: &[Memory]) -> usize {
    let highest = memories.iter().map(|memory| memory.id).max();
    let after = highest.map_or(0, |highest| highest + 1);
    after.max(START.len())
}

fn edit_id_of(base: &str, id: usize) -> String {
    format!("{base}-edit-{id}")
}

fn undo_id_of(base: &str) -> String {
    format!("{base}-undo")
}

fn status_of(count: usize, is_on: bool) -> String {
    let things = count_of(count, "thing", None);
    if !is_on {
        return format!("Paused. {things} kept, none used");
    }
    format!("{things} remembered")
}

fn list_class_of(is_on: bool) -> &'static str {
    if is_on {
        return "flex flex-col gap-1.5 transition-opacity duration-200";
    }
    "flex flex-col gap-1.5 opacity-55 transition-opacity duration-200"
}

fn rewritten(memories: &[Memory], id: usize, text: &str) -> Vec<Memory> {
    let mut next = memories.to_vec();
    for memory in next.iter_mut() {
        if memory.id == id {
            memory.text = text.to_string();
            memory.origin = "Edited by you, just now".to_string();
        }
    }
    next
}

#[component]
pub fn Assistant08() -> Element {
    let mut memories = use_signal(starting_memories);
    let mut is_on = use_signal(|| true);
    let mut editing = use_signal(|| None::<usize>);
    let mut draft = use_signal(String::new);
    let mut added = use_signal(String::new);
    let mut forgotten = use_signal(|| None::<Forgotten>);
    let base_id = use_id();
    let base = use_signal(|| base_id);
    let count = memories.read().len();
    let mut stop_edit = move |id: usize| {
        editing.set(None);
        focus_on(&edit_id_of(&base.peek(), id));
    };
    let mut save = move |id: usize| {
        let text = draft.peek().trim().to_string();
        if !text.is_empty() {
            let next = rewritten(&memories.peek(), id, &text);
            memories.set(next);
        }
        stop_edit(id);
    };
    let mut forget = move |place: usize| {
        let memory = memories.write().remove(place);
        forgotten.set(Some(Forgotten { place, memory }));
        editing.set(None);
        focus_on(&undo_id_of(&base.peek()));
    };
    let bring_back = move |_| {
        let last = forgotten.write().take();
        if let Some(last) = last {
            let place = last.place.min(memories.peek().len());
            let id = next_id_of(&memories.peek());
            let memory = Memory { id, ..last.memory };
            memories.write().insert(place, memory);
            focus_on(&edit_id_of(&base.peek(), id));
        }
    };
    let add = move |event: FormEvent| {
        event.prevent_default();
        let text = added.peek().trim().to_string();
        if text.is_empty() {
            return;
        }
        let id = next_id_of(&memories.peek());
        let origin = "Added by you, just now".to_string();
        memories.write().insert(0, Memory { id, text, origin });
        added.set(String::new());
    };

    rsx! {
        PanelCard {
            class: "max-w-lg",
            title: "What the assistant remembers",
            hint: "Used in every new chat. Correct it or make it forget.",
            note: "Example entries.",
            action: rsx! {
                Label { class: "font-normal",
                    "Use memory"
                    Switch { checked: is_on(), on_checked_change: move |next: bool| is_on.set(next) }
                }
            },
            form { class: "flex gap-1.5", onsubmit: add,
                Input {
                    value: added(),
                    aria_label: "Something to remember",
                    placeholder: "Something to remember",
                    on_value_change: move |next: String| added.set(next),
                }
                Button { r#type: "submit", variant: ButtonVariant::Outline,
                    PlusIcon {}
                    "Remember"
                }
            }
            if count == 0 {
                p { class: "text-muted-foreground py-8 text-center text-[13px]", "Nothing is remembered. New chats start from zero." }
            }
            ul { class: list_class_of(is_on()),
                for (place, memory) in memories().into_iter().enumerate() {
                    li { key: "{memory.id}", class: cn(&[WELL, ENTER, "flex min-h-14 items-center gap-1 py-2 ps-3 pe-2"]),
                        if editing() == Some(memory.id) {
                            form {
                                class: "flex min-w-0 flex-1 items-center gap-1",
                                onsubmit: move |event: FormEvent| {
                                    event.prevent_default();
                                    save(memory.id);
                                },
                                onkeydown: move |event: KeyboardEvent| {
                                    if event.key() == Key::Escape {
                                        stop_edit(memory.id);
                                    }
                                },
                                Input {
                                    value: draft(),
                                    class: "bg-card",
                                    aria_label: "Edit this memory",
                                    onmounted: focus_on_mount,
                                    on_value_change: move |next: String| draft.set(next),
                                }
                                Button { r#type: "submit", size: ButtonSize::IconSm, variant: ButtonVariant::Ghost, aria_label: "Save",
                                    CheckIcon {}
                                }
                                Button {
                                    size: ButtonSize::IconSm,
                                    variant: ButtonVariant::Ghost,
                                    aria_label: "Cancel the edit",
                                    onclick: move |_| stop_edit(memory.id),
                                    XIcon {}
                                }
                            }
                        } else {
                            div { class: "min-w-0 flex-1",
                                p { class: "text-[13px] break-words", "{memory.text}" }
                                p { class: HINT, "{memory.origin}" }
                            }
                            Button {
                                size: ButtonSize::IconSm,
                                variant: ButtonVariant::Ghost,
                                id: edit_id_of(&base.peek(), memory.id),
                                aria_label: "Edit: {memory.text}",
                                onclick: {
                                    let text = memory.text.clone();
                                    move |_| {
                                        draft.set(text.clone());
                                        editing.set(Some(memory.id));
                                    }
                                },
                                PencilIcon {}
                            }
                            Button {
                                size: ButtonSize::IconSm,
                                variant: ButtonVariant::Ghost,
                                aria_label: "Forget: {memory.text}",
                                onclick: move |_| forget(place),
                                Trash2Icon {}
                            }
                        }
                    }
                }
            }
            div { class: "flex min-h-8 items-center justify-between gap-2",
                span { "aria-live": "polite", class: HINT, {status_of(count, is_on())} }
                if let Some(last) = forgotten() {
                    Button {
                        size: ButtonSize::Sm,
                        variant: ButtonVariant::Ghost,
                        class: "min-w-0",
                        id: undo_id_of(&base.peek()),
                        aria_label: "Bring back: {last.memory.text}",
                        onclick: bring_back,
                        UndoIcon {}
                        "Bring back the last one"
                    }
                }
            }
        }
    }
}

/// The parts this component shares with others of its category.
pub mod parts;
