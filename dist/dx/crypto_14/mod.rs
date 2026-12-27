use dioxus::prelude::*;
use ndekoui_dioxus::icons::EyeIcon;
use ndekoui_dioxus::{cn, use_id};

use crate::components::crypto_14::parts::panel::{Callout, CalloutTone, Illustrative, Outcome, Panel};
use crate::components::button::{Button, ButtonSize, ButtonVariant};
use crate::components::chat_motion::Fold;
use crate::components::checkbox::Checkbox;
use crate::components::label::Label;
use crate::components::status_orb::StatusOrbTone;

const WORDS: [&str; 12] = [
    "harbor", "velvet", "acorn", "ladder", "quiet", "copper", "meadow", "tunnel", "window",
    "ribbon", "candle", "orbit",
];

const ASKED: [usize; 3] = [2, 6, 10];

const CHOICES: [[&str; 4]; 3] = [
    ["ladder", "acorn", "ribbon", "quiet"],
    ["tunnel", "velvet", "meadow", "candle"],
    ["candle", "orbit", "window", "copper"],
];

const WORD_GRID: &str = "grid grid-cols-2 gap-1.5 transition-[filter] duration-200 sm:grid-cols-3";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Step {
    Write,
    Check,
    Done,
}

type Answers = [Option<&'static str>; 3];

fn is_right(answers: Answers, place: usize) -> bool {
    let wanted = WORDS[ASKED[place]];
    answers[place] == Some(wanted)
}

fn are_all_right(answers: Answers) -> bool {
    (0..ASKED.len()).all(|place| is_right(answers, place))
}

fn are_all_given(answers: Answers) -> bool {
    answers.iter().all(Option::is_some)
}

fn answered(answers: Answers, place: usize, word: &'static str) -> Answers {
    let mut next = answers;
    next[place] = Some(word);
    next
}

fn blur_of(is_shown: bool) -> &'static str {
    if is_shown {
        return "blur-none";
    }
    "pointer-events-none blur-sm select-none"
}

fn step_words_of(step: Step) -> &'static str {
    match step {
        Step::Write => "Step 1 of 2. Write the words on paper, in this order.",
        Step::Check => "Step 2 of 2. Pick the words you wrote down.",
        Step::Done => "Your backup is checked.",
    }
}

fn choice_variant_of(is_picked: bool) -> ButtonVariant {
    if is_picked {
        return ButtonVariant::Default;
    }
    ButtonVariant::Outline
}

fn question_of(place: usize) -> String {
    let position = ASKED[place] + 1;
    format!("Word number {position}")
}

#[component]
fn Question(place: usize, answers: Answers, on_answer: EventHandler<&'static str>) -> Element {
    let label = question_of(place);
    let picked = answers[place];
    rsx! {
        div { role: "group", aria_label: "{label}", class: "flex flex-col gap-1.5",
            span { class: "text-[13px] font-medium", "{label}" }
            div { class: "grid grid-cols-2 gap-1.5 sm:grid-cols-4",
                for word in CHOICES[place] {
                    Button {
                        key: "{word}",
                        variant: choice_variant_of(picked == Some(word)),
                        aria_pressed: (picked == Some(word)).to_string(),
                        onclick: move |_| on_answer.call(word),
                        "{word}"
                    }
                }
            }
        }
    }
}

#[component]
pub fn Crypto14() -> Element {
    let mut step = use_signal(|| Step::Write);
    let mut is_shown = use_signal(|| false);
    let mut has_written = use_signal(|| false);
    let mut answers = use_signal(Answers::default);
    let mut has_error = use_signal(|| false);
    let check_id = use_id();

    let verify = move |_| {
        if are_all_right(answers()) {
            is_shown.set(false);
            step.set(Step::Done);
            return;
        }
        has_error.set(true);
    };
    let mut go_back = move || {
        answers.set(Answers::default());
        has_error.set(false);
        is_shown.set(false);
        step.set(Step::Write);
    };

    rsx! {
        Panel { title: "Recovery phrase", hint: step_words_of(step()),
            match step() {
                Step::Write => rsx! {
                    div { class: "relative",
                        ol { "aria-hidden": "{!is_shown()}", class: cn(&[WORD_GRID, blur_of(is_shown())]),
                            for (index, word) in WORDS.into_iter().enumerate() {
                                li { key: "{word}", class: "bg-foreground/[0.04] flex items-baseline gap-2 rounded-md px-2.5 py-1.5 text-[13px]",
                                    span { class: "text-muted-foreground w-4 text-end text-xs tabular-nums", "{index + 1}" }
                                    span { class: "font-mono", "{word}" }
                                }
                            }
                        }
                        if !is_shown() {
                            div { class: "absolute inset-0 flex items-center justify-center",
                                Button { variant: ButtonVariant::Outline, onclick: move |_| is_shown.set(true),
                                    EyeIcon {}
                                    "Show the words"
                                }
                            }
                        }
                    }
                    Callout { tone: CalloutTone::Warning,
                        "Anyone with these words can take everything. No support team will ever ask for them. Avoid photos and copies in the cloud."
                    }
                    div { class: "flex items-center gap-2.5",
                        Checkbox {
                            id: "{check_id}",
                            checked: has_written(),
                            disabled: !is_shown() && !has_written(),
                            on_checked_change: move |next: bool| has_written.set(next),
                        }
                        Label { r#for: "{check_id}", class: "font-normal", "I wrote the 12 words on paper" }
                    }
                    Button {
                        size: ButtonSize::Lg,
                        class: "w-full",
                        disabled: !has_written(),
                        onclick: move |_| step.set(Step::Check),
                        "Check my backup"
                    }
                },
                Step::Check => rsx! {
                    for place in 0..ASKED.len() {
                        Question {
                            key: "{place}",
                            place,
                            answers: answers(),
                            on_answer: move |word: &'static str| {
                                let next = answered(answers(), place, word);
                                answers.set(next);
                                has_error.set(false);
                            },
                        }
                    }
                    Fold { open: has_error(),
                        div { role: "alert",
                            Callout { tone: CalloutTone::Danger,
                                "At least one word is wrong. Look at your paper again, or go back to the words."
                            }
                        }
                    }
                    div { class: "flex gap-2",
                        Button {
                            variant: ButtonVariant::Outline,
                            size: ButtonSize::Lg,
                            onclick: move |_| go_back(),
                            "See the words again"
                        }
                        Button {
                            size: ButtonSize::Lg,
                            class: "flex-1",
                            disabled: !are_all_given(answers()),
                            onclick: verify,
                            "Confirm"
                        }
                    }
                },
                Step::Done => rsx! {
                    Outcome {
                        tone: StatusOrbTone::Success,
                        title: "Your wallet can be recovered",
                        text: "Keep the paper somewhere dry and private. A second copy in another place helps.",
                        Button { variant: ButtonVariant::Outline, onclick: move |_| go_back(), "Review the phrase" }
                    }
                },
            }
            Illustrative { text: "Example words, never use them for a real wallet" }
        }
    }
}

/// The parts this component shares with others of its category.
pub mod parts;
