use dioxus::prelude::*;
use ndekoui_dioxus::effect::{on_cleanup, start_timeout, use_cleanup_effect};
use ndekoui_dioxus::icons::PencilIcon;
use ndekoui_dioxus::{cn, use_id};

use crate::components::words::count_of;
use crate::components::button::{Button, ButtonSize, ButtonVariant};
use crate::components::checkbox::Checkbox;
use crate::components::input::Input;
use crate::components::label::Label;
use crate::components::page_moves::focus_on;
use crate::components::spinner::Spinner;

use self::parts::looks::CARD;

struct Entry {
    question: &'static str,
    is_needed: bool,
}

const ENTRIES: [Entry; 5] = [
    Entry {
        question: "Name on the order",
        is_needed: true,
    },
    Entry {
        question: "Phone number",
        is_needed: true,
    },
    Entry {
        question: "Which loaves, and how many",
        is_needed: true,
    },
    Entry {
        question: "Day of delivery",
        is_needed: true,
    },
    Entry {
        question: "A word for the driver",
        is_needed: false,
    },
];

const SEND_MS: u64 = 1100;

#[derive(Clone, Copy, Debug, PartialEq)]
enum Stage {
    Review,
    Sending,
    Sent,
}

#[derive(Clone, Debug, PartialEq)]
struct Review {
    answers: Vec<String>,
    editing: Option<usize>,
    draft: String,
    stage: Stage,
    has_agreed: bool,
}

impl Review {
    fn new() -> Self {
        let answers = [
            "Tove Lindahl",
            "",
            "2 rye, 12 poppy rolls",
            "Friday before nine",
            "",
        ];
        Self {
            answers: answers.map(str::to_string).to_vec(),
            editing: None,
            draft: String::new(),
            stage: Stage::Review,
            has_agreed: false,
        }
    }

    fn edit(&mut self, index: usize) {
        self.draft = self.answers[index].clone();
        self.editing = Some(index);
    }

    fn keep(&mut self) {
        if let Some(index) = self.editing.take() {
            self.answers[index] = self.draft.trim().to_string();
        }
    }

    fn cancel(&mut self) {
        self.editing = None;
    }

    fn is_missing(&self, index: usize) -> bool {
        ENTRIES[index].is_needed && self.answers[index].is_empty()
    }

    fn missing_count(&self) -> usize {
        let indexes = 0..ENTRIES.len();
        indexes.filter(|index| self.is_missing(*index)).count()
    }

    fn can_send(&self) -> bool {
        let is_whole = self.missing_count() == 0 && self.editing.is_none();
        let can_leave = self.has_agreed && self.stage == Stage::Review;
        is_whole && can_leave
    }

    fn shown_answer(&self, index: usize) -> String {
        let answer = self.answers[index].clone();
        if !answer.is_empty() {
            return answer;
        }
        if self.is_missing(index) {
            return "Missing".to_string();
        }
        "Nothing written".to_string()
    }

    fn answer_class(&self, index: usize) -> &'static str {
        if self.is_missing(index) {
            return "text-destructive-ink";
        }
        if self.answers[index].is_empty() {
            return "text-muted-foreground";
        }
        ""
    }

    fn message(&self) -> String {
        match (self.stage, self.missing_count()) {
            (Stage::Sent, _) => "The order is in. We bake it on Thursday night.".to_string(),
            (_, 0) => "Everything is filled in".to_string(),
            (_, count) => format!("{} still missing", count_of(count, "answer", None)),
        }
    }
}

fn edit_label_of(index: usize) -> String {
    format!("Edit: {}", ENTRIES[index].question)
}

fn field_id_of(base: &str, index: usize) -> String {
    format!("{base}-field-{index}")
}

fn button_id_of(base: &str, index: usize) -> String {
    format!("{base}-edit-{index}")
}

#[component]
fn EntryRow(index: usize, base: Signal<String>, mut review: Signal<Review>) -> Element {
    let start = move |_: MouseEvent| {
        review.write().edit(index);
        focus_on(&field_id_of(&base.peek(), index));
    };
    let submit = move |event: FormEvent| {
        event.prevent_default();
        review.write().keep();
        focus_on(&button_id_of(&base.peek(), index));
    };
    let press_key = move |event: KeyboardEvent| {
        if event.key().to_string() == "Escape" {
            event.stop_propagation();
            review.write().cancel();
            focus_on(&button_id_of(&base.peek(), index));
        }
    };
    rsx! {
        div {
            class: "hairline-b border-border flex min-h-15 flex-col justify-center px-4 py-2.5 last:border-b-0",
            if review.read().editing == Some(index) {
                form {
                    class: "flex flex-col gap-1.5 transition-opacity duration-200 starting:opacity-0",
                    onsubmit: submit,
                    onkeydown: press_key,
                    Label { r#for: field_id_of(&base.peek(), index), {ENTRIES[index].question} }
                    div { class: "flex gap-1.5",
                        div { class: "min-w-0 flex-1",
                            Input {
                                id: field_id_of(&base.peek(), index),
                                value: review.read().draft.clone(),
                                on_value_change: move |next: String| review.write().draft = next,
                            }
                        }
                        Button { r#type: "submit", "Keep" }
                    }
                }
            } else {
                div { class: "flex items-center gap-3",
                    div { class: "flex min-w-0 flex-1 flex-col",
                        span { class: "text-muted-foreground text-xs", {ENTRIES[index].question} }
                        span {
                            class: cn(&["text-[13px] wrap-break-word", review.read().answer_class(index)]),
                            {review.read().shown_answer(index)}
                        }
                    }
                    if review.read().stage == Stage::Review {
                        Button {
                            id: button_id_of(&base.peek(), index),
                            variant: ButtonVariant::Ghost,
                            size: ButtonSize::IconSm,
                            aria_label: edit_label_of(index),
                            onclick: start,
                            PencilIcon {}
                        }
                    }
                }
            }
        }
    }
}

#[component]
pub fn Questionnaire06() -> Element {
    let mut review = use_signal(Review::new);
    let id = use_id();
    let base = use_signal(|| id);
    use_cleanup_effect(move || {
        if review.read().stage != Stage::Sending {
            return;
        }
        let timer = start_timeout(move || review.write().stage = Stage::Sent, SEND_MS);
        on_cleanup(move || timer.clear());
    });
    rsx! {
        section { aria_label: "Check your answers", class: cn(&[CARD, "max-w-md"]),
            header { class: "hairline-b border-border p-4",
                h3 { class: "text-base font-semibold", "Check your answers" }
                p { role: "status", class: "text-muted-foreground text-[13px]",
                    {review.read().message()}
                }
            }
            div {
                for index in 0..ENTRIES.len() {
                    EntryRow { key: "{index}", index, base, review }
                }
            }
            footer { class: "hairline-t border-border flex flex-col gap-3 p-4",
                if review.read().stage == Stage::Sent {
                    Button {
                        variant: ButtonVariant::Outline,
                        class: "w-full",
                        onclick: move |_| review.set(Review::new()),
                        "New order"
                    }
                } else {
                    label {
                        class: "flex cursor-pointer items-start gap-2.5 text-[13px] text-pretty",
                        Checkbox {
                            class: "mt-0.5",
                            checked: review.read().has_agreed,
                            on_checked_change: move |next: bool| review.write().has_agreed = next,
                        }
                        "Someone will be home to take the bread"
                    }
                    Button {
                        class: "w-full",
                        disabled: !review.read().can_send(),
                        onclick: move |_| review.write().stage = Stage::Sending,
                        if review.read().stage == Stage::Sending {
                            Spinner { class: "size-4", label: "Sending" }
                        }
                        "Send the order"
                    }
                }
            }
        }
    }
}

/// The parts this component shares with others of its category.
pub mod parts;
