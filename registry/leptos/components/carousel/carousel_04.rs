use leptos::ev;
use leptos::prelude::*;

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
pub fn Carousel04() -> impl IntoView {
    let index = RwSignal::new(0_usize);
    let answers = RwSignal::new(vec![None::<usize>; QUESTIONS.len()]);
    let is_end = move || index.get() == QUESTIONS.len();
    let has_answer = move || {
        let place = index.get();
        let answer = answers.with(|answers| answers.get(place).copied());
        answer.flatten().is_some()
    };
    let restart = move |_: ev::MouseEvent| {
        answers.set(vec![None; QUESTIONS.len()]);
        index.set(0);
    };
    let questions = move || {
        let slides = QUESTIONS
            .into_iter()
            .enumerate()
            .map(move |(position, question)| {
                let choices = question.choices.into_iter().enumerate();
                let choices = choices.map(move |(choice, text)| {
                    let is_picked =
                        move || answers.with(|answers| answers[position] == Some(choice));
                    let pick = move |_: ev::MouseEvent| {
                        answers.update(|answers| answers[position] = Some(choice));
                        index.set(position + 1);
                    };
                    view! {
                        <button
                            type="button"
                            aria-pressed=move || is_picked().to_string()
                            class=CHOICE
                            on:click=pick
                        >
                            {text}
                        </button>
                    }
                });
                view! {
                    <CarouselItem class="flex flex-col gap-2 p-1">
                        <p class="mb-1 min-h-10 text-[13px] font-medium text-balance">
                            {question.text}
                        </p>
                        {choices.collect_view()}
                    </CarouselItem>
                }
            });
        slides.collect_view()
    };
    let noted = move || {
        let rows = QUESTIONS
            .into_iter()
            .enumerate()
            .map(move |(position, question)| {
                let answer = move || answers.with(|answers| answer_of(question, answers[position]));
                view! {
                    <dt class="text-muted-foreground">{question.short}</dt>
                    <dd class="truncate">{answer}</dd>
                }
            });
        rows.collect_view()
    };
    view! {
        <section aria-label="Library survey" class=CARD>
            <div class="flex items-center justify-between gap-3">
                <h3 class="text-sm font-medium">"Three short questions"</h3>
                <p aria-live="polite" class="text-muted-foreground text-xs tabular-nums">
                    {move || answers.with(|answers| answered_text_of(answers))}
                </p>
            </div>
            <Carousel
                aria_label="Questions"
                index=index
                on_index_change=move |next: usize| index.set(next)
            >
                <CarouselContent>
                    {questions()}
                    <CarouselItem class="flex flex-col items-center gap-3 p-1 text-center">
                        <Show when=is_end>
                            <DrawnCheck tone=DrawnCheckTone::Success class="size-8" />
                        </Show>
                        <p class="text-[13px] font-medium">"Thank you, here is what we noted"</p>
                        <dl class="grid w-full grid-cols-[auto_1fr] gap-x-4 gap-y-1 text-start text-[13px]">
                            {noted()}
                        </dl>
                        <Button
                            variant=ButtonVariant::Outline
                            size=ButtonSize::Sm
                            on_click=restart
                        >
                            "Answer again"
                        </Button>
                    </CarouselItem>
                </CarouselContent>
                <div class="flex h-9 items-center justify-between gap-3 pt-2">
                    <CarouselDots />
                    <Show when=move || !is_end()>
                        <Button
                            variant=ButtonVariant::Ghost
                            size=ButtonSize::Sm
                            on_click=move |_: ev::MouseEvent| index.update(|index| *index += 1)
                        >
                            {move || next_label_of(has_answer())}
                        </Button>
                    </Show>
                </div>
            </Carousel>
        </section>
    }
}
