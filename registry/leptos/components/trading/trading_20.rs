use leptos::ev;
use leptos::prelude::*;
use ndekoui_leptos::cn;
use ndekoui_leptos::effect::start_timeout;
use ndekoui_leptos::icons::{ArrowUpIcon, BookmarkIcon, InboxIcon};

use super::parts::panel::{ILLUSTRATIVE, Panel};
use crate::components::ui::animated_size::{AnimatedSize, AnimatedSizeAs};
use crate::components::ui::badge::{Badge, BadgeVariant};
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::segments::{Segment, Segments};
use crate::components::ui::sparkline::TrendText;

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
    #[prop(into)] is_open: Signal<bool>,
    #[prop(into)] is_read: Signal<bool>,
    #[prop(into)] is_saved: Signal<bool>,
    on_open: Callback<u32>,
    on_save: Callback<u32>,
) -> impl IntoView {
    let press = move |_: ev::MouseEvent| on_open.run(story.id);
    let save = move |_: ev::MouseEvent| on_save.run(story.id);
    let bookmark_class = Signal::derive(move || bookmark_class_of(is_saved.get()).to_string());
    view! {
        <li class=STORY>
            <button
                type="button"
                aria-expanded=move || is_open.get().to_string()
                class=STORY_BUTTON
                on:click=press
            >
                <span class="text-muted-foreground flex flex-wrap items-center gap-x-2 gap-y-1 text-xs">
                    <Badge variant=BadgeVariant::Outline>{story.symbol}</Badge>
                    <span>{story.source}</span>
                    <span>{story.age}</span>
                </span>
                <span class=move || headline_class_of(is_read.get())>
                    <Show when=move || !is_read.get()>
                        <span class="sr-only">"Unread. "</span>
                    </Show>
                    {story.headline}
                </span>
                <AnimatedSize r#as=AnimatedSizeAs::Span>
                    <Show when=move || is_open.get()>
                        <span class="text-muted-foreground block pb-1 text-[13px] text-pretty">
                            {story.summary}
                        </span>
                    </Show>
                </AnimatedSize>
                <span class="text-muted-foreground flex items-center gap-1.5 text-xs">
                    <TrendText value=story.since class="text-xs" />
                    "since this story"
                </span>
            </button>
            <Button
                variant=ButtonVariant::Ghost
                size=ButtonSize::IconSm
                class="mt-2 shrink-0"
                on_click=save
                attr:aria-pressed=move || is_saved.get().to_string()
                attr:aria-label=move || save_label_of(is_saved.get(), &story)
            >
                <BookmarkIcon class=bookmark_class />
            </Button>
        </li>
    }
}

#[component]
pub fn Trading20() -> impl IntoView {
    let stories = RwSignal::new(STORIES.to_vec());
    let waiting = RwSignal::new(None::<Story>);
    let filter = RwSignal::new("all".to_string());
    let read = RwSignal::new(vec![1_u32, 2]);
    let saved = RwSignal::new(vec![3_u32]);
    let open = RwSignal::new(None::<u32>);
    Effect::new(move |_| {
        let timer = start_timeout(move || waiting.set(Some(LATE_STORY)), ARRIVAL_MS);
        on_cleanup(move || timer.clear());
    });
    let shown = Memo::new(move |_| {
        let stories = stories.get();
        let saved = saved.get();
        filter.with(|filter| shown_stories_of(&stories, &saved, filter))
    });
    let unread = move || {
        let stories = stories.get();
        read.with(|read| unread_count_of(&stories, read))
    };
    let open_story = Callback::new(move |id: u32| {
        let is_same = open.get_untracked() == Some(id);
        if is_same {
            open.set(None);
            return;
        }
        open.set(Some(id));
        let is_new = read.with_untracked(|read| !read.contains(&id));
        if is_new {
            read.update(|read| read.push(id));
        }
    });
    let save_story = Callback::new(move |id: u32| {
        let next = saved.with_untracked(|saved| toggled(saved, id));
        saved.set(next);
    });
    let show_waiting = move |_: ev::MouseEvent| {
        let Some(story) = waiting.get_untracked() else {
            return;
        };
        waiting.set(None);
        filter.set("all".to_string());
        stories.update(|stories| stories.insert(0, story));
    };
    let show_all = move |_: ev::MouseEvent| filter.set("all".to_string());
    let has_stories = move || shown.with(|shown| !shown.is_empty());
    let story_row = move |story: Story| {
        let is_open = Signal::derive(move || open.get() == Some(story.id));
        let is_read = Signal::derive(move || read.with(|read| read.contains(&story.id)));
        let is_saved = Signal::derive(move || saved.with(|saved| saved.contains(&story.id)));
        view! {
            <StoryRow
                story=story
                is_open=is_open
                is_read=is_read
                is_saved=is_saved
                on_open=open_story
                on_save=save_story
            />
        }
    };
    let empty = move || {
        view! {
            <div class=EMPTY>
                <span class="keycap-3d text-muted-foreground flex size-9 items-center justify-center rounded-lg">
                    <InboxIcon class="size-4" />
                </span>
                <p class="text-[13px] font-medium">"Nothing saved yet"</p>
                <Button variant=ButtonVariant::Outline size=ButtonSize::Sm on_click=show_all>
                    "Back to all stories"
                </Button>
            </div>
        }
    };
    view! {
        <Panel
            title="News on your symbols"
            note=ILLUSTRATIVE
            class="max-w-md"
            actions=move || {
                view! {
                    <span class="text-muted-foreground text-xs tabular-nums">
                        {move || unread_words_of(unread())}
                    </span>
                }
            }
        >
            <div class="px-4 pb-2">
                <Segments
                    value=filter
                    segments=filter_segments()
                    label="Stories shown"
                    class="w-full"
                    on_value_change=move |id: String| filter.set(id)
                />
            </div>
            <div role="status">
                <AnimatedSize>
                    <Show when=move || waiting.get().is_some()>
                        <div class="flex justify-center px-4 py-1">
                            <Button
                                variant=ButtonVariant::Outline
                                size=ButtonSize::Sm
                                on_click=show_waiting
                            >
                                <ArrowUpIcon class="size-3.5" />
                                "Show 1 new story"
                            </Button>
                        </div>
                    </Show>
                </AnimatedSize>
            </div>
            <Show when=has_stories fallback=empty>
                <ul class="flex flex-col pb-2">
                    <For each=move || shown.get() key=|story| story.id children=story_row />
                </ul>
            </Show>
        </Panel>
    }
}
