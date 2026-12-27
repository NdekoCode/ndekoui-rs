use dioxus::prelude::*;
use ndekoui_dioxus::cn;
use ndekoui_dioxus::icons::{PinIcon, PinOffIcon};

use crate::components::button::{Button, ButtonSize, ButtonVariant};
use crate::components::live_region::LiveRegion;

use self::parts::library::{CARD, ENTER, NOTES, Note, note_of};

const MOST_PINS: usize = 3;

const GRID: &str = "grid grid-cols-1 gap-3 sm:grid-cols-2 lg:grid-cols-3";

const HEADING: &str = "text-muted-foreground flex items-center gap-2 text-xs";

const EMPTY: &str = "text-muted-foreground flex min-h-24 items-center justify-center rounded-xl border border-dashed border-foreground/15 px-6 text-center text-[13px] text-pretty";

const PIN: &str = "text-muted-foreground -mt-1 -mr-1.5 aria-pressed:text-primary-ink";

fn rest_of(pinned: &[&'static str]) -> Vec<&'static Note> {
    NOTES
        .iter()
        .filter(|note| !pinned.contains(&note.id))
        .collect()
}

fn pinned_notes(pinned: &[&'static str]) -> Vec<&'static Note> {
    pinned.iter().filter_map(|id| note_of(id)).collect()
}

fn toggle_pin(pinned: &mut Vec<&'static str>, note: &'static Note) -> String {
    let title = note.title;
    if pinned.contains(&note.id) {
        pinned.retain(|id| *id != note.id);
        return format!("{title} is no longer pinned");
    }
    if pinned.len() >= MOST_PINS {
        return format!("Only {MOST_PINS} notes can be pinned. Unpin one first.");
    }
    pinned.push(note.id);
    format!("{title} is pinned")
}

fn pin_label_of(is_pinned: bool, title: &str) -> String {
    if is_pinned {
        return format!("Unpin {title}");
    }
    format!("Pin {title}")
}

#[component]
fn NoteCard(note: Note, is_pinned: bool, is_full: bool, on_toggle: EventHandler<()>) -> Element {
    let is_blocked = is_full && !is_pinned;
    rsx! {
        li { class: cn(&[CARD, ENTER, "flex h-36 flex-col gap-2 p-4"]),
            div { class: "flex items-start justify-between gap-2",
                h4 { class: "min-w-0 truncate text-sm font-medium", {note.title} }
                Button {
                    variant: ButtonVariant::Ghost,
                    size: ButtonSize::IconSm,
                    class: PIN,
                    disabled: is_blocked,
                    aria_pressed: "{is_pinned}",
                    aria_label: pin_label_of(is_pinned, note.title),
                    onclick: move |_| on_toggle.call(()),
                    if is_pinned {
                        PinOffIcon {}
                    } else {
                        PinIcon {}
                    }
                }
            }
            p { class: "text-muted-foreground line-clamp-3 text-[13px]", {note.body} }
            p { class: "text-muted-foreground mt-auto text-xs tabular-nums", {note.edited} }
        }
    }
}

#[component]
pub fn Notes07() -> Element {
    let mut pinned = use_signal(|| vec!["harvest", "budget"]);
    let mut message = use_signal(String::new);
    let count = pinned.read().len();
    let is_full = count >= MOST_PINS;
    let mut toggle = move |note: &'static Note| {
        let next = toggle_pin(&mut pinned.write(), note);
        message.set(next);
    };
    rsx! {
        section { aria_label: "Pinned notes", class: "flex w-full max-w-4xl flex-col gap-6",
            div { class: "flex flex-col gap-3",
                h3 { class: HEADING,
                    PinIcon { class: "size-3.5" }
                    "Pinned"
                    span { class: "tabular-nums", "{count} of {MOST_PINS}" }
                }
                if count == 0 {
                    p { class: EMPTY, "Pin a note to keep it at the top." }
                }
                ul { class: GRID,
                    for note in pinned_notes(&pinned.read()) {
                        NoteCard {
                            key: "{note.id}",
                            note: *note,
                            is_pinned: true,
                            is_full,
                            on_toggle: move |_| toggle(note),
                        }
                    }
                }
            }
            div { class: "flex flex-col gap-3",
                h3 { class: HEADING, "Other notes" }
                ul { class: GRID,
                    for note in rest_of(&pinned.read()) {
                        NoteCard {
                            key: "{note.id}",
                            note: *note,
                            is_pinned: false,
                            is_full,
                            on_toggle: move |_| toggle(note),
                        }
                    }
                }
            }
            if is_full {
                p { class: "text-muted-foreground text-xs", "Three notes are pinned. Unpin one to pin another." }
            }
            LiveRegion { message: message() }
        }
    }
}

/// The parts this component shares with others of its category.
pub mod parts;
