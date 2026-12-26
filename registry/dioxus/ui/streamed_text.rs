#![allow(dead_code, reason = "a project uses only some of the parts")]

use dioxus::core::Task;
use dioxus::prelude::*;
use ndekoui_dioxus::time::Ticker;

use crate::components::lib::words::{leading_space_of, words_of};

const SHOWN_WORD: &str = "relative opacity-100 transition-opacity duration-300 ease-(--ease-out-strong) starting:opacity-0";

const WAITING_WORD: &str = "invisible opacity-0";

const ARRIVING_WORD: &str =
    "transition-opacity duration-300 ease-(--ease-out-strong) starting:opacity-0";

async fn tick(mut count: Signal<usize>, total: usize, step_ms: u32, per_step: usize) {
    let delay_ms = u64::from(step_ms);
    let mut ticker = Ticker::every_ms(delay_ms);
    while ticker.next().await {
        let next = *count.peek() + per_step;
        count.set(next.min(total));
    }
}

fn stop(mut ticker: CopyValue<Option<Task>>) {
    let running = ticker.take();
    if let Some(task) = running {
        task.cancel();
    }
}

pub fn use_revealed_count(total: usize, is_running: bool, step_ms: u32, per_step: usize) -> usize {
    let count = use_signal(|| 0_usize);
    let current = count();
    let is_below_total = current < total;
    let is_ticking = is_running && is_below_total;
    let mut ticker = use_hook(|| CopyValue::new(None::<Task>));

    let dependencies = (&is_ticking, &total, &step_ms, &per_step);
    let follow = use_reactive(
        dependencies,
        move |(is_ticking, total, step_ms, per_step)| {
            stop(ticker);
            if !is_ticking {
                return;
            }
            let task = spawn(tick(count, total, step_ms, per_step));
            ticker.set(Some(task));
        },
    );
    use_effect(follow);
    use_drop(move || stop(ticker));
    current
}

pub fn shown_count_of(is_streaming: bool, count: usize, total: usize) -> usize {
    if is_streaming {
        return count;
    }
    total
}

pub fn ink_class_of(is_streaming: bool, is_shown: bool) -> Option<&'static str> {
    if !is_streaming {
        return None;
    }
    if is_shown {
        return Some(SHOWN_WORD);
    }
    Some(WAITING_WORD)
}

#[component]
pub fn StreamCaret() -> Element {
    rsx! {
        span {
            aria_hidden: "true",
            class: "bg-foreground/50 absolute start-full top-[0.2em] ms-0.5 h-[1em] w-0.5 animate-pulse rounded-full",
        }
    }
}

#[component]
fn TrailingCaret() -> Element {
    rsx! {
        span {
            aria_hidden: "true",
            class: "bg-foreground/50 inline-block h-[1em] w-[2px] animate-pulse rounded-full align-[-0.15em]",
        }
    }
}

fn ink_at(index: usize, shown: usize, is_streaming: bool) -> Option<&'static str> {
    let is_shown = index < shown;
    ink_class_of(is_streaming, is_shown)
}

fn has_caret_at(index: usize, shown: usize, is_streaming: bool) -> bool {
    let is_last_shown = index + 1 == shown;
    is_streaming && is_last_shown
}

#[component]
fn KeptWords(words: Vec<String>, shown: usize, is_streaming: bool) -> Element {
    rsx! {
        for (index, word) in words.iter().enumerate() {
            Fragment { key: "{index}",
                {leading_space_of(index)}
                span { class: ink_at(index, shown, is_streaming),
                    "{word}"
                    if has_caret_at(index, shown, is_streaming) {
                        StreamCaret {}
                    }
                }
            }
        }
    }
}

#[component]
fn GrowingWords(words: Vec<String>, shown: usize, is_streaming: bool) -> Element {
    let count = shown.min(words.len());
    let arrived = &words[..count];

    rsx! {
        for (index, word) in arrived.iter().enumerate() {
            span { key: "{index}", class: ARRIVING_WORD, "{word} " }
        }
        if is_streaming {
            TrailingCaret {}
        }
    }
}

#[component]
pub fn StreamedWords(
    words: Vec<String>,
    shown: usize,
    #[props(default)] is_streaming: bool,
    #[props(default = true)] keeps_place: bool,
    #[props(into)] class: Option<String>,
) -> Element {
    rsx! {
        span { class,
            if keeps_place {
                KeptWords { words, shown, is_streaming }
            } else {
                GrowingWords { words, shown, is_streaming }
            }
        }
    }
}

#[component]
pub fn StreamedText(
    #[props(into)] text: String,
    is_streaming: bool,
    is_active: bool,
    word_ms: u32,
) -> Element {
    let words = words_of(&text);
    let total = words.len();
    let is_running = is_streaming && is_active;
    let count = use_revealed_count(total, is_running, word_ms, 1);
    let shown = shown_count_of(is_streaming, count, total);

    rsx! {
        StreamedWords { words, shown, is_streaming }
    }
}

fn arriving_ink_of(is_streaming: bool) -> Option<&'static str> {
    if is_streaming {
        return Some(ARRIVING_WORD);
    }
    None
}

fn arrival_delay_of(is_streaming: bool, index: usize, word_ms: u32) -> Option<String> {
    if !is_streaming {
        return None;
    }
    let step = usize::try_from(word_ms).unwrap_or(usize::MAX);
    let delay = index.saturating_mul(step);
    Some(format!("transition-delay:{delay}ms"))
}

#[component]
pub fn StreamedInk(#[props(into)] text: String, is_streaming: bool, word_ms: u32) -> Element {
    let words = text.split(' ');

    rsx! {
        for (index, word) in words.enumerate() {
            Fragment { key: "{index}",
                {leading_space_of(index)}
                span {
                    style: arrival_delay_of(is_streaming, index, word_ms),
                    class: arriving_ink_of(is_streaming),
                    "{word}"
                }
            }
        }
    }
}
