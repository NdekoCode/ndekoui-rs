//! The changelog of ndekoui's Timeline Animation page, as
//! `app/docs/timeline-animation/timeline-animation-changelog.tsx` draws it:
//! what shipped, entry by entry, with who shipped it.

use dioxus::prelude::*;
use ndekoui_dioxus::motion::use_scroll_container;

use crate::components::core::timeline_animation::{TimelineAnimation, TimelineAnimationItem};
use crate::components::ui::avatar::Avatar;

struct Entry {
    date: &'static str,
    title: &'static str,
    author: &'static str,
    changes: &'static [&'static str],
}

const ENTRIES: [Entry; 4] = [
    Entry {
        date: "Oct 28",
        title: "Faster sync on large notebooks",
        author: "Léa Martin",
        changes: &[
            "Notebooks with more than 5,000 notes open in under a second",
            "Sync resumes where it stopped after a lost connection",
        ],
    },
    Entry {
        date: "Oct 14",
        title: "Templates for meeting notes",
        author: "Kofi Mensah",
        changes: &[
            "Agenda, decisions and follow-ups in one template",
            "Attendees are filled in from the calendar event",
        ],
    },
    Entry {
        date: "Sep 30",
        title: "Keyboard shortcuts you can change",
        author: "Ana Duarte",
        changes: &[
            "Every command can take a shortcut of your choice",
            "Conflicts are shown before you save",
            "Shortcuts sync between the desktop and the web",
        ],
    },
    Entry {
        date: "Sep 12",
        title: "Dark mode for printed notes",
        author: "Tomás Reyes",
        changes: &["Exports keep light colours, whatever the theme on screen"],
    },
];

fn entry_item(entry: Entry) -> Element {
    let changes = entry.changes.iter().map(|change| {
        rsx! {
            li {
                key: "{change}",
                {*change}
            }
        }
    });

    rsx! {
        TimelineAnimationItem {
            key: "{entry.title}",
            class: "pb-12",
            span {
                class: "text-muted-foreground text-xs tabular-nums",
                {entry.date}
            }
            h3 {
                class: "text-foreground mt-1 text-sm font-medium",
                {entry.title}
            }
            ul {
                class: "text-muted-foreground mt-2 flex list-disc flex-col gap-1 ps-4 text-[13px]",
                {changes}
            }
            div {
                class: "mt-3 flex items-center gap-2",
                Avatar {
                    class: "size-5",
                    seed: entry.author,
                }
                span {
                    class: "text-muted-foreground text-xs",
                    {entry.author}
                }
            }
        }
    }
}

#[component]
pub fn TimelineAnimationChangelog() -> Element {
    let container_ref = use_scroll_container();

    rsx! {
        div {
            "data-ndekoui-scroll": container_ref.mark(),
            onmounted: move |event| container_ref.on_mounted(event),
            class: "relative h-[460px] w-full overflow-y-auto rounded-xl px-6 sm:px-10",
            div {
                class: "flex h-[180px] flex-col justify-end gap-1 pb-8",
                h2 {
                    class: "text-foreground text-base font-semibold text-balance",
                    "Changelog"
                }
                p {
                    class: "text-muted-foreground text-[13px]",
                    "What shipped in Quillnote this autumn"
                }
            }
            TimelineAnimation {
                container_ref,
                class: "max-w-md",
                {ENTRIES.into_iter().map(entry_item)}
            }
            div {
                class: "h-[240px]",
            }
        }
    }
}
