//! The column of release notes of ndekoui's Marquee page, as
//! `app/docs/marquee/marquee-vertical.tsx` draws it.

use dioxus::prelude::*;

use crate::components::core::marquee::{Marquee, MarqueeDirection};

struct ReleaseNote {
    version: &'static str,
    note: &'static str,
}

const NOTES: [ReleaseNote; 6] = [
    ReleaseNote {
        version: "2.4.0",
        note: "Boards remember the last filter you used",
    },
    ReleaseNote {
        version: "2.3.2",
        note: "Export a sprint as a CSV from its menu",
    },
    ReleaseNote {
        version: "2.3.0",
        note: "Press G then B to jump to your boards",
    },
    ReleaseNote {
        version: "2.2.1",
        note: "Due dates follow your time zone",
    },
    ReleaseNote {
        version: "2.2.0",
        note: "Archive a project without losing its history",
    },
    ReleaseNote {
        version: "2.1.0",
        note: "Mentions notify people who follow the task",
    },
];

fn note_card(release: ReleaseNote) -> Element {
    rsx! {
        div {
            key: "{release.version}",
            class: "bg-foreground/[0.04] flex flex-col gap-1 rounded-xl px-3.5 py-3",
            span {
                class: "text-muted-foreground font-mono text-xs tabular-nums",
                {release.version}
            }
            span {
                class: "text-foreground text-[13px]",
                {release.note}
            }
        }
    }
}

#[component]
pub fn MarqueeVertical() -> Element {
    rsx! {
        Marquee {
            direction: MarqueeDirection::Vertical,
            gap: 12.0,
            class: "h-[320px] w-full max-w-xs px-1",
            {NOTES.into_iter().map(note_card)}
        }
    }
}
