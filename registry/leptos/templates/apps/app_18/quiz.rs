use leptos::prelude::*;
use ndekoui_leptos::cn;
use ndekoui_leptos::icons::{ArrowRightIcon, CheckIcon, RotateCcwIcon, XIcon};

use crate::components::ui::audio_player::MediaPlayer;
use crate::components::ui::button::{Button, ButtonVariant};
use crate::components::ui::radio_group::{RadioGroup, RadioGroupItem};

use super::data::LESSONS;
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
fn ChoiceRow(
    label: &'static str,
    is_right: bool,
    is_picked: Memo<bool>,
    is_checked: Memo<bool>,
) -> impl IntoView {
    let is_answer = move || is_checked.get() && is_right;
    let is_wrong_pick = move || {
        let is_checked_pick = is_checked.get() && is_picked.get();
        is_checked_pick && !is_right
    };
    let look = move || {
        cn(&[
            CHOICE,
            choice_look_of(is_picked.get(), is_right, is_checked.get()),
        ])
    };
    view! {
        <label class=look>
            <RadioGroupItem value=label attr:aria-label=label />
            <span class="min-w-0 flex-1">{label}</span>
            <Show when=is_answer>
                <CheckIcon class="size-4 shrink-0" />
            </Show>
            <Show when=is_wrong_pick>
                <XIcon class="size-4 shrink-0" />
            </Show>
        </label>
    }
}

#[component]
fn QuestionCard(place: usize, question: Question, course: RwSignal<Course>) -> impl IntoView {
    let answer = Memo::new(move |_| course.with(|course| course.answer_of(place)));
    let is_checked = Memo::new(move |_| course.with(Course::is_checked));
    let value = Signal::derive(move || {
        let label = answer.get().map_or("", |choice| question.choices[choice]);
        label.to_string()
    });
    let choices = move || {
        question
            .choices
            .into_iter()
            .enumerate()
            .map(|(index, label)| {
                let is_right = question.right == index;
                let is_picked = Memo::new(move |_| answer.get() == Some(index));
                view! {
                    <ChoiceRow
                        label=label
                        is_right=is_right
                        is_picked=is_picked
                        is_checked=is_checked
                    />
                }
            })
            .collect_view()
    };
    view! {
        <div class="flex min-w-0 flex-1 flex-col gap-2">
            <p class="text-[13px] font-medium">{question.text}</p>
            <RadioGroup
                value=value
                disabled=is_checked
                attr:aria-label=question.text
                on_value_change=move |label: String| {
                    course.update(|course| course.answer(place, &label));
                }
                class="gap-1.5"
            >
                {choices()}
            </RadioGroup>
            <Show when=move || is_checked.get()>
                <p class="text-muted-foreground text-xs">{question.why}</p>
            </Show>
        </div>
    }
}

#[component]
pub fn Quiz(course: RwSignal<Course>, player: MediaPlayer) -> impl IntoView {
    let current = Memo::new(move |_| course.with(|course| course.current));
    let is_checked = Memo::new(move |_| course.with(Course::is_checked));
    let cannot_check = Signal::derive(move || !course.with(Course::can_check));
    let score = Memo::new(move |_| course.with(Course::score));
    let has_failed = move || score.get() < QUESTIONS;
    let next = Memo::new(move |_| {
        let next = course.with(Course::next);
        next.filter(|_| score.get() == QUESTIONS)
    });
    let cards = move || {
        let lesson = LESSONS[current.get()];
        let questions = lesson.questions;
        questions
            .into_iter()
            .enumerate()
            .map(|(place, question)| {
                view! { <QuestionCard place=place question=question course=course /> }
            })
            .collect_view()
    };
    let check = move || {
        view! {
            <Button
                variant=ButtonVariant::Outline
                disabled=cannot_check
                on_click=move |_| course.update(Course::check)
            >
                "Check my answers"
            </Button>
        }
    };
    let next_button = move || {
        let lesson = next.get();
        lesson.map(|lesson| {
            view! {
                <Button on_click=move |_| open_lesson(course, player, lesson)>
                    "Next lesson"
                    <ArrowRightIcon />
                </Button>
            }
        })
    };
    view! {
        <section
            aria-label="Quiz"
            class="bg-card hairline-ring ring-border flex flex-col gap-4 rounded-xl p-4 shadow-[0_1px_2px_rgb(0_0_0/0.04)]"
        >
            <h2 class="text-sm font-medium">"Quiz, 2 questions"</h2>
            <div class="flex flex-col gap-5 @4xl:flex-row">{cards}</div>
            <div class="flex flex-wrap items-center gap-2">
                <Show when=move || is_checked.get() fallback=check>
                    <p class="mr-auto text-[13px] font-medium">{move || result_of(score.get())}</p>
                    <Show when=has_failed>
                        <Button
                            variant=ButtonVariant::Outline
                            on_click=move |_| course.update(Course::retry)
                        >
                            <RotateCcwIcon />
                            "Try again"
                        </Button>
                    </Show>
                    {next_button}
                </Show>
            </div>
        </section>
    }
}
