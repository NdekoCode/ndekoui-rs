use leptos::html;
use leptos::prelude::*;
use leptos::web_sys::{
    HtmlDivElement, ScrollBehavior, ScrollIntoViewOptions, ScrollLogicalPosition,
};
use ndekoui_leptos::effect::start_timeout;
use ndekoui_leptos::icons::{CircleDashedIcon, ClockIcon, HashIcon, PlusIcon, UserIcon};
use ndekoui_leptos::motion::{PresenceMode, PresenceRow, use_presence_list, use_row_presence};
use ndekoui_leptos::use_prefers_reduced_motion;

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

fn change_glyph_of(kind: ChangeKind) -> AnyView {
    match kind {
        ChangeKind::Created => view! { <PlusIcon /> }.into_any(),
        ChangeKind::Status => view! { <CircleDashedIcon /> }.into_any(),
        ChangeKind::Assignee => view! { <UserIcon /> }.into_any(),
        ChangeKind::Estimate => view! { <ClockIcon /> }.into_any(),
        ChangeKind::Label => view! { <HashIcon /> }.into_any(),
        ChangeKind::Priority => {
            view! { <PriorityGlyph priority=PriorityId::High class="text-muted-foreground" /> }
                .into_any()
        }
    }
}

fn scroll_behavior_of(should_reduce_motion: bool) -> ScrollBehavior {
    if should_reduce_motion {
        return ScrollBehavior::Auto;
    }
    ScrollBehavior::Smooth
}

/// Scrolls the entry into view, as little as it takes.
fn reveal(entry: &HtmlDivElement, behavior: ScrollBehavior) {
    let options = ScrollIntoViewOptions::new();
    options.set_block(ScrollLogicalPosition::Nearest);
    options.set_behavior(behavior);
    entry.scroll_into_view_with_scroll_into_view_options(&options);
}

fn is_fresh_of(fresh_item_id: &Option<String>, item_id: &str) -> bool {
    fresh_item_id.as_deref() == Some(item_id)
}

/// A comment: its author's face, name, time and words.
#[component]
fn CommentEntry(item: FeedItem) -> impl IntoView {
    let author = person_of(item.author_id);
    let time = time_of(&item.at);
    view! {
        <div class="flex gap-3">
            <PersonAvatar person=author class="relative size-6 text-[10px]" />
            <div class="min-w-0 flex-1 pt-0.5">
                <p class="flex items-baseline gap-2 text-[13px]">
                    <span class="font-medium">{author.name}</span>
                    <time datetime=item.at class="text-muted-foreground text-xs tabular-nums">
                        {time}
                    </time>
                </p>
                <p class="mt-1 text-[13px] leading-relaxed whitespace-pre-line">{item.text}</p>
            </div>
        </div>
    }
}

/// A change: a small glyph, who made it, what it did and when.
#[component]
fn ChangeEntry(item: FeedItem, kind: ChangeKind) -> impl IntoView {
    let author = person_of(item.author_id);
    let time = time_of(&item.at);
    view! {
        <div class="flex items-center gap-3">
            <span class="keycap-3d text-muted-foreground relative flex size-6 shrink-0 items-center justify-center rounded-full [&_svg]:size-3">
                {change_glyph_of(kind)}
            </span>
            <p class="text-muted-foreground min-w-0 text-[13px]">
                <span class="text-foreground font-medium">{author.name}</span>
                " "
                {item.text}
                <time datetime=item.at class="ms-2 text-xs tabular-nums">
                    {time}
                </time>
            </p>
        </div>
    }
}

fn entry_of(item: FeedItem) -> AnyView {
    match item.kind {
        FeedKind::Comment => view! { <CommentEntry item=item /> }.into_any(),
        FeedKind::Change(kind) => view! { <ChangeEntry item=item kind=kind /> }.into_any(),
    }
}

/// One entry of a day, opening as it arrives; a comment just posted
/// scrolls into view once open.
#[component]
fn FeedEntry(
    item: FeedItem,
    presence: PresenceRow,
    fresh_item_id: Signal<Option<String>>,
) -> impl IntoView {
    let should_reduce_motion = use_prefers_reduced_motion();
    let motion = Signal::derive(move || height_presence_of(should_reduce_motion.get()));
    let presence = use_row_presence(presence, motion);
    let entry_ref = NodeRef::<html::Div>::new();
    let is_fresh = fresh_item_id.with_untracked(|fresh| is_fresh_of(fresh, &item.id));
    // Effects run after mount, once the entry is in the page.
    Effect::new(move |_| {
        let Some(entry) = entry_ref.get() else {
            return;
        };
        if !is_fresh {
            return;
        }
        let behavior = scroll_behavior_of(should_reduce_motion.get_untracked());
        let timeout = start_timeout(move || reveal(&entry, behavior), ENTER_MS);
        on_cleanup(move || timeout.clear());
    });
    view! {
        <li class="overflow-hidden" style=move || presence.style() node_ref=presence.node()>
            <div class="py-1.5" node_ref=entry_ref>
                {entry_of(item)}
            </div>
        </li>
    }
}

fn feed_item_key_of(item: &FeedItem) -> String {
    item.id.clone()
}

fn day_key_of(group: &DayGroup) -> String {
    group.day.clone()
}

fn items_of_day(groups: &[DayGroup], day: &str) -> Option<Vec<FeedItem>> {
    let mut candidates = groups.iter();
    let found = candidates.find(|group| group.day == day);
    found.map(|group| group.items.clone())
}

/// The day's items as the feed has them now, or as they last were while
/// the day leaves.
fn kept_items_of(
    found: Option<Vec<FeedItem>>,
    previous: Option<&Vec<FeedItem>>,
    first: &[FeedItem],
) -> Vec<FeedItem> {
    if let Some(items) = found {
        return items;
    }
    if let Some(items) = previous {
        return items.clone();
    }
    first.to_vec()
}

/// A day of the feed, under its label, with the dashed thread its entries
/// hang from.
#[component]
fn DayGroupBlock(
    first: DayGroup,
    groups: Signal<Vec<DayGroup>>,
    presence: PresenceRow,
    fresh_item_id: Signal<Option<String>>,
) -> impl IntoView {
    let should_reduce_motion = use_prefers_reduced_motion();
    let motion = Signal::derive(move || height_presence_of(should_reduce_motion.get()));
    let presence = use_row_presence(presence, motion);
    let DayGroup {
        day,
        label,
        items: first_items,
    } = first;
    let group_items = Memo::new(move |previous: Option<&Vec<FeedItem>>| {
        let found = groups.with(|all| items_of_day(all, &day));
        kept_items_of(found, previous, &first_items)
    });
    let rows = use_presence_list(group_items, feed_item_key_of, PresenceMode::Sync);
    view! {
        <div class="overflow-hidden" style=move || presence.style() node_ref=presence.node()>
            <p class="text-muted-foreground pt-3 pb-1 text-xs font-medium">{label}</p>
            <ul class=THREAD>
                <For each=move || rows.rows() key=|row| row.key.clone() let:row>
                    <FeedEntry item=row.item presence=row.presence fresh_item_id=fresh_item_id />
                </For>
            </ul>
        </div>
    }
}

/// The feed under one filter. It is drawn anew when the filter changes, so
/// its days start at rest, as React's keyed pane.
#[component]
fn FeedPane(
    filter: FeedFilter,
    items: Signal<Vec<FeedItem>>,
    fresh_item_id: Signal<Option<String>>,
) -> impl IntoView {
    let groups = Memo::new(move |_| items.with(|all| day_groups_of(all, filter)));
    let groups_signal = Signal::from(groups);
    let is_empty = move || groups.with(|all| all.is_empty());
    let rows = use_presence_list(groups, day_key_of, PresenceMode::Sync);
    view! {
        <div>
            <Show when=is_empty>
                <p class="text-muted-foreground py-4 text-[13px]">{empty_line_of(filter)}</p>
            </Show>
            <For each=move || rows.rows() key=|row| row.key.clone() let:row>
                <DayGroupBlock
                    first=row.item
                    groups=groups_signal
                    presence=row.presence
                    fresh_item_id=fresh_item_id
                />
            </For>
        </div>
    }
}

fn filter_tab_of(option: FilterOption, counts: Signal<FeedCounts>) -> impl IntoView + use<> {
    let count = Signal::derive(move || {
        let current = counts.get();
        let count = current.of(option.id);
        count as f64
    });
    view! {
        <TabsTab value=option.id.value()>
            {option.label}
            <MotionNumber value=count class="text-muted-foreground text-xs" />
        </TabsTab>
    }
}

/// The task's activity: comments and changes by day, filtered by a
/// segmented switch whose counts roll.
#[component]
pub fn TaskFeed(
    #[prop(into)] items: Signal<Vec<FeedItem>>,
    #[prop(into)] filter: Signal<FeedFilter>,
    on_filter_change: Callback<FeedFilter>,
    #[prop(into)] fresh_item_id: Signal<Option<String>>,
) -> impl IntoView {
    let counts = Signal::derive(move || items.with(|all| feed_counts_of(all)));
    let value = Signal::derive(move || filter.get().value().to_string());
    let change = move |value: String| {
        let picked = feed_filter_of(&value);
        if let Some(picked) = picked {
            on_filter_change.run(picked);
        }
    };
    let tabs = move || {
        let options = FILTERS.into_iter();
        let tabs = options.map(move |option| filter_tab_of(option, counts));
        tabs.collect_view()
    };
    let pane = move || {
        let current = filter.get();
        view! { <FeedPane filter=current items=items fresh_item_id=fresh_item_id /> }
    };
    view! {
        <section aria-label="Activity">
            <div class="flex flex-wrap items-center justify-between gap-2">
                <h3 class="text-[13px] font-medium">"Activity"</h3>
                <Tabs value=value on_value_change=change>
                    <TabsList
                        variant=TabsListVariant::Segmented
                        attr:aria-label="What the activity shows"
                    >
                        {tabs}
                    </TabsList>
                </Tabs>
            </div>
            <AnimatedSize class="mt-1">{pane}</AnimatedSize>
        </section>
    }
}
