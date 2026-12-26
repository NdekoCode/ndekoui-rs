use dioxus::prelude::*;

use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::carousel::{Carousel, CarouselContent, CarouselDots, CarouselItem};
use crate::components::ui::drawn_check::{DrawnCheck, DrawnCheckTone};

const CARD: &str = "bg-card hairline-ring ring-border flex w-full min-w-0 max-w-md flex-col gap-4 rounded-xl p-5 shadow-[0_1px_2px_rgb(0_0_0/0.04)]";

const CHOICE: &str = "bg-foreground/[0.03] hover:bg-foreground/[0.06] focus-visible:ring-ring/25 aria-pressed:bg-primary/10 aria-pressed:text-primary-ink h-10 w-full cursor-pointer rounded-lg px-3 text-left text-[13px] transition-colors duration-150 outline-none focus-visible:ring-[3px]";

#[derive(Clone, Copy, Debug, PartialEq)]
struct Question {
    text: &'static str,
    short: &'static str,
    choices: [&'static str; 3],
}

const QUESTIONS: [Question; 3] = [
    Question {
        text: "What brings you to the library most often?",
        short: "Comes for",
        choices: ["Books to take home", "A quiet table", "The evening talks"],
    },
    Question {
        text: "When would you like us to open longer?",
        short: "Longer on",
        choices: ["Weekday evenings", "Sunday mornings", "It is fine as it is"],
    },
    Question {
        text: "How should we tell you about new books?",
        short: "Told by",
        choices: ["A letter each month", "A shelf by the door", "No need to"],
    },
];

fn answered_text_of(answers: &[Option<usize>]) -> String {
    let count = answers.iter().flatten().count();
    let whole = QUESTIONS.len();
    format!("{count} of {whole} answered")
}

fn answer_of(question: Question, answer: Option<usize>) -> &'static str {
    let Some(answer) = answer else {
        return "Skipped";
    };
    question.choices[answer]
}

fn next_label_of(has_answer: bool) -> &'static str {
    if has_answer {
        return "Next question";
    }
    "Skip this question"
}

#[component]
pub fn Carousel04() -> Element {
    let mut index = use_signal(|| 0_usize);
    let mut answers = use_signal(|| vec![None::<usize>; QUESTIONS.len()]);
    let is_end = index() == QUESTIONS.len();
    let has_answer = answers.read().get(index()).copied().flatten().is_some();
    let restart = move |_: MouseEvent| {
        answers.set(vec![None; QUESTIONS.len()]);
        index.set(0);
    };
    rsx! {
        section { aria_label: "Library survey", class: CARD,
            div { class: "flex items-center justify-between gap-3",
                h3 { class: "text-sm font-medium", "Three short questions" }
                p { "aria-live": "polite", class: "text-muted-foreground text-xs tabular-nums", "{answered_text_of(&answers.read())}" }
            }
            Carousel {
                aria_label: "Questions",
                index: index(),
                on_index_change: move |next: usize| index.set(next),
                CarouselContent {
                    for (position , question) in QUESTIONS.into_iter().enumerate() {
                        CarouselItem { key: "{question.short}", class: "flex flex-col gap-2 p-1",
                            p { class: "mb-1 min-h-10 text-[13px] font-medium text-balance", "{question.text}" }
                            for (choice , text) in question.choices.into_iter().enumerate() {
                                button {
                                    key: "{text}",
                                    r#type: "button",
                                    aria_pressed: "{answers.read()[position] == Some(choice)}",
                                    class: CHOICE,
                                    onclick: move |_| {
                                        answers.write()[position] = Some(choice);
                                        index.set(position + 1);
                                    },
                                    "{text}"
                                }
                            }
                        }
                    }
                    CarouselItem { class: "flex flex-col items-center gap-3 p-1 text-center",
                        if is_end {
                            DrawnCheck { tone: DrawnCheckTone::Success, class: "size-8" }
                        }
                        p { class: "text-[13px] font-medium", "Thank you, here is what we noted" }
                        dl { class: "grid w-full grid-cols-[auto_1fr] gap-x-4 gap-y-1 text-start text-[13px]",
                            for (position , question) in QUESTIONS.into_iter().enumerate() {
                                dt { key: "{question.short}", class: "text-muted-foreground", "{question.short}" }
                                dd { class: "truncate", "{answer_of(question, answers.read()[position])}" }
                            }
                        }
                        Button { variant: ButtonVariant::Outline, size: ButtonSize::Sm, onclick: restart, "Answer again" }
                    }
                }
                div { class: "flex h-9 items-center justify-between gap-3 pt-2",
                    CarouselDots {}
                    if !is_end {
                        Button {
                            variant: ButtonVariant::Ghost,
                            size: ButtonSize::Sm,
                            onclick: move |_| index += 1,
                            "{next_label_of(has_answer)}"
                        }
                    }
                }
            }
        }
    }
}
