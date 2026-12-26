use dioxus::prelude::*;
use ndekoui_dioxus::cn;

use crate::components::ui::switch::Switch;
use crate::components::ui::tags_input::TagsInput;

const CARD: &str = "bg-card hairline-ring ring-border grid w-full min-w-0 max-w-2xl gap-5 rounded-xl p-5 shadow-[0_1px_2px_rgb(0_0_0/0.04)] sm:grid-cols-2";

const NOTICE: &str = "flex flex-col gap-0.5 rounded-lg p-2.5 text-[13px] transition-[color,background-color] duration-200";

const SHORTEST: usize = 3;

const NOTICES: [(&str, &str); 5] = [
    ("Board", "The water is cut on Friday from 9 to 11."),
    ("Flat 12", "Selling a bike, almost new, ask for the price."),
    ("Flat 4", "Did anybody find a grey cat near the garage?"),
    ("Board", "The garage door is repaired."),
    ("Flat 21", "Party on Saturday, sorry for the noise."),
];

fn first_words() -> Vec<String> {
    vec!["garage".to_string(), "water".to_string()]
}

fn problem_of(word: &str) -> Option<String> {
    let is_short = word.chars().count() < SHORTEST;
    is_short.then(|| format!("Use at least {SHORTEST} letters, or everything rings."))
}

fn matched_in(words: &[String], text: &str) -> Option<String> {
    let text = text.to_lowercase();
    let found = words
        .iter()
        .find(|word| text.contains(&word.to_lowercase()));
    found.cloned()
}

fn alert_of(words: &[String], from: &str, text: &str, has_board: bool) -> Option<String> {
    if let Some(word) = matched_in(words, text) {
        return Some(format!("Rings for {word}"));
    }
    let is_board = from == "Board";
    (is_board && has_board).then(|| "Rings, from the board".to_string())
}

fn tone_of(is_ringing: bool) -> &'static str {
    if is_ringing {
        return "bg-primary/10";
    }
    "text-muted-foreground"
}

fn count_text_of(words: &[String], has_board: bool) -> String {
    let ringing = NOTICES
        .iter()
        .filter(|(from, text)| alert_of(words, from, text, has_board).is_some());
    let count = ringing.count();
    let whole = NOTICES.len();
    format!("{count} of the last {whole} notices would have rung.")
}

#[component]
pub fn TagsInput03() -> Element {
    let mut words = use_signal(first_words);
    let mut has_board = use_signal(|| false);
    let count_text = count_text_of(&words.read(), has_board());
    rsx! {
        section { aria_label: "Building alerts", class: CARD,
            div { class: "flex min-w-0 flex-col gap-4",
                div {
                    h3 { class: "text-sm font-medium", "Ring only when it matters" }
                    p { class: "text-muted-foreground text-xs text-pretty", "Your phone rings when a notice contains one of these words." }
                }
                TagsInput {
                    label: "Words to watch",
                    placeholder: "Add a word",
                    max: 6,
                    value: words(),
                    validate: move |word: String| problem_of(&word),
                    on_value_change: move |next: Vec<String>| words.set(next),
                }
                label { class: "flex items-center justify-between gap-3 text-[13px]",
                    "Always ring for the board"
                    Switch {
                        checked: has_board(),
                        on_checked_change: move |next: bool| has_board.set(next),
                    }
                }
                p { "aria-live": "polite", class: "text-muted-foreground text-xs tabular-nums", "{count_text}" }
            }
            ul { aria_label: "Last notices", class: "flex min-w-0 flex-col gap-1.5",
                for (from , text) in NOTICES {
                    li {
                        key: "{text}",
                        class: cn(&[
                            NOTICE,
                            tone_of(alert_of(&words.read(), from, text, has_board()).is_some()),
                        ]),
                        span { class: "text-muted-foreground flex justify-between gap-2 text-xs",
                            "{from}"
                            span { class: "text-primary-ink truncate",
                                "{alert_of(&words.read(), from, text, has_board()).unwrap_or_default()}"
                            }
                        }
                        span { class: "text-pretty", "{text}" }
                    }
                }
            }
        }
    }
}
