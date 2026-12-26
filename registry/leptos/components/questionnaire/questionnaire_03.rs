use leptos::ev;
use leptos::prelude::*;
use ndekoui_leptos::{cn, use_id};

use crate::components::lib::words::count_of;
use crate::components::ui::button::Button;
use crate::components::ui::page_moves::focus_on;

use super::parts::looks::{BAR, BAR_FILL, CARD, bar_style_of};

const TOPICS: [&str; 5] = [
    "The bread stays fresh",
    "The shop is easy to find",
    "The staff knows the products",
    "The prices are fair",
    "The opening hours suit me",
];

const LEVELS: [&str; 5] = ["Not at all", "A little", "Partly", "Mostly", "Fully"];

const DOT: &str = "hairline-ring ring-foreground/25 group-hover/cell:ring-foreground/50 group-focus-visible/cell:ring-ring/50 group-aria-checked/cell:bg-primary group-aria-checked/cell:ring-primary flex size-5 items-center justify-center rounded-full transition-[background-color,box-shadow] duration-150 group-focus-visible/cell:ring-[3px]";

const CELL: &str = "group/cell flex h-11 w-full cursor-pointer items-center justify-center gap-2 outline-none max-sm:h-10 max-sm:justify-start max-sm:px-1";

const ROW: &str = "hairline-b border-border data-missing:bg-destructive/[0.06] transition-colors duration-200 last:border-b-0 max-sm:flex max-sm:flex-col max-sm:py-3 sm:table-row";

#[derive(Clone, Debug, PartialEq)]
struct Sheet {
    answers: [Option<usize>; TOPICS.len()],
    shows_missing: bool,
    is_sent: bool,
}

impl Sheet {
    fn new() -> Self {
        Self {
            answers: [None; TOPICS.len()],
            shows_missing: false,
            is_sent: false,
        }
    }

    fn done(&self) -> usize {
        self.answers.iter().flatten().count()
    }

    fn answer(&mut self, topic: usize, level: usize) {
        self.answers[topic] = Some(level);
        self.is_sent = false;
    }

    fn is_missing(&self, topic: usize) -> bool {
        self.shows_missing && self.answers[topic].is_none()
    }

    fn send(&mut self) -> Option<usize> {
        let missing = self.answers.iter().position(Option::is_none);
        self.shows_missing = missing.is_some();
        self.is_sent = missing.is_none();
        missing
    }

    fn press(&mut self, topic: usize, key: &str) -> Option<usize> {
        let last = LEVELS.len() - 1;
        let current = self.answers[topic];
        let next = match key {
            "ArrowRight" => current.map_or(0, |level| (level + 1).min(last)),
            "ArrowLeft" => current.map_or(last, |level| level.saturating_sub(1)),
            _ => return None,
        };
        self.answer(topic, next);
        Some(next)
    }

    fn is_stop(&self, topic: usize, level: usize) -> bool {
        self.answers[topic].unwrap_or(0) == level
    }

    fn message(&self) -> String {
        if self.is_sent {
            return "Thank you, your answers are in".to_string();
        }
        if self.shows_missing {
            let left = TOPICS.len() - self.done();
            return format!(
                "{} still waiting, marked above",
                count_of(left, "line", None)
            );
        }
        format!("{} of {} answered", self.done(), TOPICS.len())
    }
}

fn cell_id_of(base: &str, topic: usize, level: usize) -> String {
    format!("{base}-{topic}-{level}")
}

fn tab_stop_of(is_stop: bool) -> &'static str {
    if is_stop {
        return "0";
    }
    "-1"
}

fn present_if(is_present: bool) -> Option<&'static str> {
    is_present.then_some("")
}

#[component]
fn TopicRow(topic: usize, base: RwSignal<String>, sheet: RwSignal<Sheet>) -> impl IntoView {
    let press_key = move |event: ev::KeyboardEvent| {
        let next = sheet.write().press(topic, &event.key());
        if let Some(level) = next {
            event.prevent_default();
            focus_on(&cell_id_of(&base.read_untracked(), topic, level));
        }
    };
    view! {
        <div
            role="radiogroup"
            aria-label=TOPICS[topic]
            data-missing=move || present_if(sheet.read().is_missing(topic))
            class=ROW
            on:keydown=press_key
        >
            <div class="px-4 text-[13px] text-pretty sm:table-cell sm:py-2 sm:align-middle">
                {TOPICS[topic]}
            </div>
            <For each=move || 0..LEVELS.len() key=|level| *level let:level>
                <div class="max-sm:px-3 sm:table-cell sm:w-20 sm:align-middle">
                    <button
                        type="button"
                        role="radio"
                        id=cell_id_of(&base.read_untracked(), topic, level)
                        tabindex=move || tab_stop_of(sheet.read().is_stop(topic, level))
                        aria-label=LEVELS[level]
                        aria-checked=move || (sheet.read().answers[topic] == Some(level)).to_string()
                        class=CELL
                        on:click=move |_| sheet.write().answer(topic, level)
                    >
                        <span class=DOT>
                            <Show when=move || sheet.read().answers[topic] == Some(level)>
                                <span
                                    class="bg-primary-foreground size-2 rounded-full transition-transform duration-150 starting:scale-0"
                                ></span>
                            </Show>
                        </span>
                        <span class="text-muted-foreground text-xs sm:hidden">{LEVELS[level]}</span>
                    </button>
                </div>
            </For>
        </div>
    }
}

#[component]
pub fn Questionnaire03() -> impl IntoView {
    let sheet = RwSignal::new(Sheet::new());
    let id = use_id();
    let base = RwSignal::new(id);
    let send = move |_: ev::MouseEvent| {
        let missing = sheet.write().send();
        if let Some(topic) = missing {
            focus_on(&cell_id_of(&base.read_untracked(), topic, 0));
        }
    };
    view! {
        <section aria-label="How much do you agree?" class=cn(&[CARD, "max-w-3xl"])>
            <header class="p-4">
                <h3 class="text-base font-semibold">"How much do you agree?"</h3>
                <p class="text-muted-foreground text-[13px]">
                    "One answer for each line, five lines in all."
                </p>
            </header>
            <div class="hairline-t border-border w-full sm:table">
                <div aria-hidden="true" class="text-muted-foreground hidden text-xs sm:table-row">
                    <div class="hairline-b border-border table-cell px-4 py-2"></div>
                    <For each=move || LEVELS key=|level| *level let:level>
                        <div class="hairline-b border-border table-cell py-2 text-center">
                            {level}
                        </div>
                    </For>
                </div>
                <For each=move || 0..TOPICS.len() key=|topic| *topic let:topic>
                    <TopicRow topic=topic base=base sheet=sheet />
                </For>
            </div>
            <footer class="hairline-t border-border flex flex-wrap items-center gap-3 px-4 py-3">
                <div class="flex min-w-40 flex-1 flex-col gap-1.5">
                    <p role="status" class="text-muted-foreground text-xs tabular-nums">
                        {move || sheet.read().message()}
                    </p>
                    <span class=BAR>
                        <span
                            class=BAR_FILL
                            style=move || bar_style_of(sheet.read().done(), TOPICS.len())
                        ></span>
                    </span>
                </div>
                <Button disabled=Signal::derive(move || sheet.read().is_sent) on_click=send>
                    "Send"
                </Button>
            </footer>
        </section>
    }
}
