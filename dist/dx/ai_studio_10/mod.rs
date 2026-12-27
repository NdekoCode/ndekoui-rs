use dioxus::prelude::*;

use ndekoui_dioxus::icons::{ChevronDownIcon, PencilIcon};
use ndekoui_dioxus::{cn, use_id};

use crate::components::words::count_of;
use crate::components::avatar::Avatar;
use crate::components::badge::{Badge, BadgeVariant};
use crate::components::button::{Button, ButtonSize, ButtonVariant};
use crate::components::dropdown_menu::{
    DropdownMenu, DropdownMenuContent, DropdownMenuGroup, DropdownMenuItem, DropdownMenuLabel,
    DropdownMenuSeparator, DropdownMenuTrigger,
};
use crate::components::input::Input;
use crate::components::live_region::LiveRegion;
use crate::components::page_moves::focus_on;

use self::parts::panel::{HINT, PanelCard, focus_on_mount};

const TRIGGER: &str = "focus-visible:ring-ring/25 hover:bg-foreground/[0.05] data-popup-open:bg-foreground/[0.05] -mx-1.5 inline-flex items-center gap-1 rounded-md px-1.5 py-0.5 text-start text-[13px] wrap-anywhere font-medium outline-none transition-colors duration-150 focus-visible:ring-[3px] [&_svg]:size-3 [&_svg]:text-muted-foreground";

const LINE: &str = "grid grid-cols-[2rem_minmax(0,1fr)] gap-x-3 rounded-lg px-2 py-2.5";

struct Line {
    speaker: usize,
    at: &'static str,
    confidence: u32,
    text: &'static str,
}

static LINES: [Line; 6] = [
    Line {
        speaker: 0,
        at: "0:04",
        confidence: 97,
        text: "Thanks for coming. I want to leave with one date for the spring opening.",
    },
    Line {
        speaker: 1,
        at: "0:11",
        confidence: 94,
        text: "The floor is ready on the ninth, so any day after that works for me.",
    },
    Line {
        speaker: 0,
        at: "0:19",
        confidence: 58,
        text: "The lights arrive on the eleventh, I would not promise anything before.",
    },
    Line {
        speaker: 2,
        at: "0:27",
        confidence: 91,
        text: "Then I print the invitations for the fourteenth.",
    },
    Line {
        speaker: 1,
        at: "0:33",
        confidence: 61,
        text: "Can we keep one day in hand, in case the lights are late?",
    },
    Line {
        speaker: 0,
        at: "0:40",
        confidence: 96,
        text: "Good. The fifteenth it is, and we confirm on the twelfth.",
    },
];

const SURE_FROM: u32 = 80;

type Speakers = [usize; LINES.len()];

#[derive(Clone, PartialEq)]
struct Snapshot {
    names: Vec<String>,
    speakers: Speakers,
}

fn starting_snapshot() -> Snapshot {
    let mut speakers = [0; LINES.len()];
    for (index, line) in LINES.iter().enumerate() {
        speakers[index] = line.speaker;
    }
    let names = ["Speaker 1", "Speaker 2", "Speaker 3"];
    Snapshot {
        names: names.map(String::from).to_vec(),
        speakers,
    }
}

fn renamed(snapshot: &Snapshot, speaker: usize, name: &str) -> Snapshot {
    let mut next = snapshot.clone();
    next.names[speaker] = name.to_string();
    next
}

fn reassigned(snapshot: &Snapshot, line: usize, speaker: usize) -> Snapshot {
    let mut next = snapshot.clone();
    next.speakers[line] = speaker;
    next
}

fn is_unsure(line: usize, snapshot: &Snapshot, checked: &[usize]) -> bool {
    let is_low = LINES[line].confidence < SURE_FROM;
    let is_moved = snapshot.speakers[line] != LINES[line].speaker;
    let is_checked = checked.contains(&line);
    is_low && !is_moved && !is_checked
}

fn unsure_count(snapshot: &Snapshot, checked: &[usize]) -> usize {
    let lines = 0..LINES.len();
    lines
        .filter(|line| is_unsure(*line, snapshot, checked))
        .count()
}

fn status_of(unsure: usize) -> String {
    if unsure == 0 {
        return "Every line has its speaker.".to_string();
    }
    let lines = count_of(unsure, "line", None);
    format!("{lines} to check: the voices sound alike there.")
}

fn line_count_of(snapshot: &Snapshot, speaker: usize) -> String {
    let spoken = snapshot.speakers.iter();
    let count = spoken.filter(|current| **current == speaker).count();
    count_of(count, "line", None)
}

fn line_class_of(is_open: bool) -> &'static str {
    if is_open {
        return "bg-warning/10 transition-colors duration-200";
    }
    "transition-colors duration-200"
}

fn is_name_ready(name: &str) -> bool {
    !name.trim().is_empty()
}

fn avatar_seed_of(speaker: usize) -> String {
    format!("voice-{speaker}")
}

fn rename_id_of(base: &str, speaker: usize) -> String {
    format!("{base}-rename-{speaker}")
}

#[component]
pub fn AiStudio10() -> Element {
    let mut snapshot = use_signal(starting_snapshot);
    let mut checked = use_signal(Vec::<usize>::new);
    let mut editing = use_signal(|| None::<usize>);
    let mut draft = use_signal(String::new);
    let id = use_id();
    let base = use_signal(|| id);
    let current = snapshot();
    let unsure = unsure_count(&current, &checked.read());

    let mut start_edit = move |speaker: usize| {
        draft.set(snapshot.peek().names[speaker].clone());
        editing.set(Some(speaker));
    };
    let mut stop_edit = move |speaker: usize| {
        editing.set(None);
        focus_on(&rename_id_of(&base.peek(), speaker));
    };
    let save = move |event: FormEvent| {
        event.prevent_default();
        let speaker = *editing.peek();
        let Some(speaker) = speaker else {
            return;
        };
        let name = draft.peek().trim().to_string();
        if !is_name_ready(&name) {
            return;
        }
        let next = renamed(&snapshot.peek(), speaker, &name);
        snapshot.set(next);
        stop_edit(speaker);
    };

    rsx! {
        PanelCard {
            class: "max-w-2xl",
            title: "Opening day, planning call",
            hint: status_of(unsure),
            note: "Fictional recording. Name a speaker once and every line follows.",
            div { class: "flex flex-wrap gap-2",
                for speaker in 0..current.names.len() {
                    if editing() == Some(speaker) {
                        form { key: "{speaker}", class: "flex items-center gap-1.5", onsubmit: save,
                            Input {
                                value: draft(),
                                class: "w-36",
                                aria_label: "Name of the speaker",
                                onmounted: focus_on_mount,
                                on_value_change: move |next: String| draft.set(next),
                                onkeydown: move |event: KeyboardEvent| {
                                    if event.key() == Key::Escape {
                                        stop_edit(speaker);
                                    }
                                },
                            }
                            Button { r#type: "submit", disabled: !is_name_ready(&draft.read()), "Save name" }
                        }
                    } else {
                        Button {
                            key: "{speaker}",
                            variant: ButtonVariant::Outline,
                            class: "max-w-full",
                            id: rename_id_of(&base.peek(), speaker),
                            aria_label: "Rename {current.names[speaker]}",
                            onclick: move |_| start_edit(speaker),
                            Avatar { seed: avatar_seed_of(speaker), class: "size-4" }
                            span { class: "truncate", "{current.names[speaker]}" }
                            span { class: "text-muted-foreground text-xs", {line_count_of(&current, speaker)} }
                            PencilIcon { class: "text-muted-foreground size-3" }
                        }
                    }
                }
            }
            ol { class: "-mx-2 flex flex-col gap-0.5",
                for (index, line) in LINES.iter().enumerate() {
                    {
                        let speaker = current.speakers[index];
                        let is_open = is_unsure(index, &current, &checked.read());
                        rsx! {
                            li { key: "{index}", class: cn(&[LINE, line_class_of(is_open)]),
                                Avatar { seed: avatar_seed_of(speaker), class: "mt-0.5 size-8" }
                                div { class: "min-w-0",
                                    div { class: "flex flex-wrap items-center gap-x-2 gap-y-1",
                                        DropdownMenu {
                                            DropdownMenuTrigger { class: TRIGGER,
                                                "{current.names[speaker]}"
                                                ChevronDownIcon {}
                                            }
                                            DropdownMenuContent {
                                                DropdownMenuGroup {
                                                    DropdownMenuLabel { "Who says this" }
                                                    for option in 0..current.names.len() {
                                                        DropdownMenuItem {
                                                            key: "{option}",
                                                            onclick: move |_| {
                                                                let next = reassigned(&snapshot.peek(), index, option);
                                                                snapshot.set(next);
                                                                checked.write().push(index);
                                                            },
                                                            Avatar { seed: avatar_seed_of(option), class: "size-4" }
                                                            "{current.names[option]}"
                                                        }
                                                    }
                                                }
                                                DropdownMenuSeparator {}
                                                DropdownMenuItem { onclick: move |_| start_edit(speaker),
                                                    PencilIcon {}
                                                    "Rename this speaker"
                                                }
                                            }
                                        }
                                        span { class: "text-muted-foreground text-xs tabular-nums", "{line.at}" }
                                        if is_open {
                                            Badge { variant: BadgeVariant::Warning, "{line.confidence}% sure" }
                                        }
                                    }
                                    p { class: "text-[13px] leading-relaxed text-pretty", "{line.text}" }
                                    if is_open {
                                        Button {
                                            size: ButtonSize::Sm,
                                            variant: ButtonVariant::Link,
                                            class: "h-auto max-w-full px-0 pt-1 text-start wrap-anywhere whitespace-normal",
                                            onclick: move |_| checked.write().push(index),
                                            "Yes, this is {current.names[speaker]}"
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
            }
            p { class: HINT, "Click a name in the transcript to give the line to someone else." }
            LiveRegion { message: status_of(unsure) }
        }
    }
}

/// The parts this component shares with others of its category.
pub mod parts;
