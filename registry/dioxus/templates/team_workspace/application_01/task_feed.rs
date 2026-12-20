use std::rc::Rc;

use dioxus::html::{ScrollBehavior, ScrollLogicalPosition, ScrollToOptions};
use dioxus::prelude::*;
use ndekoui_dioxus::effect::start_timeout;
use ndekoui_dioxus::icons::{CircleDashedIcon, ClockIcon, HashIcon, PlusIcon, UserIcon};
use ndekoui_dioxus::motion::{PresenceMode, PresenceRow, use_presence_list, use_row_presence};
use ndekoui_dioxus::use_prefers_reduced_motion;

use crate::components::core::motion_number::MotionNumber;
use crate::components::ui::animated_size::AnimatedSize;
use crate::components::ui::tabs::{Tabs, TabsList, TabsListVariant, TabsTab};

use super::data::{ChangeKind, FeedItem, FeedKind, PriorityId};
use super::detail_model::{
    DayGroup, FeedCounts, FeedFilter, day_groups_of, feed_counts_of, feed_filter_of, time_of,
};
use super::motion_parts::height_presence_of;
use super::task_glyphs::{PersonAvatar, PriorityGlyph};
use super::task_model::person_of;

/// How long a new entry takes to open, after which it scrolls into view.
const ENTER_MS: u64 = 200;

const THREAD: &str = "relative before:absolute before:inset-y-4 before:start-3 before:hairline-l before:border-dashed before:border-foreground/15";

/// A tab of the feed, with its name.
#[derive(Clone, Copy)]
struct FilterOption {
    id: FeedFilter,
    label: &'static str,
}

const FILTERS: [FilterOption; 3] = [
    FilterOption {
        id: FeedFilter::All,
        label: "All",
    },
    FilterOption {
        id: FeedFilter::Comments,
        label: "Comments",
    },
    FilterOption {
        id: FeedFilter::History,
        label: "History",
    },
];

fn empty_line_of(filter: FeedFilter) -> &'static str {
    match filter {
        FeedFilter::All => "Nothing has happened on this task yet",
        FeedFilter::Comments => "No comments yet, write the first one below",
        FeedFilter::History => "No changes recorded yet",
    }
}

fn change_glyph_of(kind: ChangeKind) -> Element {
    match kind {
        ChangeKind::Created => rsx! {
            PlusIcon {}
        },
        ChangeKind::Status => rsx! {
            CircleDashedIcon {}
        },
        ChangeKind::Assignee => rsx! {
            UserIcon {}
        },
        ChangeKind::Estimate => rsx! {
            ClockIcon {}
        },
        ChangeKind::Label => rsx! {
            HashIcon {}
        },
        ChangeKind::Priority => rsx! {
            PriorityGlyph { priority: PriorityId::High, class: "text-muted-foreground" }
        },
    }
}

fn scroll_behavior_of(should_reduce_motion: bool) -> ScrollBehavior {
    if should_reduce_motion {
        return ScrollBehavior::Instant;
    }
    ScrollBehavior::Smooth
}

/// Scrolls the entry into view, as little as it takes.
fn reveal(entry: Rc<MountedData>, behavior: ScrollBehavior) {
    let options = ScrollToOptions {
        behavior,
        vertical: ScrollLogicalPosition::Nearest,
        horizontal: ScrollLogicalPosition::Nearest,
    };
    spawn(async move {
        let _ = entry.scroll_to_with_options(options).await;
    });
}

fn is_fresh_of(fresh_item_id: &Option<String>, item_id: &str) -> bool {
    fresh_item_id.as_deref() == Some(item_id)
}

/// A comment: its author's face, name, time and words.
#[component]
fn CommentEntry(item: FeedItem) -> Element {
    let author = person_of(item.author_id);
    let time = time_of(&item.at);
    rsx! {
        div { class: "flex gap-3",
            PersonAvatar { person: author, class: "relative size-6 text-[10px]" }
            div { class: "min-w-0 flex-1 pt-0.5",
                p { class: "flex items-baseline gap-2 text-[13px]",
                    span { class: "font-medium", "{author.name}" }
                    time {
                        datetime: "{item.at}",
                        class: "text-muted-foreground text-xs tabular-nums",
                        "{time}"
                    }
                }
                p { class: "mt-1 text-[13px] leading-relaxed whitespace-pre-line",
                    "{item.text}"
                }
            }
        }
    }
}

/// A change: a small glyph, who made it, what it did and when.
#[component]
fn ChangeEntry(item: FeedItem, kind: ChangeKind) -> Element {
    let author = person_of(item.author_id);
    let time = time_of(&item.at);
    rsx! {
        div { class: "flex items-center gap-3",
            span { class: "keycap-3d text-muted-foreground relative flex size-6 shrink-0 items-center justify-center rounded-full [&_svg]:size-3",
                {change_glyph_of(kind)}
            }
            p { class: "text-muted-foreground min-w-0 text-[13px]",
                span { class: "text-foreground font-medium", "{author.name}" }
                " "
                "{item.text}"
                time { datetime: "{item.at}", class: "ms-2 text-xs tabular-nums", "{time}" }
            }
        }
    }
}

fn entry_of(item: FeedItem) -> Element {
    match item.kind {
        FeedKind::Comment => rsx! {
            CommentEntry { item }
        },
        FeedKind::Change(kind) => rsx! {
            ChangeEntry { item, kind }
        },
    }
}

/// One entry of a day, opening as it arrives; a comment just posted
/// scrolls into view once open.
#[component]
fn FeedEntry(item: FeedItem, presence: PresenceRow, fresh_item_id: Option<String>) -> Element {
    let should_reduce_motion = use_prefers_reduced_motion();
    let motion = height_presence_of(should_reduce_motion());
    let presence = use_row_presence(presence, motion);
    let is_fresh = is_fresh_of(&fresh_item_id, &item.id);
    let handle_mounted = move |event: MountedEvent| {
        if !is_fresh {
            return;
        }
        let behavior = scroll_behavior_of(should_reduce_motion());
        let entry = event.data();
        start_timeout(move || reveal(entry, behavior), ENTER_MS);
    };
    rsx! {
        li {
            class: "overflow-hidden",
            style: presence.style(),
            "data-ndekoui-presence": presence.mark(),
            onmounted: move |event| presence.on_mounted(event),
            div { class: "py-1.5", onmounted: handle_mounted, {entry_of(item)} }
        }
    }
}

fn feed_item_key_of(item: &FeedItem) -> String {
    item.id.clone()
}

fn day_key_of(group: &DayGroup) -> String {
    group.day.clone()
}

/// A day of the feed, under its label, with the dashed thread its entries
/// hang from.
#[component]
fn DayGroupBlock(group: DayGroup, presence: PresenceRow, fresh_item_id: Option<String>) -> Element {
    let should_reduce_motion = use_prefers_reduced_motion();
    let motion = height_presence_of(should_reduce_motion());
    let presence = use_row_presence(presence, motion);
    let list = use_presence_list(&group.items, feed_item_key_of, PresenceMode::Sync);
    let rows = list.rows();
    rsx! {
        div {
            class: "overflow-hidden",
            style: presence.style(),
            "data-ndekoui-presence": presence.mark(),
            onmounted: move |event| presence.on_mounted(event),
            p { class: "text-muted-foreground pt-3 pb-1 text-xs font-medium", "{group.label}" }
            ul { class: THREAD,
                for row in rows {
                    FeedEntry {
                        key: "{row.key}",
                        item: row.item,
                        presence: row.presence,
                        fresh_item_id: fresh_item_id.clone(),
                    }
                }
            }
        }
    }
}

/// The feed under one filter. It is drawn anew when the filter changes, so
/// its days start at rest, as React's keyed pane.
#[component]
fn FeedPane(filter: FeedFilter, items: Vec<FeedItem>, fresh_item_id: Option<String>) -> Element {
    let groups = day_groups_of(&items, filter);
    let is_empty = groups.is_empty();
    let list = use_presence_list(&groups, day_key_of, PresenceMode::Sync);
    let rows = list.rows();
    rsx! {
        div {
            if is_empty {
                p { class: "text-muted-foreground py-4 text-[13px]", "{empty_line_of(filter)}" }
            }
            for row in rows {
                DayGroupBlock {
                    key: "{row.key}",
                    group: row.item,
                    presence: row.presence,
                    fresh_item_id: fresh_item_id.clone(),
                }
            }
        }
    }
}

fn count_value_of(counts: FeedCounts, filter: FeedFilter) -> f64 {
    let count = counts.of(filter);
    count as f64
}

/// The task's activity: comments and changes by day, filtered by a
/// segmented switch whose counts roll.
#[component]
pub fn TaskFeed(
    items: Vec<FeedItem>,
    filter: FeedFilter,
    on_filter_change: EventHandler<FeedFilter>,
    fresh_item_id: Option<String>,
) -> Element {
    let counts = feed_counts_of(&items);
    let change = move |value: String| {
        let picked = feed_filter_of(&value);
        if let Some(picked) = picked {
            on_filter_change.call(picked);
        }
    };
    rsx! {
        section { aria_label: "Activity",
            div { class: "flex flex-wrap items-center justify-between gap-2",
                h3 { class: "text-[13px] font-medium", "Activity" }
                Tabs { value: filter.value(), on_value_change: change,
                    TabsList {
                        variant: TabsListVariant::Segmented,
                        aria_label: "What the activity shows",
                        for option in FILTERS {
                            TabsTab {
                                key: "{option.id.value()}",
                                value: option.id.value(),
                                "{option.label}"
                                MotionNumber {
                                    value: count_value_of(counts, option.id),
                                    class: "text-muted-foreground text-xs",
                                }
                            }
                        }
                    }
                }
            }
            AnimatedSize { class: "mt-1",
                for current in [filter] {
                    FeedPane {
                        key: "{current.value()}",
                        filter: current,
                        items: items.clone(),
                        fresh_item_id: fresh_item_id.clone(),
                    }
                }
            }
        }
    }
}
