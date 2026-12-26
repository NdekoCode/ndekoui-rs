#![allow(dead_code, reason = "a project uses only some of the parts")]

use std::time::Duration;

use leptos::attr::custom::custom_attribute;
use leptos::prelude::*;

use crate::components::lib::words::{leading_space_of, words_of};

const SHOWN_WORD: &str = "relative opacity-100 transition-opacity duration-300 ease-(--ease-out-strong) starting:opacity-0";

const WAITING_WORD: &str = "invisible opacity-0";

const ARRIVING_WORD: &str =
    "transition-opacity duration-300 ease-(--ease-out-strong) starting:opacity-0";

pub fn use_revealed_count(
    total: Signal<usize>,
    is_running: Signal<bool>,
    step_ms: Signal<u32>,
    per_step: usize,
) -> Signal<usize> {
    let count = RwSignal::new(0_usize);
    let is_ticking = Memo::new(move |_| {
        let is_below_total = count.get() < total.get();
        is_running.get() && is_below_total
    });

    Effect::new(move |_| {
        if !is_ticking.get() {
            return;
        }
        let goal = total.get();
        let milliseconds = u64::from(step_ms.get());
        let delay = Duration::from_millis(milliseconds);
        let tick = move || {
            count.update(|current| {
                let next = *current + per_step;
                *current = next.min(goal);
            });
        };
        let interval = set_interval_with_handle(tick, delay).ok();
        on_cleanup(move || {
            if let Some(interval) = interval {
                interval.clear();
            }
        });
    });
    count.into()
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

fn space_before(index: usize) -> Option<&'static str> {
    let space = leading_space_of(index);
    if space.is_empty() {
        return None;
    }
    Some(space)
}

fn text_of(word: String) -> Option<String> {
    if word.is_empty() {
        return None;
    }
    Some(word)
}

#[component]
pub fn StreamCaret() -> impl IntoView {
    view! {
        <span
            aria-hidden="true"
            class="bg-foreground/50 absolute start-full top-[0.2em] ms-0.5 h-[1em] w-0.5 animate-pulse rounded-full"
        />
    }
}

#[component]
fn TrailingCaret() -> impl IntoView {
    view! {
        <span
            aria-hidden="true"
            class="bg-foreground/50 inline-block h-[1em] w-[2px] animate-pulse rounded-full align-[-0.15em]"
        />
    }
}

fn kept_word(
    index: usize,
    word: String,
    shown: Signal<usize>,
    is_streaming: Signal<bool>,
) -> impl IntoView {
    let ink = move || {
        let is_shown = index < shown.get();
        ink_class_of(is_streaming.get(), is_shown)
    };
    let has_caret = move || {
        let is_last_shown = index + 1 == shown.get();
        is_streaming.get() && is_last_shown
    };

    view! {
        {space_before(index)}
        <span {..custom_attribute("class", ink)}>
            {text_of(word)} <Show when=has_caret>
                <StreamCaret />
            </Show>
        </span>
    }
}

#[component]
fn KeptWords(
    words: Signal<Vec<String>>,
    shown: Signal<usize>,
    is_streaming: Signal<bool>,
) -> impl IntoView {
    move || {
        let current = words.get();
        let numbered = current.into_iter().enumerate();
        let spans = numbered.map(|(index, word)| kept_word(index, word, shown, is_streaming));
        spans.collect_view()
    }
}

fn arrived_indices(words: Signal<Vec<String>>, shown: Signal<usize>) -> Vec<usize> {
    let length = words.with(Vec::len);
    let count = shown.get().min(length);
    (0..count).collect()
}

#[component]
fn GrowingWords(
    words: Signal<Vec<String>>,
    shown: Signal<usize>,
    is_streaming: Signal<bool>,
) -> impl IntoView {
    let arrived = move || arrived_indices(words, shown);
    let word_at = move |index: usize| {
        let word = words.with(|current| current.get(index).cloned());
        word.and_then(text_of)
    };
    let is_caret_shown = move || is_streaming.get();

    view! {
        <For each=arrived key=|index| *index let:index>
            <span class=ARRIVING_WORD>{move || word_at(index)} " "</span>
        </For>
        <Show when=is_caret_shown>
            <TrailingCaret />
        </Show>
    }
}

#[component]
pub fn StreamedWords(
    #[prop(into)] words: Signal<Vec<String>>,
    #[prop(into)] shown: Signal<usize>,
    #[prop(into, optional)] is_streaming: Signal<bool>,
    #[prop(into, default = true.into())] keeps_place: Signal<bool>,
    #[prop(into, optional)] class: MaybeProp<String>,
) -> impl IntoView {
    let class_value = move || class.get();
    let is_kept = move || keeps_place.get();

    view! {
        <span {..custom_attribute("class", class_value)}>
            <Show
                when=is_kept
                fallback=move || {
                    view! { <GrowingWords words=words shown=shown is_streaming=is_streaming /> }
                }
            >
                <KeptWords words=words shown=shown is_streaming=is_streaming />
            </Show>
        </span>
    }
}

#[component]
pub fn StreamedText(
    #[prop(into)] text: Signal<String>,
    #[prop(into)] is_streaming: Signal<bool>,
    #[prop(into)] is_active: Signal<bool>,
    #[prop(into)] word_ms: Signal<u32>,
) -> impl IntoView {
    let words = Memo::new(move |_| words_of(&text.get()));
    let total = Signal::derive(move || words.with(Vec::len));
    let is_running = Signal::derive(move || is_streaming.get() && is_active.get());
    let count = use_revealed_count(total, is_running, word_ms, 1);
    let shown = Signal::derive(move || {
        let current = count.get();
        shown_count_of(is_streaming.get(), current, total.get())
    });

    view! { <StreamedWords words=words shown=shown is_streaming=is_streaming /> }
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

fn inked_word(
    index: usize,
    word: String,
    is_streaming: Signal<bool>,
    word_ms: Signal<u32>,
) -> impl IntoView {
    let style = move || arrival_delay_of(is_streaming.get(), index, word_ms.get());
    let ink = move || arriving_ink_of(is_streaming.get());

    view! {
        {space_before(index)}
        <span {..custom_attribute("style", style)} {..custom_attribute("class", ink)}>
            {text_of(word)}
        </span>
    }
}

#[component]
pub fn StreamedInk(
    #[prop(into)] text: Signal<String>,
    #[prop(into)] is_streaming: Signal<bool>,
    #[prop(into)] word_ms: Signal<u32>,
) -> impl IntoView {
    move || {
        let current = text.get();
        let words = current.split(' ').map(String::from);
        let numbered = words.enumerate();
        let spans = numbered.map(|(index, word)| inked_word(index, word, is_streaming, word_ms));
        spans.collect_view()
    }
}
