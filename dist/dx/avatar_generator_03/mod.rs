use dioxus::prelude::*;
use ndekoui_dioxus::cn;
use ndekoui_dioxus::icons::{RefreshCwIcon, UsersIcon};

use crate::components::words::count_of;
use crate::components::avatar_art::{ArtOptions, ArtShape, ArtStyle, AvatarArt};
use crate::components::button::{Button, ButtonSize, ButtonVariant};
use crate::components::segments::{Segment, Segments};
use crate::components::textarea::Textarea;

use self::parts::art_option::{CARD, ENTER};

const FIRST_NAMES: &str = "Mira Solberg
Ilan Brandt
Noor Haddad
Oskar Lindqvist
Tomasa Reyes
Wen Zhao
Aurelio Conti
Saoirse Byrne";

const MOST_FACES: usize = 24;

const STACKED: usize = 5;

fn names_of(text: &str) -> Vec<String> {
    let mut names: Vec<String> = Vec::new();
    for line in text.lines() {
        let name = line.trim().to_string();
        let is_new = !name.is_empty() && !names.contains(&name);
        if is_new {
            names.push(name);
        }
    }
    names.truncate(MOST_FACES);
    names
}

fn skipped_count_of(text: &str) -> usize {
    let written = text.lines().filter(|line| !line.trim().is_empty()).count();
    written - names_of(text).len()
}

fn style_named(label: &str) -> ArtStyle {
    let mut styles = ArtStyle::ALL.into_iter();
    let found = styles.find(|style| style.label() == label);
    found.unwrap_or_default()
}

fn art_of(name: &str, style: ArtStyle, round: u32) -> ArtOptions {
    let is_first = round == 0;
    let is_named = style == ArtStyle::Initials;
    let seed = match is_first || is_named {
        true => name.to_string(),
        false => format!("{name} {round}"),
    };
    let options = ArtOptions::new(seed, style);
    if is_named {
        let base = options.palette_index();
        return options.with_palette((base + round as usize) % 6);
    }
    options.with_shape(ArtShape::Circle)
}

fn style_segments() -> Vec<Segment> {
    let styles = [
        ArtStyle::Face,
        ArtStyle::Critter,
        ArtStyle::Initials,
        ArtStyle::Rings,
    ];
    let segments = styles.into_iter();
    segments
        .map(|style| Segment::new(style.label(), style.label()))
        .collect()
}

fn summary_of(text: &str) -> String {
    let people = count_of(names_of(text).len(), "person", Some("people"));
    let skipped = skipped_count_of(text);
    if skipped == 0 {
        return people;
    }
    let lines = count_of(skipped, "line", None);
    format!("{people}, {lines} left out")
}

#[component]
pub fn AvatarGenerator03() -> Element {
    let mut text = use_signal(|| FIRST_NAMES.to_string());
    let mut style = use_signal(|| ArtStyle::Face);
    let mut rounds = use_signal(Vec::<String>::new);
    let names = names_of(&text.read());
    let round_of = move |name: &str| {
        let redrawn = rounds.read();
        redrawn.iter().filter(|kept| *kept == name).count() as u32
    };
    let hidden = names.len().saturating_sub(STACKED);
    rsx! {
        section { aria_label: "Team avatars", class: cn(&[CARD, "grid w-full max-w-3xl gap-1.5 p-1.5 md:grid-cols-[15rem_1fr]"]),
            div { class: "bg-foreground/[0.03] flex flex-col gap-2 rounded-lg p-3",
                h3 { class: "text-sm font-medium", "Team" }
                Textarea {
                    class: "min-h-44 flex-1 text-[13px]",
                    aria_label: "Names, one per line",
                    placeholder: "One name per line",
                    value: text(),
                    on_value_change: move |next: String| text.set(next),
                }
                p { role: "status", class: "text-muted-foreground text-xs tabular-nums", {summary_of(&text.read())} }
            }
            div { class: "flex min-w-0 flex-col gap-4 p-2.5",
                Segments {
                    class: "max-w-full overflow-x-auto",
                    label: "Style of the set",
                    value: style().label(),
                    segments: style_segments(),
                    on_value_change: move |label: String| style.set(style_named(&label)),
                }
                if names.is_empty() {
                    div { class: "text-muted-foreground flex flex-1 flex-col items-center justify-center gap-2 py-12 text-[13px]",
                        UsersIcon { class: "size-5" }
                        "Write a name to draw the first avatar."
                    }
                }
                ul { class: "grid grid-cols-3 gap-x-2 gap-y-4 sm:grid-cols-4",
                    for name in names.iter().cloned() {
                        li { key: "{name}", class: cn(&["group relative flex min-w-0 flex-col items-center gap-1.5", ENTER]),
                            AvatarArt { options: art_of(&name, style(), round_of(&name)), class: "size-14" }
                            span { class: "max-w-full truncate text-xs", title: "{name}", "{name}" }
                            Button {
                                variant: ButtonVariant::Outline,
                                size: ButtonSize::IconSm,
                                class: "absolute top-9 left-1/2 ml-2 size-6 rounded-full opacity-0 transition-opacity group-hover:opacity-100 focus-visible:opacity-100 pointer-coarse:opacity-100",
                                aria_label: "Draw another one for {name}",
                                onclick: {
                                    let name = name.clone();
                                    move |_| rounds.write().push(name.clone())
                                },
                                RefreshCwIcon { class: "size-3" }
                            }
                        }
                    }
                }
                if !names.is_empty() {
                    div { class: "border-foreground/10 mt-auto flex items-center gap-3 border-t pt-3",
                        div { class: "flex -space-x-2",
                            for name in names.iter().take(STACKED) {
                                AvatarArt {
                                    key: "{name}",
                                    options: art_of(name, style(), round_of(name)),
                                    class: "ring-card size-8 ring-2",
                                }
                            }
                        }
                        span { class: "text-muted-foreground text-xs tabular-nums",
                            if hidden > 0 {
                                "and {hidden} more"
                            } else {
                                "The whole team"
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
