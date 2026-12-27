use dioxus::prelude::*;
use ndekoui_dioxus::effect::{on_cleanup, start_timeout, use_cleanup_effect};
use ndekoui_dioxus::icons::{ArrowLeftIcon, CheckIcon};
use ndekoui_dioxus::{cn, use_id};

use crate::components::button::{Button, ButtonSize, ButtonVariant};
use crate::components::kbd::Kbd;
use crate::components::page_moves::focus_on;

use self::parts::looks::{BAR, BAR_FILL, CARD, CHOICE, STEP, bar_style_of};

struct Question {
    title: &'static str,
    choices: &'static [&'static str],
}

const QUESTIONS: [Question; 4] = [
    Question {
        title: "How do you usually buy your bread?",
        choices: &[
            "At the counter",
            "By delivery",
            "At the market",
            "I bake my own",
        ],
    },
    Question {
        title: "Which loaf goes first at your table?",
        choices: &["Rye", "Spelt", "Poppy rolls", "Whatever is warm"],
    },
    Question {
        title: "When would you like it to arrive?",
        choices: &[
            "Before seven",
            "Before nine",
            "Around noon",
            "In the evening",
        ],
    },
    Question {
        title: "What would make you order more often?",
        choices: &[
            "Smaller loaves",
            "A weekly plan",
            "More cakes",
            "Nothing, it is fine",
        ],
    },
];

const MOVE_ON_MS: u64 = 380;

const LETTERS: [&str; 4] = ["A", "B", "C", "D"];

const LETTER: &str = "keycap-3d text-muted-foreground flex size-6 shrink-0 items-center justify-center rounded-md text-xs font-medium";

#[derive(Clone, Debug, PartialEq)]
struct Survey {
    place: usize,
    answers: [Option<usize>; QUESTIONS.len()],
    is_moving: bool,
}

impl Survey {
    fn new() -> Self {
        Self {
            place: 0,
            answers: [None; QUESTIONS.len()],
            is_moving: false,
        }
    }

    fn is_finished(&self) -> bool {
        self.place == QUESTIONS.len()
    }

    fn shown_place(&self) -> Option<usize> {
        (!self.is_finished()).then_some(self.place)
    }

    fn answer(&self) -> Option<usize> {
        self.answers.get(self.place).copied().flatten()
    }

    fn choose(&mut self, choice: usize) {
        if self.is_finished() {
            return;
        }
        self.answers[self.place] = Some(choice);
        self.is_moving = true;
    }

    fn go_on(&mut self) {
        self.is_moving = false;
        if self.is_finished() {
            return;
        }
        self.place += 1;
    }

    fn go_back(&mut self) {
        self.is_moving = false;
        self.place = self.place.saturating_sub(1);
    }

    fn step_choice(&mut self, is_back: bool) {
        if self.is_finished() {
            return;
        }
        let count = QUESTIONS[self.place].choices.len();
        let next = match (self.answer(), is_back) {
            (None, false) => 0,
            (None, true) => count - 1,
            (Some(choice), false) => (choice + 1) % count,
            (Some(choice), true) => (choice + count - 1) % count,
        };
        self.answers[self.place] = Some(next);
    }

    fn press(&mut self, key: &str) -> bool {
        if self.is_finished() {
            return false;
        }
        let letter = key.to_uppercase();
        let choice = LETTERS.iter().position(|known| *known == letter);
        if let Some(choice) = choice {
            self.choose(choice);
            return true;
        }
        match key {
            "ArrowDown" => self.step_choice(false),
            "ArrowUp" => self.step_choice(true),
            "Enter" if self.answer().is_some() => self.go_on(),
            _ => return false,
        }
        true
    }

    fn place_text(&self) -> String {
        if self.is_finished() {
            return "Done".to_string();
        }
        format!("{} of {}", self.place + 1, QUESTIONS.len())
    }
}

#[component]
fn Step(place: usize, mut survey: Signal<Survey>) -> Element {
    rsx! {
        div { class: STEP,
            h3 { class: "text-xl font-semibold text-balance", {QUESTIONS[place].title} }
            div {
                role: "radiogroup",
                aria_label: QUESTIONS[place].title,
                class: "flex flex-col gap-1.5",
                for choice in 0..QUESTIONS[place].choices.len() {
                    button {
                        key: "{choice}",
                        r#type: "button",
                        role: "radio",
                        aria_checked: (survey.read().answers[place] == Some(choice)).to_string(),
                        class: CHOICE,
                        onclick: move |_| survey.write().choose(choice),
                        span { aria_hidden: "true", class: LETTER, {LETTERS[choice]} }
                        span { class: "flex-1", {QUESTIONS[place].choices[choice]} }
                        if survey.read().answers[place] == Some(choice) {
                            CheckIcon {
                                class: "text-primary-ink size-4 transition-[opacity,scale] duration-150 starting:scale-50 starting:opacity-0",
                            }
                        }
                    }
                }
            }
        }
    }
}

#[component]
pub fn Questionnaire01() -> Element {
    let mut survey = use_signal(Survey::new);
    let id = use_id();
    let frame_id = use_signal(|| id);
    use_cleanup_effect(move || {
        if !survey.read().is_moving {
            return;
        }
        let finish = move || {
            survey.write().go_on();
            focus_on(&frame_id.peek());
        };
        let timer = start_timeout(finish, MOVE_ON_MS);
        on_cleanup(move || timer.clear());
    });
    let press_key = move |event: KeyboardEvent| {
        let has_modifier = event.modifiers().meta() || event.modifiers().ctrl();
        if has_modifier {
            return;
        }
        let is_handled = survey.write().press(&event.key().to_string());
        if is_handled {
            event.prevent_default();
        }
    };
    let go_back = move |_: MouseEvent| {
        survey.write().go_back();
        focus_on(&frame_id.peek());
    };
    let start_again = move |_: MouseEvent| {
        survey.set(Survey::new());
        focus_on(&frame_id.peek());
    };
    let keep_enter = move |event: KeyboardEvent| {
        if event.key() == Key::Enter {
            event.stop_propagation();
        }
    };
    rsx! {
        section {
            id: frame_id.peek().clone(),
            tabindex: "0",
            aria_label: "Four questions about bread",
            class: cn(&[CARD, "focus-visible:ring-ring/50 min-h-[25rem] max-w-md gap-6 p-6 outline-none focus-visible:ring-[3px]"]),
            onkeydown: press_key,
            div { class: "flex items-center gap-3", onkeydown: keep_enter,
                Button {
                    variant: ButtonVariant::Ghost,
                    size: ButtonSize::IconSm,
                    aria_label: "Previous question",
                    disabled: survey.read().place == 0,
                    onclick: go_back,
                    ArrowLeftIcon {}
                }
                span { class: BAR,
                    span {
                        class: BAR_FILL,
                        style: bar_style_of(survey.read().place, QUESTIONS.len()),
                    }
                }
                p { role: "status", class: "text-muted-foreground shrink-0 text-xs tabular-nums",
                    {survey.read().place_text()}
                }
            }
            if survey.read().is_finished() {
                div {
                    class: "flex flex-1 flex-col items-center justify-center gap-3 text-center transition-opacity duration-300 starting:opacity-0",
                    span {
                        class: "bg-success/10 text-success-foreground flex size-11 items-center justify-center rounded-full",
                        CheckIcon { class: "size-5" }
                    }
                    h3 { class: "text-xl font-semibold", "Thank you" }
                    p { class: "text-muted-foreground max-w-64 text-[13px] text-pretty",
                        "Ines reads every answer on Sunday evening, when the ovens are off."
                    }
                    Button {
                        variant: ButtonVariant::Outline,
                        onclick: start_again,
                        "Answer again"
                    }
                }
            } else {
                for place in survey.read().shown_place() {
                    Step { key: "{place}", place, survey }
                }
                p { class: "text-muted-foreground mt-auto flex items-center gap-1.5 text-xs",
                    Kbd { "A" }
                    "to"
                    Kbd { "D" }
                    "to answer"
                }
            }
        }
    }
}

/// The parts this component shares with others of its category.
pub mod parts;
