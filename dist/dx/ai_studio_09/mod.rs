use dioxus::prelude::*;

use ndekoui_dioxus::cn;
use ndekoui_dioxus::icons::{AudioLinesIcon, PauseIcon, PlayIcon};

use crate::components::words::{count_of, words_of};
use crate::components::avatar::Avatar;
use crate::components::button::{Button, ButtonSize};
use crate::components::label::Label;
use crate::components::level_bars::LevelBars;
use crate::components::slider::Slider;
use crate::components::spinner::Spinner;
use crate::components::textarea::Textarea;

use self::parts::panel::{HINT, Meter, PICK, PanelCard, WELL, use_delay, use_steps};

const MAX_LETTERS: usize = 280;

const MAKE_MS: u64 = 1_000;

const TICK_MS: u64 = 100;

const BASE_WORD_MS: f64 = 380.0;

const START_TEXT: &str = "Good morning. The museum opens at ten, and the garden is free all day. Please leave large bags at the front desk.";

struct Voice {
    name: &'static str,
    character: &'static str,
    pace: f64,
}

static VOICES: [Voice; 4] = [
    Voice {
        name: "Marlow",
        character: "Low and steady, for guides",
        pace: 1.1,
    },
    Voice {
        name: "Ottilie",
        character: "Warm and close, for stories",
        pace: 1.0,
    },
    Voice {
        name: "Finch",
        character: "Bright and quick, for notices",
        pace: 0.85,
    },
    Voice {
        name: "Sorrel",
        character: "Soft and slow, for calm apps",
        pace: 1.25,
    },
];

#[derive(Clone, Copy, PartialEq, Eq)]
enum Stage {
    Empty,
    Making,
    Ready,
}

fn word_ms_of(voice: usize, speed: f64) -> f64 {
    let paced = BASE_WORD_MS * VOICES[voice].pace;
    paced / speed
}

fn length_ms_of(text: &str, voice: usize, speed: f64) -> f64 {
    let count = words_of(text).len() as f64;
    count * word_ms_of(voice, speed)
}

fn clock_of(milliseconds: f64) -> String {
    let total = (milliseconds / 1_000.0).round() as u64;
    let minutes = total / 60;
    let seconds = total % 60;
    format!("{minutes}:{seconds:02}")
}

fn spoken_index(elapsed: f64, voice: usize, speed: f64) -> usize {
    let index = elapsed / word_ms_of(voice, speed);
    index as usize
}

fn percent_of(elapsed: f64, length: f64) -> f64 {
    if length <= 0.0 {
        return 0.0;
    }
    let share = elapsed / length;
    share * 100.0
}

fn voice_class_of(is_picked: bool) -> String {
    let base = "flex items-center gap-2.5 p-2";
    if is_picked {
        return cn(&[PICK, base, "bg-primary/[0.08]"]);
    }
    cn(&[PICK, base, "hover:bg-foreground/[0.04]"])
}

fn word_class_of(index: usize, spoken: usize, has_started: bool) -> &'static str {
    let is_current = has_started && index == spoken;
    if is_current {
        return "bg-primary/15 rounded-sm transition-colors duration-150";
    }
    let is_ahead = has_started && index > spoken;
    if is_ahead {
        return "text-muted-foreground transition-colors duration-150";
    }
    "transition-colors duration-150"
}

fn letters_line_of(count: usize) -> String {
    if count > MAX_LETTERS {
        let extra = count_of(count - MAX_LETTERS, "letter", None);
        return format!("{extra} too many");
    }
    format!("{count} of {MAX_LETTERS} letters")
}

fn letters_class_of(count: usize) -> &'static str {
    if count > MAX_LETTERS {
        return "text-destructive-ink text-xs tabular-nums";
    }
    "text-muted-foreground text-xs tabular-nums"
}

fn play_label_of(is_playing: bool) -> &'static str {
    if is_playing {
        return "Pause the reading";
    }
    "Play the reading"
}

#[component]
pub fn AiStudio09() -> Element {
    let mut text = use_signal(|| START_TEXT.to_string());
    let mut voice = use_signal(|| 1_usize);
    let mut speed = use_signal(|| 1.0);
    let mut stage = use_signal(|| Stage::Empty);
    let mut is_making = use_signal(|| false);
    let mut is_playing = use_signal(|| false);
    let mut elapsed = use_signal(|| 0.0);
    let letters = text.read().chars().count();
    let length = length_ms_of(&text.read(), voice(), speed());
    let can_make = letters > 0 && letters <= MAX_LETTERS && !is_making();
    let playing = is_playing();
    let rate = speed();
    let has_started = elapsed() > 0.0;
    let spoken = spoken_index(elapsed(), voice(), speed());

    use_delay(is_making, MAKE_MS, move || {
        is_making.set(false);
        stage.set(Stage::Ready);
        elapsed.set(0.0);
        is_playing.set(true);
    });
    use_steps(is_playing, TICK_MS, move || {
        let next = *elapsed.peek() + TICK_MS as f64;
        let end = length_ms_of(&text.peek(), *voice.peek(), *speed.peek());
        if next >= end {
            is_playing.set(false);
            elapsed.set(0.0);
            return;
        }
        elapsed.set(next);
    });

    let mut forget = move || {
        stage.set(Stage::Empty);
        is_making.set(false);
        is_playing.set(false);
        elapsed.set(0.0);
    };
    let make = move |_| {
        stage.set(Stage::Making);
        is_playing.set(false);
        is_making.set(true);
    };

    rsx! {
        PanelCard {
            class: "max-w-2xl",
            title: "Read a text aloud",
            note: "Simulated reading: the words light up in time, no sound is played.",
            div { class: "grid gap-4 sm:grid-cols-[minmax(0,1fr)_14rem]",
                div { class: "flex min-w-0 flex-col gap-2",
                    Label { class: "flex-col items-stretch gap-1.5",
                        "Text"
                        Textarea {
                            value: text(),
                            class: "min-h-32 font-normal",
                            placeholder: "Write what the voice should say",
                            on_value_change: move |next: String| {
                                text.set(next);
                                forget();
                            },
                        }
                    }
                    span { class: letters_class_of(letters), {letters_line_of(letters)} }
                    div { class: "flex flex-col gap-2.5 pt-1",
                        div { class: "flex justify-between text-[13px]",
                            span { "Speed" }
                            span { class: "tabular-nums", "{rate:.1}x" }
                        }
                        Slider {
                            value: vec![speed()],
                            min: 0.6,
                            max: 1.6,
                            step: 0.1,
                            thumb_labels: vec!["Reading speed".to_string()],
                            on_value_change: move |next: Vec<f64>| {
                                speed.set(next[0]);
                                forget();
                            },
                        }
                    }
                }
                div { role: "group", "aria-label": "Voice", class: "flex flex-col gap-0.5",
                    for (index, option) in VOICES.iter().enumerate() {
                        button {
                            key: "{option.name}",
                            r#type: "button",
                            "aria-pressed": "{voice() == index}",
                            class: voice_class_of(voice() == index),
                            onclick: move |_| {
                                voice.set(index);
                                forget();
                            },
                            Avatar { seed: option.name, class: "size-8" }
                            span { class: "min-w-0 text-[13px]",
                                span { class: "block font-medium", "{option.name}" }
                                span { class: "text-muted-foreground block text-xs", "{option.character}" }
                            }
                        }
                    }
                }
            }
            div { class: cn(&[WELL, "flex min-h-24 flex-col justify-center gap-3 p-3"]),
                match stage() {
                    Stage::Empty => rsx! {
                        div { class: "flex flex-wrap items-center justify-between gap-3",
                            p { class: HINT, "The reading lasts about {clock_of(length)}." }
                            Button { disabled: !can_make, onclick: make,
                                AudioLinesIcon {}
                                "Make the reading"
                            }
                        }
                    },
                    Stage::Making => rsx! {
                        div { role: "status", class: "flex items-center justify-center gap-2 text-[13px]",
                            Spinner { label: "Making the reading" }
                            "{VOICES[voice()].name} is reading the text"
                        }
                    },
                    Stage::Ready => rsx! {
                        div { class: "flex items-center gap-3",
                            Button {
                                size: ButtonSize::Icon,
                                class: "rounded-full",
                                aria_label: play_label_of(playing),
                                onclick: move |_| is_playing.set(!playing),
                                if playing {
                                    PauseIcon {}
                                } else {
                                    PlayIcon {}
                                }
                            }
                            Meter { value: percent_of(elapsed(), length), label: "Reading progress" }
                            LevelBars { is_active: playing, count: 5, class: "h-4 gap-[2px]", bar_class: "w-[2px]" }
                            span { class: "text-muted-foreground shrink-0 text-xs tabular-nums",
                                "{clock_of(elapsed())} of {clock_of(length)}"
                            }
                        }
                        p { class: "text-[13px] leading-relaxed text-pretty",
                            for (index, word) in words_of(&text.read()).into_iter().enumerate() {
                                Fragment { key: "{index}",
                                    span { class: word_class_of(index, spoken, has_started), "{word}" }
                                    " "
                                }
                            }
                        }
                    },
                }
            }
        }
    }
}

/// The parts this component shares with others of its category.
pub mod parts;
