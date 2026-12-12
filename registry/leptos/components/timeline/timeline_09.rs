use leptos::prelude::*;
use ndekoui_leptos::cn;

use super::parts::dates::stamp_label_of;
use crate::components::ui::timeline::{Timeline, TimelineContent, TimelineDate, TimelineItem};

#[derive(Clone, Copy)]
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
fn ToneDot(tone: Tone) -> impl IntoView {
    let color = tone_dot_of(tone);
    let classes = cn(&["size-1.5 rounded-full", color]);
    view! {
        <span aria-hidden="true" class="flex h-5 shrink-0 items-center">
            <span class=classes></span>
        </span>
    }
}

fn entry_of(entry: &'static LogEntry, step: u32) -> impl IntoView + use<> {
    let tone = entry.tone;
    let word = tone_word_of(tone);
    let tone_note = format!("{word}: ");
    let message = entry.message;
    let at = entry.at;
    let stamp = stamp_label_of(at);
    view! {
        <TimelineItem step=step attr:role="listitem" class=LOG_ROW>
            <ToneDot tone=tone />
            <TimelineContent class="text-foreground leading-5">
                <span class="sr-only">{tone_note}</span>
                {message}
                <TimelineDate attr:datetime=at class="mt-1 mb-0">
                    {stamp}
                </TimelineDate>
            </TimelineContent>
        </TimelineItem>
    }
}

/// A warehouse log in a card: a colored dot per entry and its time, no
/// rail.
#[component]
pub fn Timeline09() -> impl IntoView {
    let entries = move || {
        let entries = WAREHOUSE_LOG.iter().zip(1u32..);
        let entries = entries.map(|(entry, step)| entry_of(entry, step));
        entries.collect_view()
    };
    view! {
        <Timeline
            attr:role="list"
            attr:aria-label="Brightmoor Supply warehouse log"
            class=LOG_CARD
        >
            {entries}
        </Timeline>
    }
}
