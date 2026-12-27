use dioxus::prelude::*;
use ndekoui_dioxus::cn;
use ndekoui_dioxus::icons::{TagIcon, XIcon};

use crate::components::words::count_of;
use crate::components::badge::{Badge, BadgeVariant};
use crate::components::button::{Button, ButtonSize, ButtonVariant};
use crate::components::dropdown_menu::{
    DropdownMenu, DropdownMenuCheckboxItem, DropdownMenuContent, DropdownMenuTrigger,
};
use crate::components::segments::{Segment, Segments};

use self::parts::library::{CARD, ENTER, NOTES, Note};

const TAGS: [&str; 4] = ["Planning", "Research", "Farm", "Home"];

const TAG_BUTTON: &str = "hairline-ring ring-border bg-card focus-visible:ring-ring/40 flex h-7 cursor-pointer items-center gap-1.5 rounded-md px-2 text-xs outline-none transition-[background-color,color,scale] duration-150 hover:bg-foreground/[0.04] focus-visible:ring-[3px] active:scale-[0.97] aria-pressed:bg-primary/10 aria-pressed:text-primary-ink aria-pressed:ring-primary/30 disabled:pointer-events-none disabled:opacity-50";

const ADD_TAG: &str = "text-muted-foreground hover:text-foreground hover:bg-foreground/5 focus-visible:ring-ring/25 flex size-6 cursor-pointer items-center justify-center rounded-md outline-none transition-colors focus-visible:ring-[3px] [&_svg]:size-3.5";

#[derive(Clone, Debug, PartialEq)]
struct TaggedNote {
    note: Note,
    tags: Vec<&'static str>,
}

fn first_notes() -> Vec<TaggedNote> {
    let notes = NOTES.iter().take(6);
    notes
        .map(|note| TaggedNote {
            note: *note,
            tags: note.tags.to_vec(),
        })
        .collect()
}

fn matches(note: &TaggedNote, chosen: &[&'static str], needs_all: bool) -> bool {
    if chosen.is_empty() {
        return true;
    }
    let mut wanted = chosen.iter();
    if needs_all {
        return wanted.all(|tag| note.tags.contains(tag));
    }
    wanted.any(|tag| note.tags.contains(tag))
}

fn count_with(notes: &[TaggedNote], tag: &str) -> usize {
    let tagged = notes.iter().filter(|note| note.tags.contains(&tag));
    tagged.count()
}

fn toggle_tag(tags: &mut Vec<&'static str>, tag: &'static str) {
    if tags.contains(&tag) {
        tags.retain(|kept| *kept != tag);
        return;
    }
    tags.push(tag);
}

fn retag(notes: &mut [TaggedNote], id: &str, tag: &'static str) {
    let found = notes.iter_mut().find(|note| note.note.id == id);
    if let Some(note) = found {
        toggle_tag(&mut note.tags, tag);
    }
}

fn mode_segments() -> Vec<Segment> {
    vec![
        Segment::new("any", "Any tag"),
        Segment::new("all", "All tags"),
    ]
}

#[component]
fn TagMenu(note: TaggedNote, on_toggle: EventHandler<&'static str>) -> Element {
    rsx! {
        DropdownMenu {
            DropdownMenuTrigger { class: ADD_TAG, aria_label: "Change the tags of {note.note.title}",
                TagIcon {}
            }
            DropdownMenuContent {
                for tag in TAGS {
                    DropdownMenuCheckboxItem {
                        key: "{tag}",
                        checked: note.tags.contains(&tag),
                        on_checked_change: move |_| on_toggle.call(tag),
                        "{tag}"
                    }
                }
            }
        }
    }
}

#[component]
pub fn Notes05() -> Element {
    let mut notes = use_signal(first_notes);
    let mut chosen = use_signal(Vec::<&'static str>::new);
    let mut mode = use_signal(|| "any".to_string());
    let needs_all = mode() == "all";
    let kept: Vec<TaggedNote> = notes()
        .into_iter()
        .filter(|note| matches(note, &chosen.read(), needs_all))
        .collect();
    let has_filter = !chosen.read().is_empty();
    rsx! {
        section { aria_label: "Notes by tag", class: "flex w-full max-w-3xl flex-col gap-4",
            div { class: "flex flex-wrap items-center gap-2",
                for tag in TAGS {
                    button {
                        key: "{tag}",
                        r#type: "button",
                        class: TAG_BUTTON,
                        aria_pressed: "{chosen.read().contains(&tag)}",
                        onclick: move |_| toggle_tag(&mut chosen.write(), tag),
                        "{tag}"
                        span { class: "text-muted-foreground tabular-nums", {count_with(&notes.read(), tag).to_string()} }
                    }
                }
                Segments {
                    class: "ml-auto",
                    label: "How tags combine",
                    value: mode(),
                    segments: mode_segments(),
                    on_value_change: move |next| mode.set(next),
                }
            }
            div { class: "flex h-7 items-center gap-2",
                p { role: "status", class: "text-muted-foreground text-xs tabular-nums", {count_of(kept.len(), "note", None)} }
                if has_filter {
                    Button {
                        variant: ButtonVariant::Ghost,
                        size: ButtonSize::Sm,
                        onclick: move |_| chosen.set(Vec::new()),
                        XIcon {}
                        "Clear filters"
                    }
                }
            }
            if kept.is_empty() {
                div { class: cn(&[CARD, "text-muted-foreground px-6 py-12 text-center text-[13px] text-pretty"]),
                    "No note carries this mix of tags. Switch to any tag, or clear the filters."
                }
            }
            ul { class: "grid gap-3 sm:grid-cols-2",
                for note in kept {
                    li { key: "{note.note.id}", class: cn(&[CARD, ENTER, "flex flex-col gap-2 p-4"]),
                        h3 { class: "truncate text-sm font-medium", {note.note.title} }
                        p { class: "text-muted-foreground line-clamp-2 text-[13px]", {note.note.body} }
                        div { class: "mt-auto flex min-h-6 items-center gap-1.5 pt-1",
                            for tag in note.tags.iter() {
                                Badge { key: "{tag}", variant: BadgeVariant::Secondary, "{tag}" }
                            }
                            div { class: "ml-auto",
                                TagMenu {
                                    note: note.clone(),
                                    on_toggle: move |tag| retag(&mut notes.write(), note.note.id, tag),
                                }
                            }
                        }
                    }
                }
            }
        }
    }
}

/// The parts this component shares with others of its category.
pub mod parts;
