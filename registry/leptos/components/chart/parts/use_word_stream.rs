#![allow(dead_code, reason = "each chart uses only some of the stream helpers")]

use leptos::prelude::*;

use crate::components::hooks::use_timeouts::{Timeouts, use_timeouts};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum StreamStatus {
    #[default]
    Idle,
    Thinking,
    Streaming,
    Done,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct WordStream {
    pub status: StreamStatus,
    pub words: Vec<String>,
    pub shown: usize,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct StreamTiming {
    pub think_ms: u64,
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

pub fn words_of(text: &str) -> Vec<String> {
    let words = text.split_whitespace();
    words.map(String::from).collect()
}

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

pub fn spoken_stream_of(stream: &WordStream) -> String {
    if stream.status == StreamStatus::Done {
        return text_of(stream);
    }
    String::new()
}

fn reveal(stream: RwSignal<WordStream>, shown: usize) {
    stream.update(|current| current.shown = shown);
}

fn advance(stream: RwSignal<WordStream>, status: StreamStatus) {
    stream.update(|current| current.status = status);
}

#[derive(Clone, Copy)]
pub struct WordStreamer {
    stream: RwSignal<WordStream>,
    timeouts: Timeouts,
}

impl WordStreamer {
    pub fn stream(&self) -> Signal<WordStream> {
        self.stream.into()
    }

    pub fn start(&self, text: &str, timing: StreamTiming) {
        self.timeouts.clear_all();
        let words = words_of(text);
        let count = words.len();
        let stream = self.stream;
        stream.set(WordStream {
            status: StreamStatus::Thinking,
            words,
            shown: 0,
        });
        let start_streaming = move || advance(stream, StreamStatus::Streaming);
        self.timeouts.schedule(start_streaming, timing.think_ms);
        for shown in 1..=count {
            let elapsed = shown as u64 * timing.word_ms;
            let show_word = move || reveal(stream, shown);
            self.timeouts.schedule(show_word, timing.think_ms + elapsed);
        }
        let stream_ms = count as u64 * timing.word_ms;
        let last_word_at = timing.think_ms + stream_ms;
        let settle_ms = timing.word_ms * 2;
        let finish = move || advance(stream, StreamStatus::Done);
        self.timeouts.schedule(finish, last_word_at + settle_ms);
    }

    pub fn show(&self, next: WordStream) {
        self.timeouts.clear_all();
        self.stream.set(next);
    }
}

pub fn use_word_stream(initial: WordStream) -> WordStreamer {
    let stream = RwSignal::new(initial);
    let timeouts = use_timeouts();
    WordStreamer { stream, timeouts }
}
