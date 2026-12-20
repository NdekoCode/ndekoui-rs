//! The changelog of ndekoui's Timeline Animation page, as
//! `app/docs/timeline-animation/timeline-animation-changelog.tsx` draws it:
//! what shipped, entry by entry, with who shipped it.

use leptos::html::Div;
use leptos::prelude::*;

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

fn entry_item(entry: Entry) -> impl IntoView {
    let changes = entry
        .changes
        .iter()
        .map(|change| view! { <li>{*change}</li> });

    view! {
        <TimelineAnimationItem class="pb-12">
            <span class="text-muted-foreground text-xs tabular-nums">{entry.date}</span>
            <h3 class="text-foreground mt-1 text-sm font-medium">{entry.title}</h3>
            <ul class="text-muted-foreground mt-2 flex list-disc flex-col gap-1 ps-4 text-[13px]">
                {changes.collect_view()}
            </ul>
            <div class="mt-3 flex items-center gap-2">
                <Avatar class="size-5" seed=entry.author />
                <span class="text-muted-foreground text-xs">{entry.author}</span>
            </div>
        </TimelineAnimationItem>
    }
}

#[component]
pub fn TimelineAnimationChangelog() -> impl IntoView {
    let container_ref = NodeRef::<Div>::new();

    view! {
        <div
            node_ref=container_ref
            class="relative h-[460px] w-full overflow-y-auto rounded-xl px-6 sm:px-10"
        >
            <div class="flex h-[180px] flex-col justify-end gap-1 pb-8">
                <h2 class="text-foreground text-base font-semibold text-balance">"Changelog"</h2>
                <p class="text-muted-foreground text-[13px]">
                    "What shipped in Quillnote this autumn"
                </p>
            </div>
            <TimelineAnimation container_ref=container_ref class="max-w-md">
                {ENTRIES.map(entry_item).collect_view()}
            </TimelineAnimation>
            <div class="h-[240px]"></div>
        </div>
    }
}
