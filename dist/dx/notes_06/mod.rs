use dioxus::prelude::*;
use ndekoui_dioxus::cn;
use ndekoui_dioxus::effect::{on_cleanup, start_timeout, use_cleanup_effect};
use ndekoui_dioxus::icons::{ClockIcon, HashIcon, InboxIcon};

use crate::components::badge::{Badge, BadgeVariant};
use crate::components::button::ButtonSize;
use crate::components::kbd::{Kbd, KbdGroup};
use crate::components::morph_button::{MorphButton, MorphLabels, MorphState};

use self::parts::library::ENTER;

const SAVE_MS: u64 = 700;

const DONE_MS: u64 = 1100;

const LIMIT: usize = 280;

const NEARLY_FULL: usize = 240;

const COMPOSER: &str = "bg-card hairline-ring ring-foreground/12 focus-within:ring-ring/25 flex flex-col rounded-xl shadow-[0_1px_2px_rgb(0_0_0/0.05)] transition-shadow duration-150 focus-within:ring-[3px]";

const FIELD: &str = "field-sizing-content max-h-48 min-h-20 w-full resize-none bg-transparent px-4 pt-3.5 pb-2 text-base leading-6 outline-none placeholder:text-muted-foreground md:text-sm";

const DAY_WORDS: [(&str, &str); 6] = [
    ("today", "Today"),
    ("tonight", "Tonight"),
    ("tomorrow", "Tomorrow"),
    ("monday", "Monday"),
    ("friday", "Friday"),
    ("weekend", "This weekend"),
];

#[derive(Clone, Debug, PartialEq)]
struct Capture {
    id: u32,
    text: String,
    tags: Vec<String>,
    reminder: Option<&'static str>,
}

fn is_trimmed(letter: char) -> bool {
    let is_kept = letter.is_alphanumeric() || letter == '-';
    !is_kept
}

fn tags_of(text: &str) -> Vec<String> {
    let mut tags = Vec::new();
    for word in text.split_whitespace() {
        let Some(name) = word.strip_prefix('#') else {
            continue;
        };
        let tag = name.trim_matches(is_trimmed).to_lowercase();
        let is_new = !tag.is_empty() && !tags.contains(&tag);
        if is_new {
            tags.push(tag);
        }
    }
    tags
}

fn reminder_of(text: &str) -> Option<&'static str> {
    text.split_whitespace().find_map(|word| {
        let plain = word.trim_matches(is_trimmed).to_lowercase();
        let found = DAY_WORDS.iter().find(|(day, _)| *day == plain);
        found.map(|(_, label)| *label)
    })
}

fn text_without_tags(text: &str) -> String {
    let words = text.split_whitespace();
    let kept: Vec<&str> = words.filter(|word| !word.starts_with('#')).collect();
    kept.join(" ")
}

fn capture_of(id: u32, text: &str) -> Capture {
    Capture {
        id,
        text: text_without_tags(text),
        tags: tags_of(text),
        reminder: reminder_of(text),
    }
}

fn first_captures() -> Vec<Capture> {
    vec![
        capture_of(2, "Call the framer about the poster on Friday #studio"),
        capture_of(1, "The bakery on Linden street closes at two #errands"),
    ]
}

fn count_class_of(count: usize) -> &'static str {
    if count > LIMIT {
        return "text-destructive-ink text-xs tabular-nums";
    }
    if count >= NEARLY_FULL {
        return "text-warning-foreground text-xs tabular-nums";
    }
    "sr-only"
}

fn labels() -> MorphLabels {
    MorphLabels::new("Save note", "Saving", "Saved")
}

#[component]
fn Found(tags: Vec<String>, reminder: Option<&'static str>) -> Element {
    rsx! {
        for label in reminder {
            Badge { key: "{label}", class: ENTER,
                ClockIcon {}
                "{label}"
            }
        }
        for tag in tags {
            Badge { key: "{tag}", variant: BadgeVariant::Secondary, class: ENTER,
                HashIcon {}
                "{tag}"
            }
        }
    }
}

#[component]
pub fn Notes06() -> Element {
    let mut text = use_signal(String::new);
    let mut state = use_signal(|| MorphState::Idle);
    let mut captures = use_signal(first_captures);
    let count = text.read().chars().count();
    let is_blank = text.read().trim().is_empty();
    let is_too_long = count > LIMIT;
    let is_idle = state() == MorphState::Idle;
    let cannot_save = is_blank || is_too_long;

    use_cleanup_effect(move || match state() {
        MorphState::Idle => {}
        MorphState::Busy => {
            let finish = move || {
                let typed = text.take();
                let id = captures.peek().len() as u32 + 1;
                captures.write().insert(0, capture_of(id, &typed));
                state.set(MorphState::Done);
            };
            let timer = start_timeout(finish, SAVE_MS);
            on_cleanup(move || timer.clear());
        }
        MorphState::Done => {
            let timer = start_timeout(move || state.set(MorphState::Idle), DONE_MS);
            on_cleanup(move || timer.clear());
        }
    });

    let mut save = move || {
        let is_busy = *state.peek() == MorphState::Busy;
        let typed = text.peek().clone();
        let is_empty = typed.trim().is_empty();
        let is_over = typed.chars().count() > LIMIT;
        let is_blocked = is_busy || is_empty;
        if is_blocked || is_over {
            return;
        }
        state.set(MorphState::Busy);
    };
    let press_key = move |event: KeyboardEvent| {
        let modifiers = event.modifiers();
        let has_command = modifiers.ctrl() || modifiers.meta();
        let is_save = has_command && event.key() == Key::Enter;
        if is_save {
            event.prevent_default();
            save();
        }
    };
    rsx! {
        section { aria_label: "Quick capture", class: "flex w-full max-w-md flex-col gap-5",
            form {
                class: COMPOSER,
                onsubmit: move |event| {
                    event.prevent_default();
                    save();
                },
                textarea {
                    class: FIELD,
                    aria_label: "Quick note",
                    aria_invalid: "{is_too_long}",
                    placeholder: "What is on your mind? Add #tags, or a day to be reminded",
                    readonly: state() == MorphState::Busy,
                    value: text(),
                    oninput: move |event| text.set(event.value()),
                    onkeydown: press_key,
                }
                div { class: "flex min-h-7 flex-wrap items-center gap-1.5 px-4", aria_live: "polite",
                    Found { tags: tags_of(&text.read()), reminder: reminder_of(&text.read()) }
                }
                div { class: "flex items-center gap-3 p-2 pl-4",
                    span { class: count_class_of(count), "{count} of {LIMIT}" }
                    KbdGroup { class: "ml-auto max-sm:hidden",
                        Kbd { "Ctrl" }
                        Kbd { "Enter" }
                    }
                    MorphButton {
                        r#type: "submit",
                        class: "max-sm:ml-auto",
                        size: ButtonSize::Sm,
                        state: state(),
                        labels: labels(),
                        disabled: is_idle && cannot_save,
                    }
                }
            }
            div { class: "flex flex-col gap-2",
                h3 { class: "text-muted-foreground flex items-center gap-1.5 px-1 text-xs",
                    InboxIcon { class: "size-3.5" }
                    "Inbox"
                }
                ul { class: "flex flex-col gap-1",
                    for capture in captures() {
                        li { key: "{capture.id}", class: cn(&["flex flex-col gap-1.5 rounded-lg bg-foreground/[0.03] px-3 py-2.5", ENTER]),
                            p { class: "text-[13px] break-words", "{capture.text}" }
                            div { class: "flex flex-wrap gap-1.5",
                                Found { tags: capture.tags.clone(), reminder: capture.reminder }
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
