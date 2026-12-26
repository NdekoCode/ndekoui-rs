use leptos::ev;
use leptos::prelude::*;
use ndekoui_leptos::cn;
use ndekoui_leptos::icons::{ArrowLeftIcon, CheckIcon, ChevronRightIcon, RotateCcwIcon};

use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};

use super::parts::looks::{CARD, CHOICE, STEP};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
enum Step {
    Kind,
    Guests,
    Allergies,
    Pickup,
    Address,
    Result,
}

struct Choice {
    text: &'static str,
    next: Step,
}

const fn choice(text: &'static str, next: Step) -> Choice {
    Choice { text, next }
}

const KIND_CHOICES: [Choice; 3] = [
    choice("A birthday", Step::Guests),
    choice("A meeting at work", Step::Pickup),
    choice("Just for me", Step::Allergies),
];

const GUEST_CHOICES: [Choice; 3] = [
    choice("Up to eight", Step::Allergies),
    choice("Up to twenty", Step::Allergies),
    choice("More than twenty", Step::Pickup),
];

const ALLERGY_CHOICES: [Choice; 3] = [
    choice("Nuts", Step::Pickup),
    choice("Sesame", Step::Pickup),
    choice("None that I know of", Step::Pickup),
];

const PICKUP_CHOICES: [Choice; 2] = [
    choice("I will come to the shop", Step::Result),
    choice("Bring it to me", Step::Address),
];

const ADDRESS_CHOICES: [Choice; 3] = [
    choice("On the coast road", Step::Result),
    choice("Up the hill", Step::Result),
    choice("Somewhere else", Step::Result),
];

impl Step {
    fn title(self) -> &'static str {
        match self {
            Step::Kind => "What is the cake for?",
            Step::Guests => "How many people will share it?",
            Step::Allergies => "Is there something to leave out?",
            Step::Pickup => "How does it get to you?",
            Step::Address => "Where do you live?",
            Step::Result => "Here is what we suggest",
        }
    }

    fn choices(self) -> &'static [Choice] {
        match self {
            Step::Kind => &KIND_CHOICES,
            Step::Guests => &GUEST_CHOICES,
            Step::Allergies => &ALLERGY_CHOICES,
            Step::Pickup => &PICKUP_CHOICES,
            Step::Address => &ADDRESS_CHOICES,
            Step::Result => &[],
        }
    }

    fn short(self) -> &'static str {
        match self {
            Step::Kind => "For",
            Step::Guests => "Guests",
            Step::Allergies => "Without",
            Step::Pickup => "Delivery",
            Step::Address => "Address",
            Step::Result => "Result",
        }
    }
}

const PATH_ROW: &str = "hover:bg-foreground/5 focus-visible:ring-ring/40 flex w-full cursor-pointer items-start gap-2.5 rounded-md p-1.5 text-left outline-none transition-[background-color,opacity,translate] duration-200 focus-visible:ring-[3px] starting:-translate-y-1 starting:opacity-0 motion-reduce:transition-opacity";

#[derive(Clone, Debug, PartialEq)]
struct Trail {
    past: Vec<(Step, usize)>,
    step: Step,
}

impl Trail {
    fn new() -> Self {
        Self {
            past: Vec::new(),
            step: Step::Kind,
        }
    }

    fn choose(&mut self, index: usize) {
        let next = self.step.choices()[index].next;
        self.past.push((self.step, index));
        self.step = next;
    }

    fn return_to(&mut self, step: Step) {
        let place = self.past.iter().position(|(past, _)| *past == step);
        if let Some(place) = place {
            self.past.truncate(place);
            self.step = step;
        }
    }

    fn go_back(&mut self) {
        if let Some((step, _)) = self.past.pop() {
            self.step = step;
        }
    }

    fn answer_to(&self, step: Step) -> Option<usize> {
        let mut past = self.past.iter();
        let found = past.find(|(asked, _)| *asked == step);
        found.map(|(_, index)| *index)
    }

    fn cake(&self) -> &'static str {
        let is_big = self.answer_to(Step::Guests) == Some(2);
        let is_work = self.answer_to(Step::Kind) == Some(1);
        let is_small = self.answer_to(Step::Kind) == Some(2);
        if is_big || is_work {
            return "Two trays of plum cake, already cut";
        }
        if self.answer_to(Step::Allergies) == Some(0) {
            return "The honey cake, made without nuts";
        }
        if is_small {
            return "One slice of each cake in a box";
        }
        "The honey cake, whole, with candles"
    }

    fn delivery(&self) -> &'static str {
        if self.answer_to(Step::Pickup) == Some(0) {
            return "Ready at the counter from eight.";
        }
        match self.answer_to(Step::Address) {
            Some(0) => "The van passes before nine.",
            Some(1) => "The van passes before eleven.",
            _ => "We call you to agree on a place.",
        }
    }
}

fn answer_text_of(step: Step, index: usize) -> &'static str {
    step.choices()[index].text
}

#[component]
pub fn Questionnaire05() -> impl IntoView {
    let trail = RwSignal::new(Trail::new());
    view! {
        <section aria-label="Find a cake" class=cn(&[CARD, "min-h-88 max-w-2xl sm:flex-row"])>
            <div class="flex min-w-0 flex-1 flex-col gap-4 p-5" aria-live="polite">
                <For each=move || [trail.read().step] key=|step| *step let:step>
                    <div class=STEP>
                        <h3 class="text-lg font-semibold text-balance">{step.title()}</h3>
                        <div class="flex flex-col gap-1.5">
                            <For each=move || 0..step.choices().len() key=|index| *index let:index>
                                <button
                                    type="button"
                                    class=CHOICE
                                    on:click=move |_| trail.write().choose(index)
                                >
                                    <span class="flex-1">{step.choices()[index].text}</span>
                                    <ChevronRightIcon class="text-muted-foreground size-4" />
                                </button>
                            </For>
                        </div>
                        <Show when=move || step == Step::Result>
                            <div class="bg-primary/8 flex flex-col gap-1 rounded-lg p-4">
                                <p class="text-sm font-semibold">{move || trail.read().cake()}</p>
                                <p class="text-muted-foreground text-[13px]">
                                    {move || trail.read().delivery()}
                                </p>
                            </div>
                            <Button
                                variant=ButtonVariant::Outline
                                class="w-fit"
                                on_click=move |_: ev::MouseEvent| trail.set(Trail::new())
                            >
                                <RotateCcwIcon />
                                "Start over"
                            </Button>
                        </Show>
                    </div>
                </For>
                <Button
                    variant=ButtonVariant::Ghost
                    size=ButtonSize::Sm
                    class="mt-auto -ml-2 w-fit"
                    disabled=Signal::derive(move || trail.read().past.is_empty())
                    on_click=move |_: ev::MouseEvent| trail.write().go_back()
                >
                    <ArrowLeftIcon />
                    "Back"
                </Button>
            </div>
            <aside
                aria-label="Your answers"
                class="bg-foreground/[0.025] hairline-t border-border flex flex-col gap-1 p-4 sm:hairline-l sm:w-56 sm:shrink-0 sm:border-t-0"
            >
                <p class="px-1.5 pb-1 text-xs font-medium">"Your answers"</p>
                <For each=move || trail.read().past.clone() key=|past| past.0 let:past>
                    <button
                        type="button"
                        title="Change this answer"
                        class=PATH_ROW
                        on:click=move |_| trail.write().return_to(past.0)
                    >
                        <CheckIcon class="text-success-foreground mt-0.5 size-3.5 shrink-0" />
                        <span class="flex min-w-0 flex-col">
                            <span class="text-muted-foreground text-xs">{past.0.short()}</span>
                            <span class="text-[13px] text-pretty">
                                {answer_text_of(past.0, past.1)}
                            </span>
                        </span>
                    </button>
                </For>
                <Show when=move || trail.read().past.is_empty()>
                    <p class="text-muted-foreground px-1.5 text-xs text-pretty">
                        "They will line up here. Press one to change it, the next questions may differ."
                    </p>
                </Show>
            </aside>
        </section>
    }
}
