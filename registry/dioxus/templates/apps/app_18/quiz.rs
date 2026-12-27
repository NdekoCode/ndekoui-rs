use dioxus::prelude::*;
use ndekoui_dioxus::cn;
use ndekoui_dioxus::icons::{ArrowRightIcon, CheckIcon, RotateCcwIcon, XIcon};

use crate::components::ui::audio_player::MediaPlayer;
use crate::components::ui::button::{Button, ButtonVariant};
use crate::components::ui::radio_group::{RadioGroup, RadioGroupItem};

use super::lessons::open_lesson;
use super::model::{Course, QUESTIONS, Question, result_of};

const CHOICE: &str = "has-[:focus-visible]:ring-ring/25 flex cursor-pointer items-center gap-2.5 rounded-lg px-3 py-2 text-[13px] transition-colors duration-150 has-[:focus-visible]:ring-[3px]";

fn choice_look_of(is_picked: bool, is_right: bool, is_checked: bool) -> &'static str {
    if is_checked && is_right {
        return "bg-success/10 text-success-foreground";
    }
    if is_checked && is_picked {
        return "bg-destructive/10 text-destructive-ink";
    }
    if is_picked {
        return "bg-foreground/[0.07]";
    }
    "bg-foreground/[0.03] hover:bg-foreground/[0.06]"
}

#[component]
fn ChoiceRow(label: &'static str, is_picked: bool, is_right: bool, is_checked: bool) -> Element {
    let is_wrong_pick = is_checked && is_picked && !is_right;
    let is_answer = is_checked && is_right;
    rsx! {
        label { class: cn(&[CHOICE, choice_look_of(is_picked, is_right, is_checked)]),
            RadioGroupItem { value: label, aria_label: label }
            span { class: "min-w-0 flex-1", "{label}" }
            if is_answer {
                CheckIcon { class: "size-4 shrink-0" }
            }
            if is_wrong_pick {
                XIcon { class: "size-4 shrink-0" }
            }
        }
    }
}

#[component]
fn QuestionCard(place: usize, question: Question, course: Signal<Course>) -> Element {
    let mut course = course;
    let answer = course.read().answer_of(place);
    let is_checked = course.read().is_checked();
    let value = answer.map_or("", |choice| question.choices[choice]);
    rsx! {
        div { class: "flex min-w-0 flex-1 flex-col gap-2",
            p { class: "text-[13px] font-medium", "{question.text}" }
            RadioGroup {
                value,
                disabled: is_checked,
                aria_label: question.text,
                on_value_change: move |label: String| course.write().answer(place, &label),
                class: "gap-1.5",
                for (index , label) in question.choices.into_iter().enumerate() {
                    ChoiceRow {
                        key: "{label}",
                        label,
                        is_picked: answer == Some(index),
                        is_right: question.right == index,
                        is_checked,
                    }
                }
            }
            if is_checked {
                p { class: "text-muted-foreground text-xs", "{question.why}" }
            }
        }
    }
}

#[component]
pub fn Quiz(course: Signal<Course>, player: MediaPlayer) -> Element {
    let mut course = course;
    let current = course.read().current;
    let questions = course.read().lesson().questions;
    let is_checked = course.read().is_checked();
    let can_check = course.read().can_check();
    let score = course.read().score();
    let next = course.read().next();
    let has_passed = score == QUESTIONS;
    rsx! {
        section { "aria-label": "Quiz", class: "bg-card hairline-ring ring-border flex flex-col gap-4 rounded-xl p-4 shadow-[0_1px_2px_rgb(0_0_0/0.04)]",
            h2 { class: "text-sm font-medium", "Quiz, 2 questions" }
            div { class: "flex flex-col gap-5 @4xl:flex-row",
                for (place , question) in questions.into_iter().enumerate() {
                    QuestionCard { key: "{current}-{place}", place, question, course }
                }
            }
            div { class: "flex flex-wrap items-center gap-2",
                if !is_checked {
                    Button {
                        variant: ButtonVariant::Outline,
                        disabled: !can_check,
                        onclick: move |_| course.write().check(),
                        "Check my answers"
                    }
                } else {
                    p { class: "mr-auto text-[13px] font-medium", "{result_of(score)}" }
                    if !has_passed {
                        Button {
                            variant: ButtonVariant::Outline,
                            onclick: move |_| course.write().retry(),
                            RotateCcwIcon {}
                            "Try again"
                        }
                    }
                    if let Some(lesson) = next.filter(|_| has_passed) {
                        Button { onclick: move |_| open_lesson(course, player, lesson),
                            "Next lesson"
                            ArrowRightIcon {}
                        }
                    }
                }
            }
        }
    }
}
