use leptos::ev;
use leptos::prelude::*;
use ndekoui_leptos::icons::EyeIcon;
use ndekoui_leptos::{cn, use_id};

use crate::components::crypto::parts::panel::{Callout, CalloutTone, Illustrative, Outcome, Panel};
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::chat_motion::Fold;
use crate::components::ui::checkbox::Checkbox;
use crate::components::ui::label::Label;
use crate::components::ui::status_orb::StatusOrbTone;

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

fn question_view(
    place: usize,
    answers: RwSignal<Answers>,
    on_answer: Callback<(usize, &'static str)>,
) -> impl IntoView {
    let label = question_of(place);
    let words = CHOICES[place].into_iter().map(move |word| {
        let is_picked = move || answers.get()[place] == Some(word);
        let variant = Signal::derive(move || choice_variant_of(is_picked()));
        view! {
            <Button
                variant=variant
                attr:aria-pressed=move || is_picked().to_string()
                on_click=move |_: ev::MouseEvent| on_answer.run((place, word))
            >
                {word}
            </Button>
        }
    });
    view! {
        <div role="group" aria-label=label.clone() class="flex flex-col gap-1.5">
            <span class="text-[13px] font-medium">{label.clone()}</span>
            <div class="grid grid-cols-2 gap-1.5 sm:grid-cols-4">{words.collect_view()}</div>
        </div>
    }
}

fn word_row(index: usize, word: &'static str) -> impl IntoView {
    view! {
        <li class="bg-foreground/[0.04] flex items-baseline gap-2 rounded-md px-2.5 py-1.5 text-[13px]">
            <span class="text-muted-foreground w-4 text-end text-xs tabular-nums">
                {index + 1}
            </span>
            <span class="font-mono">{word}</span>
        </li>
    }
}

#[component]
pub fn Crypto14() -> impl IntoView {
    let step = RwSignal::new(Step::Write);
    let is_shown = RwSignal::new(false);
    let has_written = RwSignal::new(false);
    let answers = RwSignal::new(Answers::default());
    let has_error = RwSignal::new(false);
    let check_id = StoredValue::new(use_id());
    let hint = Signal::derive(move || step_words_of(step.get()).to_string());
    let is_locked = Signal::derive(move || !is_shown.get() && !has_written.get());
    let has_not_written = Signal::derive(move || !has_written.get());
    let is_unfinished = Signal::derive(move || !are_all_given(answers.get()));

    let show = Callback::new(move |_: ev::MouseEvent| is_shown.set(true));
    let check = Callback::new(move |_: ev::MouseEvent| step.set(Step::Check));
    let answer = Callback::new(move |(place, word): (usize, &'static str)| {
        let next = answered(answers.get_untracked(), place, word);
        answers.set(next);
        has_error.set(false);
    });
    let verify = Callback::new(move |_: ev::MouseEvent| {
        if are_all_right(answers.get_untracked()) {
            is_shown.set(false);
            step.set(Step::Done);
            return;
        }
        has_error.set(true);
    });
    let go_back = Callback::new(move |_: ev::MouseEvent| {
        answers.set(Answers::default());
        has_error.set(false);
        is_shown.set(false);
        step.set(Step::Write);
    });

    let write_view = move || {
        let words = WORDS
            .into_iter()
            .enumerate()
            .map(|(index, word)| word_row(index, word));
        let grid_class = move || cn(&[WORD_GRID, blur_of(is_shown.get())]);
        let is_hidden = move || {
            let is_hidden = !is_shown.get();
            is_hidden.to_string()
        };
        view! {
            <div class="relative">
                <ol aria-hidden=is_hidden class=grid_class>
                    {words.collect_view()}
                </ol>
                <Show when=move || !is_shown.get()>
                    <div class="absolute inset-0 flex items-center justify-center">
                        <Button variant=ButtonVariant::Outline on_click=show>
                            <EyeIcon />
                            "Show the words"
                        </Button>
                    </div>
                </Show>
            </div>
            <Callout tone=CalloutTone::Warning>
                "Anyone with these words can take everything. No support team will ever ask for them. Avoid photos and copies in the cloud."
            </Callout>
            <div class="flex items-center gap-2.5">
                <Checkbox
                    id=check_id.get_value()
                    checked=has_written
                    disabled=is_locked
                    on_checked_change=move |next: bool| has_written.set(next)
                />
                <Label attr:r#for=check_id.get_value() class="font-normal">
                    "I wrote the 12 words on paper"
                </Label>
            </div>
            <Button size=ButtonSize::Lg class="w-full" disabled=has_not_written on_click=check>
                "Check my backup"
            </Button>
        }
    };
    let check_view = move || {
        let questions = (0..ASKED.len()).map(move |place| question_view(place, answers, answer));
        view! {
            {questions.collect_view()}
            <Fold open=has_error>
                <div role="alert">
                    <Callout tone=CalloutTone::Danger>
                        "At least one word is wrong. Look at your paper again, or go back to the words."
                    </Callout>
                </div>
            </Fold>
            <div class="flex gap-2">
                <Button variant=ButtonVariant::Outline size=ButtonSize::Lg on_click=go_back>
                    "See the words again"
                </Button>
                <Button
                    size=ButtonSize::Lg
                    class="flex-1"
                    disabled=is_unfinished
                    on_click=verify
                >
                    "Confirm"
                </Button>
            </div>
        }
    };
    let done_view = move || {
        view! {
            <Outcome
                tone=StatusOrbTone::Success
                title="Your wallet can be recovered"
                text="Keep the paper somewhere dry and private. A second copy in another place helps."
            >
                <Button variant=ButtonVariant::Outline on_click=go_back>
                    "Review the phrase"
                </Button>
            </Outcome>
        }
    };
    let body = move || match step.get() {
        Step::Write => write_view().into_any(),
        Step::Check => check_view().into_any(),
        Step::Done => done_view().into_any(),
    };

    view! {
        <Panel title="Recovery phrase" hint=hint>
            {body}
            <Illustrative text="Example words, never use them for a real wallet" />
        </Panel>
    }
}
