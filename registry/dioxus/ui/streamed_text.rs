//! Text that arrives word by word with a soft fade: a word that waits keeps
//! its place without ink, so nothing under the paragraph moves, and only the
//! text draws again.

#![allow(dead_code, reason = "a project uses only some of the parts")]

use dioxus::core::Task;
use dioxus::prelude::*;

use crate::components::lib::words::{leading_space_of, words_of};

const SHOWN_WORD: &str = "relative opacity-100 transition-opacity duration-300 ease-(--ease-out-strong) starting:opacity-0";

const WAITING_WORD: &str = "invisible opacity-0";

const ARRIVING_WORD: &str =
    "transition-opacity duration-300 ease-(--ease-out-strong) starting:opacity-0";

/// Waits the number of milliseconds it receives. The page keeps the time,
/// since Dioxus desktop and mobile run Rust outside the webview.
const WAIT: &str = r#"
const delay = await dioxus.recv();
await new Promise((resolve) => setTimeout(resolve, delay));
"#;

/// Waits `delay_ms` milliseconds on the page's timer.
async fn wait_ms(delay_ms: u32) {
    let timer = document::eval(WAIT);
    let _ = timer.send(delay_ms);
    let _ = timer.await;
}

/// Adds `per_step` to the count every `step_ms`, up to `total`, until the
/// task is cancelled.
async fn tick(mut count: Signal<usize>, total: usize, step_ms: u32, per_step: usize) {
    loop {
        wait_ms(step_ms).await;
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

/// Counts up to `total`, `per_step` at a time every `step_ms`, while
/// `is_running`. The count starts again only when the component mounts: a
/// round that plays again has to mount it again.
pub fn use_revealed_count(total: usize, is_running: bool, step_ms: u32, per_step: usize) -> usize {
    let count = use_signal(|| 0_usize);
    let current = count();
    let is_below_total = current < total;
    let is_ticking = is_running && is_below_total;
    let mut ticker = use_hook(|| CopyValue::new(None::<Task>));

    // Effects run once the page has the render, and never on the server.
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

/// How many words show: the count while the text streams, else all of them.
pub fn shown_count_of(is_streaming: bool, count: usize, total: usize) -> usize {
    if is_streaming {
        return count;
    }
    total
}

/// A word that waits keeps its place without ink, so a paragraph has its
/// final height from its first word and nothing under it moves while it
/// streams. Text that is not streaming carries no transition.
pub fn ink_class_of(is_streaming: bool, is_shown: bool) -> Option<&'static str> {
    if !is_streaming {
        return None;
    }
    if is_shown {
        return Some(SHOWN_WORD);
    }
    Some(WAITING_WORD)
}

/// Sits after the last word that arrived, inside that word, which
/// `ink_class_of` makes `relative`.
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

/// The ink of the word at `index` when `shown` words have arrived.
fn ink_at(index: usize, shown: usize, is_streaming: bool) -> Option<&'static str> {
    let is_shown = index < shown;
    ink_class_of(is_streaming, is_shown)
}

/// Whether the word at `index` is the last one that arrived while the text
/// streams, so the caret follows it.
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

/// Each word fades in as it mounts, so a line that grows settles word by
/// word with no script per frame.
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

/// Words that arrive one after the other, a caret after the last one while
/// more are coming.
#[component]
pub fn StreamedWords(
    words: Vec<String>,
    /// How many of the words have arrived.
    shown: usize,
    /// More words are coming: a caret follows the last one that arrived.
    #[props(default)]
    is_streaming: bool,
    /// True lays every word out from the start, so nothing under the text
    /// moves while it streams and a text that is not streaming shows all its
    /// words. False lets the line grow as its words arrive.
    #[props(default = true)]
    keeps_place: bool,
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

/// A text that streams word by word. Only this text draws again while it
/// streams.
#[component]
pub fn StreamedText(
    #[props(into)] text: String,
    is_streaming: bool,
    /// False off screen and in a hidden tab: the text holds where it is.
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

/// Every word is in the page from the start, so the paragraph has its final
/// height at once and a screen reader gets the whole text. Only the ink
/// arrives, each word through its own delay, so nothing ticks in script
/// while the text arrives.
#[component]
pub fn StreamedInk(
    #[props(into)] text: String,
    /// True for a text that has just been written: its words fade in one
    /// after the other.
    is_streaming: bool,
    word_ms: u32,
) -> Element {
    // Split on spaces only: the line breaks of a text shown with
    // `whitespace-pre-line` stay inside their words.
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
