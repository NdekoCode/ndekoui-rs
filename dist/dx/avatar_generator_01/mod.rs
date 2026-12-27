use dioxus::prelude::*;
use ndekoui_dioxus::cn;
use ndekoui_dioxus::icons::ShuffleIcon;

use crate::components::avatar_art::{ArtOptions, ArtStyle, AvatarArt};
use crate::components::button::Button;
use crate::components::input::Input;

use self::parts::art_option::{ArtOption, CARD, ENTER};

const FIRST_WORDS: [&str; 9] = [
    "quiet", "amber", "north", "early", "velvet", "salt", "paper", "tidal", "clever",
];

const LAST_WORDS: [&str; 8] = [
    "otter", "lantern", "maple", "harbour", "comet", "thistle", "sparrow", "pebble",
];

const MOST_RECENT: usize = 6;

const FALLBACK_SEED: &str = "nobody";

fn seed_of(number: usize) -> String {
    let first = FIRST_WORDS[number % FIRST_WORDS.len()];
    let last = LAST_WORDS[number * 3 % LAST_WORDS.len()];
    format!("{first} {last}")
}

fn art_of(seed: &str, style: ArtStyle) -> ArtOptions {
    let typed = seed.trim();
    let shown = match typed.is_empty() {
        true => FALLBACK_SEED,
        false => typed,
    };
    ArtOptions::new(shown, style)
}

fn remember(recent: &mut Vec<String>, seed: String) {
    let is_blank = seed.trim().is_empty();
    if is_blank {
        return;
    }
    recent.retain(|kept| *kept != seed);
    recent.insert(0, seed);
    recent.truncate(MOST_RECENT);
}

#[component]
pub fn AvatarGenerator01() -> Element {
    let mut number = use_signal(|| 0_usize);
    let mut seed = use_signal(|| seed_of(0));
    let mut style = use_signal(|| ArtStyle::Critter);
    let mut recent = use_signal(Vec::<String>::new);
    let shown = seed();
    let shuffle = move |_| {
        let next = *number.peek() + 1;
        remember(&mut recent.write(), seed.peek().clone());
        number.set(next);
        seed.set(seed_of(next));
    };
    rsx! {
        section { aria_label: "Avatar generator", class: cn(&[CARD, "flex w-full max-w-sm flex-col gap-5 p-5"]),
            div { class: "bg-foreground/[0.03] flex items-center justify-center rounded-lg py-8",
                div { key: "{shown}-{style().label()}", class: ENTER,
                    AvatarArt {
                        options: art_of(&shown, style()),
                        label: "Avatar of {shown}",
                        class: "size-28",
                    }
                }
            }
            div { class: "flex gap-2",
                Input {
                    class: "min-w-0 flex-1",
                    aria_label: "Seed",
                    placeholder: "Type a name or any words",
                    value: shown.clone(),
                    on_value_change: move |next: String| seed.set(next),
                }
                Button { onclick: shuffle,
                    ShuffleIcon {}
                    "Shuffle"
                }
            }
            div { role: "group", aria_label: "Style", class: "grid grid-cols-3 gap-1",
                for choice in ArtStyle::ALL {
                    ArtOption {
                        key: "{choice.label()}",
                        options: art_of(&shown, choice),
                        label: choice.label(),
                        is_selected: style() == choice,
                        on_pick: move |_| style.set(choice),
                    }
                }
            }
            div { class: "flex min-h-10 items-center gap-2",
                span { class: "text-muted-foreground text-xs",
                    if recent.read().is_empty() {
                        "The same words always draw the same avatar."
                    } else {
                        "Before"
                    }
                }
                for past in recent() {
                    button {
                        key: "{past}",
                        r#type: "button",
                        class: "focus-visible:ring-ring/40 cursor-pointer rounded-full outline-none transition-[scale] duration-150 active:scale-95 focus-visible:ring-[3px]",
                        aria_label: "Go back to {past}",
                        onclick: {
                            let past = past.clone();
                            move |_| seed.set(past.clone())
                        },
                        AvatarArt { options: art_of(&past, style()), class: "size-8" }
                    }
                }
            }
        }
    }
}

/// The parts this component shares with others of its category.
pub mod parts;
