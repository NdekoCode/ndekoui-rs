use dioxus::prelude::*;
use ndekoui_dioxus::cn;
use ndekoui_dioxus::icons::{HistoryIcon, RotateCcwIcon};
use ndekoui_dioxus::toast::{self, ToastAction, ToastOptions};

use crate::components::avatar::Avatar;
use crate::components::badge::{Badge, BadgeVariant};
use crate::components::button::{Button, ButtonSize};
use crate::components::switch::Switch;

use self::parts::library::{CARD, ENTER};
use self::parts::word_diff::{Change, DiffWord, count_of_change, diff_of};

const SHELL: &str = "grid w-full max-w-3xl overflow-hidden sm:grid-cols-[1fr_16rem]";

const VERSION: &str = "flex w-full cursor-pointer items-center gap-2.5 rounded-md px-2.5 py-2 text-left outline-none transition-colors duration-150 hover:bg-foreground/[0.04] focus-visible:ring-[3px] focus-visible:ring-ring/25 aria-pressed:bg-foreground/[0.06]";

#[derive(Clone, Debug, PartialEq)]
struct Version {
    id: u32,
    author: &'static str,
    at: &'static str,
    note: String,
    text: &'static str,
}

fn version_of(
    id: u32,
    author: &'static str,
    at: &'static str,
    note: &str,
    text: &'static str,
) -> Version {
    Version {
        id,
        author,
        at,
        note: note.to_string(),
        text,
    }
}

fn first_versions() -> Vec<Version> {
    vec![
        version_of(
            4,
            "Mira Solberg",
            "Today, 11:20",
            "Moved the start time",
            "Doors open at nine and the first talk starts at ten. Lunch is served in the courtyard, with a tent in case of rain. Speakers send their slides by Thursday evening.",
        ),
        version_of(
            3,
            "Ilan Brandt",
            "Today, 09:05",
            "Added the rain plan",
            "Doors open at nine and the first talk starts at half past nine. Lunch is served in the courtyard, with a tent in case of rain. Speakers send their slides by Friday.",
        ),
        version_of(
            2,
            "Mira Solberg",
            "Yesterday, 17:48",
            "Wrote the lunch part",
            "Doors open at nine and the first talk starts at half past nine. Lunch is served in the courtyard. Speakers send their slides by Friday.",
        ),
        version_of(
            1,
            "Noor Haddad",
            "Mon 14 Dec, 10:12",
            "First draft",
            "Doors open at nine. Speakers send their slides by Friday.",
        ),
    ]
}

fn words_of(versions: &[Version], id: u32) -> Vec<DiffWord> {
    let Some(index) = versions.iter().position(|version| version.id == id) else {
        return Vec::new();
    };
    let older = versions.get(index + 1);
    let older_text = older.map_or("", |version| version.text);
    diff_of(older_text, versions[index].text)
}

fn shown_words(words: Vec<DiffWord>, shows_changes: bool) -> Vec<DiffWord> {
    if shows_changes {
        return words;
    }
    let kept = words
        .into_iter()
        .filter(|word| word.change != Change::Removed);
    kept.map(|word| DiffWord {
        change: Change::Kept,
        ..word
    })
    .collect()
}

fn restored(versions: &[Version], id: u32) -> Option<Version> {
    let source = versions.iter().find(|version| version.id == id)?;
    let newest = versions.iter().map(|version| version.id).max()?;
    Some(Version {
        id: newest + 1,
        author: "Mira Solberg",
        at: "Just now",
        note: format!("Restored from {}", source.at),
        text: source.text,
    })
}

#[component]
fn Word(word: DiffWord) -> Element {
    match word.change {
        Change::Added => rsx! {
            ins { class: word.change.class(), "{word.text}" }
            " "
        },
        Change::Removed => rsx! {
            del { class: word.change.class(), "{word.text}" }
            " "
        },
        Change::Kept => rsx! { "{word.text} " },
    }
}

#[component]
fn VersionRow(
    version: Version,
    is_latest: bool,
    is_selected: bool,
    on_pick: EventHandler<u32>,
) -> Element {
    let id = version.id;
    rsx! {
        li { class: ENTER,
            button {
                r#type: "button",
                class: VERSION,
                aria_pressed: "{is_selected}",
                onclick: move |_| on_pick.call(id),
                Avatar { seed: version.author, class: "size-6" }
                span { class: "flex min-w-0 flex-1 flex-col",
                    span { class: "truncate text-[13px]", "{version.note}" }
                    span { class: "text-muted-foreground truncate text-xs tabular-nums", {version.at} }
                }
                if is_latest {
                    Badge { variant: BadgeVariant::Success, "Current" }
                }
            }
        }
    }
}

#[component]
pub fn Notes08() -> Element {
    let mut versions = use_signal(first_versions);
    let mut selected = use_signal(|| 4_u32);
    let mut shows_changes = use_signal(|| true);
    let words = words_of(&versions.read(), selected());
    let added = count_of_change(&words, Change::Added);
    let removed = count_of_change(&words, Change::Removed);
    let latest = versions.read().first().map(|version| version.id);
    let is_latest = latest == Some(selected());
    let author = versions
        .read()
        .iter()
        .find(|version| version.id == selected())
        .map(|version| version.author)
        .unwrap_or_default();
    let shown = shown_words(words, shows_changes());
    let restore = move |_| {
        let Some(version) = restored(&versions.peek(), *selected.peek()) else {
            return;
        };
        let new_id = version.id;
        let previous_id = *selected.peek();
        versions.write().insert(0, version);
        selected.set(new_id);
        let undo = move |_: &MouseEvent| {
            let mut versions = versions;
            let mut selected = selected;
            versions.write().retain(|version| version.id != new_id);
            selected.set(previous_id);
        };
        let options = ToastOptions::new().action(ToastAction::new("Undo", undo));
        toast::success("Version restored", options);
    };
    rsx! {
        section { aria_label: "Version history", class: cn(&[CARD, SHELL]),
            div { class: "flex flex-col gap-4 p-5",
                div { class: "flex flex-col gap-1",
                    h3 { class: "text-lg font-semibold", "Open day, running order" }
                    p { class: "text-muted-foreground text-xs tabular-nums", role: "status",
                        "{author}: {added} added, {removed} removed"
                    }
                }
                p { class: "min-h-36 text-sm leading-7",
                    for (index, word) in shown.into_iter().enumerate() {
                        Word { key: "{index}", word }
                    }
                }
                div { class: "mt-auto flex flex-wrap items-center justify-between gap-3",
                    label { class: "flex cursor-pointer items-center gap-2 text-[13px]",
                        Switch {
                            checked: shows_changes(),
                            on_checked_change: move |next| shows_changes.set(next),
                        }
                        "Show changes"
                    }
                    Button { size: ButtonSize::Sm, disabled: is_latest, onclick: restore,
                        RotateCcwIcon {}
                        "Restore this version"
                    }
                }
            }
            aside { class: "bg-foreground/[0.02] flex flex-col gap-2 p-2 sm:min-h-80",
                h4 { class: "text-muted-foreground flex items-center gap-1.5 px-2.5 pt-2 text-xs",
                    HistoryIcon { class: "size-3.5" }
                    "Versions"
                }
                ul { class: "flex flex-col gap-0.5",
                    for version in versions() {
                        VersionRow {
                            key: "{version.id}",
                            is_latest: latest == Some(version.id),
                            is_selected: selected() == version.id,
                            on_pick: move |id| selected.set(id),
                            version,
                        }
                    }
                }
            }
        }
    }
}

/// The parts this component shares with others of its category.
pub mod parts;
