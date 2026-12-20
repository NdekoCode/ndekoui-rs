use dioxus::prelude::*;
use ndekoui_dioxus::cn;

use self::parts::dates::stamp_label_of;
use crate::components::timeline::{Timeline, TimelineContent, TimelineDate, TimelineItem};

#[derive(Clone, Copy, PartialEq)]
enum Tone {
    Done,
    Notice,
    Warning,
}

struct LogEntry {
    at: &'static str,
    message: &'static str,
    tone: Tone,
}

const WAREHOUSE_LOG: [LogEntry; 4] = [
    LogEntry {
        at: "2026-11-12T10:55:00",
        message: "Pallet BS-20418 put away in rack 01-B.",
        tone: Tone::Done,
    },
    LogEntry {
        at: "2026-11-12T10:50:00",
        message: "Cold room door left open for more than two minutes.",
        tone: Tone::Warning,
    },
    LogEntry {
        at: "2026-11-12T10:45:00",
        message: "Dock 2 scanner back online after a restart.",
        tone: Tone::Done,
    },
    LogEntry {
        at: "2026-11-12T10:40:00",
        message: "Stock count started for aisle 02.",
        tone: Tone::Notice,
    },
];

const LOG_CARD: &str = "bg-card hairline-ring ring-border w-full max-w-md rounded-xl py-1.5 shadow-[0_1px_2px_rgb(0_0_0/0.04)]";

/// The log has no rail: each row gives back the room the timeline keeps
/// for one.
const LOG_ROW: &str = concat!(
    "flex-row gap-2.5 px-4 py-2.5 ",
    "group-data-[orientation=vertical]/timeline:ms-0 group-data-[orientation=vertical]/timeline:not-last:pb-2.5",
);

fn tone_dot_of(tone: Tone) -> &'static str {
    match tone {
        Tone::Done => "bg-success",
        Tone::Notice => "bg-info",
        Tone::Warning => "bg-warning",
    }
}

fn tone_word_of(tone: Tone) -> &'static str {
    match tone {
        Tone::Done => "Done",
        Tone::Notice => "Notice",
        Tone::Warning => "Warning",
    }
}

/// The dot sits in a box as tall as one line of text, so it stays on the
/// first line of a long message.
#[component]
fn ToneDot(tone: Tone) -> Element {
    let color = tone_dot_of(tone);
    let classes = cn(&["size-1.5 rounded-full", color]);
    rsx! {
        span { aria_hidden: "true", class: "flex h-5 shrink-0 items-center",
            span { class: classes }
        }
    }
}

fn entry_of(entry: &'static LogEntry, step: u32) -> Element {
    let word = tone_word_of(entry.tone);
    let stamp = stamp_label_of(entry.at);
    rsx! {
        TimelineItem {
            key: "{entry.at}",
            step,
            role: "listitem",
            class: LOG_ROW,
            ToneDot { tone: entry.tone }
            TimelineContent { class: "text-foreground leading-5",
                span { class: "sr-only", "{word}: " }
                "{entry.message}"
                TimelineDate { "datetime": entry.at, class: "mt-1 mb-0", "{stamp}" }
            }
        }
    }
}

/// A warehouse log in a card: a colored dot per entry and its time, no
/// rail.
#[component]
pub fn Timeline09() -> Element {
    rsx! {
        Timeline {
            role: "list",
            aria_label: "Brightmoor Supply warehouse log",
            class: LOG_CARD,
            for (entry, step) in WAREHOUSE_LOG.iter().zip(1u32..) {
                {entry_of(entry, step)}
            }
        }
    }
}

/// The parts this component shares with others of its category.
pub mod parts;
