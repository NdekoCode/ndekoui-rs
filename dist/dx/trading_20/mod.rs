use dioxus::prelude::*;
use ndekoui_dioxus::cn;
use ndekoui_dioxus::effect::{on_cleanup, start_timeout, use_cleanup_effect};
use ndekoui_dioxus::icons::{ArrowUpIcon, BookmarkIcon, InboxIcon};

use self::parts::panel::{ILLUSTRATIVE, Panel};
use crate::components::animated_size::{AnimatedSize, AnimatedSizeAs};
use crate::components::badge::{Badge, BadgeVariant};
use crate::components::button::{Button, ButtonSize, ButtonVariant};
use crate::components::segments::{Segment, Segments};
use crate::components::sparkline::TrendText;

const ARRIVAL_MS: u64 = 6000;

const STORY: &str = "group/story flex gap-2 px-2 transition-[opacity,translate] duration-200 ease-(--ease-out-strong) starting:-translate-y-1 starting:opacity-0 motion-reduce:translate-y-0";

const STORY_BUTTON: &str = "focus-visible:ring-ring/25 hover:bg-foreground/[0.03] flex min-w-0 flex-1 cursor-pointer flex-col gap-1 rounded-md px-2 py-2.5 text-start outline-none transition-colors duration-150 focus-visible:ring-[3px]";

const HEADLINE: &str = "text-[13px] leading-5 text-pretty transition-colors duration-150";

const EMPTY: &str = "flex h-48 flex-col items-center justify-center gap-3 px-6 text-center transition-opacity duration-200 starting:opacity-0";

#[derive(Clone, Copy, Debug, PartialEq)]
struct Story {
    id: u32,
    symbol: &'static str,
    headline: &'static str,
    summary: &'static str,
    source: &'static str,
    age: &'static str,
    since: f64,
}

const LATE_STORY: Story = Story {
    id: 6,
    symbol: "HLDN",
    headline: "Halden Works raises its full year outlook after a strong autumn",
    summary: "Orders for the first three weeks of December already match the whole of last December.",
    source: "Marlow Wire",
    age: "Just now",
    since: 0.12,
};

const STORIES: [Story; 5] = [
    Story {
        id: 5,
        symbol: "KAIO",
        headline: "Kaio Robotics wins a ten year contract with three ports",
        summary: "The first forty cranes start in March. The company keeps its margin forecast.",
        source: "Marlow Wire",
        age: "18 min ago",
        since: 3.84,
    },
    Story {
        id: 4,
        symbol: "NVRA",
        headline: "Novera Grid delays its second wind farm by six months",
        summary: "A supplier missed two deliveries of cable. The budget does not change.",
        source: "The Ledgerman",
        age: "42 min ago",
        since: -2.31,
    },
    Story {
        id: 3,
        symbol: "HLDN",
        headline: "Halden Works names a new head of its rail division",
        summary: "Odile Marchetti ran the northern plants for seven years.",
        source: "The Ledgerman",
        age: "2 h ago",
        since: 0.44,
    },
    Story {
        id: 2,
        symbol: "KAIO",
        headline: "Two analysts lift their price target for Kaio Robotics",
        summary: "Both point to service income, which now makes a third of sales.",
        source: "Quayside Research",
        age: "3 h ago",
        since: 1.27,
    },
    Story {
        id: 1,
        symbol: "NVRA",
        headline: "Regulator opens a review of grid fees",
        summary: "The answer is due in spring. Four operators are concerned.",
        source: "Marlow Wire",
        age: "5 h ago",
        since: -0.9,
    },
];

fn filter_segments() -> Vec<Segment> {
    vec![
        Segment::new("all", "All"),
        Segment::new("HLDN", "HLDN"),
        Segment::new("KAIO", "KAIO"),
        Segment::new("NVRA", "NVRA"),
        Segment::new("saved", "Saved"),
    ]
}

fn shown_stories_of(stories: &[Story], saved: &[u32], filter: &str) -> Vec<Story> {
    stories
        .iter()
        .filter(|story| match filter {
            "all" => true,
            "saved" => saved.contains(&story.id),
            symbol => story.symbol == symbol,
        })
        .copied()
        .collect()
}

fn toggled(known: &[u32], id: u32) -> Vec<u32> {
    let mut next = known.to_vec();
    if next.contains(&id) {
        next.retain(|other| *other != id);
    } else {
        next.push(id);
    }
    next
}

fn headline_class_of(is_read: bool) -> String {
    if is_read {
        return cn(&[HEADLINE, "text-muted-foreground"]);
    }
    cn(&[HEADLINE, "font-medium"])
}

fn bookmark_class_of(is_saved: bool) -> &'static str {
    if is_saved {
        return "text-primary size-3.5 fill-current";
    }
    "text-muted-foreground size-3.5"
}

fn save_label_of(is_saved: bool, story: &Story) -> String {
    let headline = story.headline;
    if is_saved {
        return format!("Remove from saved: {headline}");
    }
    format!("Save for later: {headline}")
}

fn unread_words_of(count: usize) -> String {
    if count == 0 {
        return "All read".to_string();
    }
    format!("{count} unread")
}

fn unread_count_of(stories: &[Story], read: &[u32]) -> usize {
    stories
        .iter()
        .filter(|story| !read.contains(&story.id))
        .count()
}

#[component]
fn StoryRow(
    story: Story,
    is_open: bool,
    is_read: bool,
    is_saved: bool,
    on_open: EventHandler<u32>,
    on_save: EventHandler<u32>,
) -> Element {
    rsx! {
        li { class: STORY,
            button {
                r#type: "button",
                "aria-expanded": "{is_open}",
                class: STORY_BUTTON,
                onclick: move |_| on_open.call(story.id),
                span { class: "text-muted-foreground flex flex-wrap items-center gap-x-2 gap-y-1 text-xs",
                    Badge { variant: BadgeVariant::Outline, "{story.symbol}" }
                    span { "{story.source}" }
                    span { "{story.age}" }
                }
                span { class: headline_class_of(is_read),
                    if !is_read {
                        span { class: "sr-only", "Unread. " }
                    }
                    "{story.headline}"
                }
                AnimatedSize { r#as: AnimatedSizeAs::Span,
                    if is_open {
                        span { class: "text-muted-foreground block pb-1 text-[13px] text-pretty", "{story.summary}" }
                    }
                }
                span { class: "text-muted-foreground flex items-center gap-1.5 text-xs",
                    TrendText { value: story.since, class: "text-xs" }
                    "since this story"
                }
            }
            Button {
                variant: ButtonVariant::Ghost,
                size: ButtonSize::IconSm,
                class: "mt-2 shrink-0",
                aria_pressed: is_saved,
                aria_label: save_label_of(is_saved, &story),
                onclick: move |_| on_save.call(story.id),
                BookmarkIcon { class: bookmark_class_of(is_saved) }
            }
        }
    }
}

#[component]
pub fn Trading20() -> Element {
    let mut stories = use_signal(|| STORIES.to_vec());
    let mut waiting = use_signal(|| None::<Story>);
    let mut filter = use_signal(|| "all".to_string());
    let mut read = use_signal(|| vec![1_u32, 2]);
    let mut saved = use_signal(|| vec![3_u32]);
    let mut open = use_signal(|| None::<u32>);
    use_cleanup_effect(move || {
        let timer = start_timeout(move || waiting.set(Some(LATE_STORY)), ARRIVAL_MS);
        on_cleanup(move || timer.clear());
    });
    let shown = shown_stories_of(&stories.read(), &saved.read(), &filter.read());
    let unread = unread_count_of(&stories.read(), &read.read());
    let open_story = move |id: u32| {
        let is_same = open() == Some(id);
        if is_same {
            open.set(None);
            return;
        }
        open.set(Some(id));
        let is_new = !read.peek().contains(&id);
        if is_new {
            read.write().push(id);
        }
    };
    let save_story = move |id: u32| {
        let next = toggled(&saved.peek(), id);
        saved.set(next);
    };
    rsx! {
        Panel {
            title: "News on your symbols",
            note: ILLUSTRATIVE,
            class: "max-w-md",
            actions: rsx! {
                span { class: "text-muted-foreground text-xs tabular-nums", {unread_words_of(unread)} }
            },
            div { class: "px-4 pb-2",
                Segments {
                    value: filter(),
                    segments: filter_segments(),
                    label: "Stories shown",
                    class: "w-full",
                    on_value_change: move |id: String| filter.set(id),
                }
            }
            div { role: "status",
                AnimatedSize {
                    if let Some(story) = waiting() {
                        div { class: "flex justify-center px-4 py-1",
                            Button {
                                variant: ButtonVariant::Outline,
                                size: ButtonSize::Sm,
                                onclick: move |_| {
                                    waiting.set(None);
                                    filter.set("all".to_string());
                                    stories.write().insert(0, story);
                                },
                                ArrowUpIcon { class: "size-3.5" }
                                "Show 1 new story"
                            }
                        }
                    }
                }
            }
            if shown.is_empty() {
                div { class: EMPTY,
                    span { class: "keycap-3d text-muted-foreground flex size-9 items-center justify-center rounded-lg",
                        InboxIcon { class: "size-4" }
                    }
                    p { class: "text-[13px] font-medium", "Nothing saved yet" }
                    Button {
                        variant: ButtonVariant::Outline,
                        size: ButtonSize::Sm,
                        onclick: move |_| filter.set("all".to_string()),
                        "Back to all stories"
                    }
                }
            } else {
                ul { class: "flex flex-col pb-2",
                    for story in shown {
                        StoryRow {
                            key: "{story.id}",
                            story,
                            is_open: open() == Some(story.id),
                            is_read: read.read().contains(&story.id),
                            is_saved: saved.read().contains(&story.id),
                            on_open: open_story,
                            on_save: save_story,
                        }
                    }
                }
            }
        }
    }
}

/// The parts this component shares with others of its category.
pub mod parts;
