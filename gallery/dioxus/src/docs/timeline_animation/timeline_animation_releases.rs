//! The release history of ndekoui's Timeline Animation page, as
//! `app/docs/timeline-animation/timeline-animation-releases.tsx` draws it:
//! two years of versions, the newest one in colour.

use dioxus::prelude::*;
use ndekoui_dioxus::motion::use_scroll_container;

use crate::components::core::timeline_animation::{TimelineAnimation, TimelineAnimationItem};
use crate::components::ui::chip::Chip;

struct Release {
    version: &'static str,
    date: &'static str,
    title: &'static str,
    text: &'static str,
}

const RELEASES: [Release; 6] = [
    Release {
        version: "v2.4",
        date: "October 2026",
        title: "Shared notebooks",
        text: "Invite people to a notebook and see where they are typing. Comments stay in the margin.",
    },
    Release {
        version: "v2.0",
        date: "June 2026",
        title: "A new editor",
        text: "Tables, checklists and code blocks in the same note. Older notes open exactly as they were.",
    },
    Release {
        version: "v1.6",
        date: "February 2026",
        title: "Offline first",
        text: "Notes save on the device and sync when the connection comes back, even after a week.",
    },
    Release {
        version: "v1.2",
        date: "September 2025",
        title: "Search inside images",
        text: "The text in photos of whiteboards and receipts can now be searched like any other note.",
    },
    Release {
        version: "v1.0",
        date: "April 2025",
        title: "First public release",
        text: "Notebooks, tags and a quick capture window that opens from anywhere on the desktop.",
    },
    Release {
        version: "v0.4",
        date: "November 2024",
        title: "Private beta",
        text: "Two hundred people used Quillnote every day for a month and told us what was missing.",
    },
];

fn chip_color_of(index: usize) -> &'static str {
    if index == 0 {
        return "var(--primary)";
    }
    "var(--muted-foreground)"
}

fn release_item((index, release): (usize, Release)) -> Element {
    rsx! {
        TimelineAnimationItem {
            key: "{release.version}",
            div {
                class: "flex items-center gap-2",
                Chip {
                    color: chip_color_of(index),
                    class: "tabular-nums",
                    {release.version}
                }
                span {
                    class: "text-muted-foreground text-xs",
                    {release.date}
                }
            }
            h3 {
                class: "text-foreground mt-2 text-sm font-medium",
                {release.title}
            }
            p {
                class: "text-muted-foreground mt-1 text-[13px]",
                {release.text}
            }
        }
    }
}

#[component]
pub fn TimelineAnimationReleases() -> Element {
    let container_ref = use_scroll_container();
    let releases = RELEASES.into_iter().enumerate();

    rsx! {
        div {
            "data-ndekoui-scroll": container_ref.mark(),
            onmounted: move |event| container_ref.on_mounted(event),
            class: "relative h-[460px] w-full overflow-y-auto rounded-xl px-6 sm:px-10",
            div {
                class: "flex h-[180px] flex-col justify-end gap-1 pb-8",
                h2 {
                    class: "text-foreground text-base font-semibold text-balance",
                    "Quillnote release history"
                }
                p {
                    class: "text-muted-foreground text-[13px]",
                    "Two years of notes, newest first"
                }
            }
            TimelineAnimation {
                container_ref,
                class: "max-w-md",
                {releases.map(release_item)}
            }
            div {
                class: "h-[240px]",
            }
        }
    }
}
