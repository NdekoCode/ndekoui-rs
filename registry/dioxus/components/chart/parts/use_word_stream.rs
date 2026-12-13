#![allow(dead_code, reason = "each chart uses only some of the stream helpers")]

use dioxus::prelude::*;

use crate::components::hooks::use_timeouts::use_timeouts;

/// Where a text stands on its way in.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum StreamStatus {
    #[default]
    Idle,
    Thinking,
    Streaming,
    Done,
}

/// A text as it arrives, word after word.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct WordStream {
    pub status: StreamStatus,
    pub words: Vec<String>,
    /// How many of the words have arrived.
    pub shown: usize,
}

/// How fast a text arrives.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct StreamTiming {
    /// Milliseconds before the first word.
    pub think_ms: u64,
    /// Milliseconds between two words.
    pub word_ms: u64,
}

impl Default for StreamTiming {
    fn default() -> Self {
        Self {
            think_ms: 900,
            word_ms: 55,
        }
    }
}

/// The words of a text, split on runs of spaces, with none for a text that holds only spaces.
pub fn words_of(text: &str) -> Vec<String> {
    let words = text.split_whitespace();
    words.map(String::from).collect()
}

/// A text that is already there, with nothing left to arrive.
pub fn arrived_stream_of(text: &str) -> WordStream {
    let words = words_of(text);
    let shown = words.len();
    WordStream {
        status: StreamStatus::Done,
        words,
        shown,
    }
}

pub fn text_of(stream: &WordStream) -> String {
    stream.words.join(" ")
}

/// What a screen reader hears: the whole text once it has arrived, never each word on its way.
pub fn spoken_stream_of(stream: &WordStream) -> String {
    if stream.status == StreamStatus::Done {
        return text_of(stream);
    }
    String::new()
}

fn reveal(mut stream: Signal<WordStream>, shown: usize) {
    stream.with_mut(|current| current.shown = shown);
}

fn advance(mut stream: Signal<WordStream>, status: StreamStatus) {
    stream.with_mut(|current| current.status = status);
}

/// A text that arrives the way a model writes it, and the controls that start it or show one at
/// once. `use_word_stream` gives it.
#[derive(Clone, Copy, PartialEq)]
pub struct WordStreamer {
    stream: Signal<WordStream>,
    starter: Callback<(String, StreamTiming)>,
    shower: Callback<WordStream>,
}

impl WordStreamer {
    pub fn stream(&self) -> WordStream {
        self.stream.cloned()
    }

    /// A moment of thought, then `text` word after word.
    pub fn start(&self, text: &str, timing: StreamTiming) {
        let text = text.to_string();
        self.starter.call((text, timing));
    }

    pub fn show(&self, next: WordStream) {
        self.shower.call(next);
    }
}

/// A text that arrives the way a model writes it: a moment of thought, then word after word. A real
/// product replaces it with its own stream and keeps the same `WordStream` shape. The timers belong
/// to the component that calls it, whoever starts the text.
pub fn use_word_stream(initial: WordStream) -> WordStreamer {
    let mut stream = use_signal(|| initial);
    let timeouts = use_timeouts();
    let starter = use_callback(move |(text, timing): (String, StreamTiming)| {
        timeouts.clear_all();
        let words = words_of(&text);
        let count = words.len();
        stream.set(WordStream {
            status: StreamStatus::Thinking,
            words,
            shown: 0,
        });
        let start_streaming = move || advance(stream, StreamStatus::Streaming);
        timeouts.schedule(start_streaming, timing.think_ms);
        for shown in 1..=count {
            let elapsed = shown as u64 * timing.word_ms;
            let show_word = move || reveal(stream, shown);
            timeouts.schedule(show_word, timing.think_ms + elapsed);
        }
        let stream_ms = count as u64 * timing.word_ms;
        let last_word_at = timing.think_ms + stream_ms;
        let settle_ms = timing.word_ms * 2;
        let finish = move || advance(stream, StreamStatus::Done);
        timeouts.schedule(finish, last_word_at + settle_ms);
    });
    let shower = use_callback(move |next: WordStream| {
        timeouts.clear_all();
        stream.set(next);
    });
    WordStreamer {
        stream,
        starter,
        shower,
    }
}
