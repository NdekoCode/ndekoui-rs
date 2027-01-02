use gpui::{FocusHandle, Role};
use ndekoui_gpui::effect::start_timeout;
use ndekoui_gpui::icons::{CircleDashedIcon, ClockIcon, HashIcon, PlusIcon, UserIcon};
use ndekoui_gpui::motion::{PresenceMode, PresenceRow, use_presence_list, use_row_presence};
use ndekoui_gpui::page::{ScrollBehavior, ScrollLogicalPosition, ScrollToOptions};
use ndekoui_gpui::prelude::*;
use ndekoui_gpui::{html, page};

use crate::components::core::motion_number::MotionNumber;
use crate::components::ui::animated_size::AnimatedSize;
use crate::components::ui::tabs::{Tabs, TabsList, TabsListVariant, TabsTab};

use super::data::{ChangeKind, FeedItem, FeedKind};
use super::detail_model::{
    DayGroup, FeedCounts, FeedFilter, day_groups_of, feed_counts_of, feed_filter_of, person_of,
    time_of,
};
use super::motion_parts::height_presence_of;
use super::task_glyphs::PersonAvatar;

const ENTER_MS: u64 = 200;

fn thread_look() -> Look {
    Look::new().relative().before(|look| {
        look.absolute()
            .top_4()
            .bottom_4()
            .left_3()
            .hairline_l()
            .border_dashed()
            .border_color(theme().foreground.opacity(0.15))
    })
}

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

fn change_glyph_of(kind: ChangeKind) -> AnyElement {
    match kind {
        ChangeKind::Created => PlusIcon::new().into_any_element(),
        ChangeKind::Status => CircleDashedIcon::new().into_any_element(),
        ChangeKind::Assignee => UserIcon::new().into_any_element(),
        ChangeKind::Estimate => ClockIcon::new().into_any_element(),
        ChangeKind::Label => HashIcon::new().into_any_element(),
    }
}

fn scroll_behavior_of(should_reduce_motion: bool) -> ScrollBehavior {
    if should_reduce_motion {
        return ScrollBehavior::Instant;
    }
    ScrollBehavior::Smooth
}

fn reveal(entry: FocusHandle, behavior: ScrollBehavior) {
    let options = ScrollToOptions {
        behavior,
        vertical: ScrollLogicalPosition::Nearest,
        horizontal: ScrollLogicalPosition::Nearest,
    };
    spawn(async move {
        let _ = page::reveal_node(&entry, options);
    });
}

fn is_fresh_of(fresh_item_id: &Option<String>, item_id: &str) -> bool {
    fresh_item_id.as_deref() == Some(item_id)
}

struct CommentEntry {
    key: Key,
    item: FeedItem,
}

component!(CommentEntry);

impl CommentEntry {
    #[track_caller]
    pub fn new(item: FeedItem) -> Self {
        Self {
            key: Key::here(),
            item,
        }
    }
}

impl RenderOnce for CommentEntry {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { item, .. } = self;

        let author = person_of(item.author_id);
        let time = time_of(&item.at);
        div()
            .look(Look::new().flex().gap_3())
            .child(
                PersonAvatar::new(author).look(Look::new().relative().size_6().text_size(px(10.0))),
            )
            .child(
                div()
                    .look(Look::new().min_w_0().flex_1().pt_0p5())
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .flex()
                                    .items_baseline()
                                    .gap_2()
                                    .text_size(px(13.0)),
                            )
                            .child(
                                div()
                                    .look(Look::new().font_weight(FontWeight::MEDIUM))
                                    .child(author.name),
                            )
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .text_color(theme().muted_foreground)
                                            .text_xs()
                                            .line_height(rems(1.0))
                                            .tabular(),
                                    )
                                    .child(time),
                            ),
                    )
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .mt_1()
                                    .text_size(px(13.0))
                                    .line_height(relative(1.625))
                                    .whitespace_normal(),
                            )
                            .child(item.text.clone()),
                    ),
            )
    }
}

struct ChangeEntry {
    key: Key,
    item: FeedItem,
    kind: ChangeKind,
}

component!(ChangeEntry);

impl ChangeEntry {
    #[track_caller]
    pub fn new(item: FeedItem, kind: ChangeKind) -> Self {
        Self {
            key: Key::here(),
            item,
            kind,
        }
    }
}

impl RenderOnce for ChangeEntry {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { item, kind, .. } = self;

        let author = person_of(item.author_id);
        let time = time_of(&item.at);
        div()
            .look(Look::new().flex().items_center().gap_3())
            .child(
                div()
                    .look(
                        Look::new()
                            .keycap_3d()
                            .text_color(theme().muted_foreground)
                            .relative()
                            .flex()
                            .size_6()
                            .flex_shrink_0()
                            .items_center()
                            .justify_center()
                            .rounded_full()
                            .svg_look(|look| look.size_3()),
                    )
                    .child(change_glyph_of(kind)),
            )
            .child(
                html::inline()
                    .look(
                        Look::new()
                            .text_color(theme().muted_foreground)
                            .min_w_0()
                            .text_size(px(13.0)),
                    )
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .text_color(theme().foreground)
                                    .font_weight(FontWeight::MEDIUM),
                            )
                            .child(author.name),
                    )
                    .child(format!(" {}", item.text))
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .ml_2()
                                    .text_xs()
                                    .line_height(rems(1.0))
                                    .tabular(),
                            )
                            .child(time),
                    ),
            )
    }
}

fn entry_of(item: FeedItem) -> AnyElement {
    match item.kind {
        FeedKind::Comment => CommentEntry::new(item).into_any_element(),
        FeedKind::Change(kind) => ChangeEntry::new(item, kind).into_any_element(),
    }
}

struct FeedEntry {
    key: Key,
    item: FeedItem,
    presence: PresenceRow,
    fresh_item_id: Option<String>,
}

component!(FeedEntry);

impl FeedEntry {
    #[track_caller]
    pub fn new(item: FeedItem, presence: PresenceRow) -> Self {
        Self {
            key: Key::here(),
            item,
            presence,
            fresh_item_id: None,
        }
    }

    pub fn fresh_item_id(mut self, fresh_item_id: impl Into<String>) -> Self {
        self.fresh_item_id = Some(fresh_item_id.into());
        self
    }
}

impl RenderOnce for FeedEntry {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            item,
            presence,
            fresh_item_id,
            ..
        } = self;

        let should_reduce_motion = use_prefers_reduced_motion(window, cx);
        let motion = height_presence_of(should_reduce_motion());
        let presence = use_row_presence(window, cx, presence, motion);
        let is_fresh = is_fresh_of(&fresh_item_id, &item.id);
        let handle_mounted = move |event: FocusHandle| {
            if !is_fresh {
                return;
            }
            let behavior = scroll_behavior_of(should_reduce_motion());
            let entry = event;
            start_timeout(move || reveal(entry, behavior), ENTER_MS);
        };
        div()
            .look(cn([Look::new().overflow_hidden(), presence.look()]))
            .child(
                html::tag()
                    .look(Look::new().py_1p5())
                    .on_mounted(handle_mounted)
                    .child(entry_of(item)),
            )
            .carried(presence)
    }
}

fn feed_item_key_of(item: &FeedItem) -> String {
    item.id.clone()
}

fn day_key_of(group: &DayGroup) -> String {
    group.day.clone()
}

struct DayGroupBlock {
    key: Key,
    group: DayGroup,
    presence: PresenceRow,
    fresh_item_id: Option<String>,
}

component!(DayGroupBlock);

impl DayGroupBlock {
    #[track_caller]
    pub fn new(group: DayGroup, presence: PresenceRow) -> Self {
        Self {
            key: Key::here(),
            group,
            presence,
            fresh_item_id: None,
        }
    }

    pub fn fresh_item_id(mut self, fresh_item_id: impl Into<String>) -> Self {
        self.fresh_item_id = Some(fresh_item_id.into());
        self
    }
}

impl RenderOnce for DayGroupBlock {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            group,
            presence,
            fresh_item_id,
            ..
        } = self;

        let should_reduce_motion = use_prefers_reduced_motion(window, cx);
        let motion = height_presence_of(should_reduce_motion());
        let presence = use_row_presence(window, cx, presence, motion);
        let list = use_presence_list(
            window,
            cx,
            &group.items,
            feed_item_key_of,
            PresenceMode::Sync,
        );
        let rows = list.rows();
        div()
            .look(cn([Look::new().overflow_hidden(), presence.look()]))
            .child(
                div()
                    .look(
                        Look::new()
                            .text_color(theme().muted_foreground)
                            .pt_3()
                            .pb_1()
                            .text_xs()
                            .line_height(rems(1.0))
                            .font_weight(FontWeight::MEDIUM),
                    )
                    .child(group.label.clone()),
            )
            .child(
                div()
                    .look(thread_look())
                    .role(Role::List)
                    .children(rows.into_iter().map(|row| {
                        FeedEntry::new(row.item, row.presence)
                            .key(row.key.clone())
                            .when_some(fresh_item_id.clone(), |parent, fresh_item_id| {
                                parent.fresh_item_id(fresh_item_id)
                            })
                    })),
            )
            .carried(presence)
    }
}

struct FeedPane {
    key: Key,
    filter: FeedFilter,
    items: Vec<FeedItem>,
    fresh_item_id: Option<String>,
}

component!(FeedPane);

impl FeedPane {
    #[track_caller]
    pub fn new(filter: FeedFilter, items: Vec<FeedItem>) -> Self {
        Self {
            key: Key::here(),
            filter,
            items,
            fresh_item_id: None,
        }
    }

    pub fn fresh_item_id(mut self, fresh_item_id: impl Into<String>) -> Self {
        self.fresh_item_id = Some(fresh_item_id.into());
        self
    }
}

impl RenderOnce for FeedPane {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            filter,
            items,
            fresh_item_id,
            ..
        } = self;

        let groups = day_groups_of(&items, filter);
        let is_empty = groups.is_empty();
        let list = use_presence_list(window, cx, &groups, day_key_of, PresenceMode::Sync);
        let rows = list.rows();
        div()
            .when(is_empty, |parent| {
                parent.child(
                    div()
                        .look(
                            Look::new()
                                .text_color(theme().muted_foreground)
                                .py_4()
                                .text_size(px(13.0)),
                        )
                        .child(empty_line_of(filter)),
                )
            })
            .children(rows.into_iter().map(|row| {
                DayGroupBlock::new(row.item, row.presence)
                    .key(row.key.clone())
                    .when_some(fresh_item_id.clone(), |parent, fresh_item_id| {
                        parent.fresh_item_id(fresh_item_id)
                    })
            }))
    }
}

fn count_value_of(counts: FeedCounts, filter: FeedFilter) -> f64 {
    let count = counts.of(filter);
    count as f64
}

pub struct TaskFeed {
    key: Key,
    items: Vec<FeedItem>,
    filter: FeedFilter,
    on_filter_change: EventHandler<FeedFilter>,
    fresh_item_id: Option<String>,
    children: Vec<AnyElement>,
}

component!(TaskFeed);

#[allow(dead_code)]
impl TaskFeed {
    #[track_caller]
    pub fn new(items: Vec<FeedItem>, filter: FeedFilter) -> Self {
        Self {
            key: Key::here(),
            items,
            filter,
            on_filter_change: Callback::new(|_| {}),
            fresh_item_id: None,
            children: Vec::new(),
        }
    }

    pub fn on_filter_change(mut self, on_filter_change: impl Fn(FeedFilter) + 'static) -> Self {
        self.on_filter_change = Callback::new(on_filter_change);
        self
    }

    pub fn fresh_item_id(mut self, fresh_item_id: impl Into<String>) -> Self {
        self.fresh_item_id = Some(fresh_item_id.into());
        self
    }
}

impl ParentElement for TaskFeed {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

impl RenderOnce for TaskFeed {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self {
            items,
            filter,
            on_filter_change,
            fresh_item_id,
            children,
            ..
        } = self;

        let counts = feed_counts_of(&items);
        let change = move |value: String| {
            let picked = feed_filter_of(&value);
            if let Some(picked) = picked {
                on_filter_change.call(picked);
            }
        };
        div()
            .look(Look::new())
            .role(Role::Region)
            .aria_label("Activity")
            .child(
                div()
                    .look(
                        Look::new()
                            .flex()
                            .flex_wrap()
                            .items_center()
                            .justify_between()
                            .gap_2(),
                    )
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .text_size(px(13.0))
                                    .font_weight(FontWeight::MEDIUM),
                            )
                            .child("Activity"),
                    )
                    .child(
                        Tabs::new()
                            .value(filter.value())
                            .on_value_change(change)
                            .child(
                                TabsList::new()
                                    .variant(TabsListVariant::Segmented)
                                    .aria_label("What the activity shows")
                                    .children(FILTERS.into_iter().map(|option| {
                                        TabsTab::new()
                                            .key(option.id.value())
                                            .value(option.id.value())
                                            .child(option.label)
                                            .child(
                                                MotionNumber::new()
                                                    .look(
                                                        Look::new()
                                                            .text_color(theme().muted_foreground)
                                                            .text_xs()
                                                            .line_height(rems(1.0)),
                                                    )
                                                    .value(count_value_of(counts, option.id)),
                                            )
                                    })),
                            ),
                    ),
            )
            .child(
                AnimatedSize::new()
                    .look(Look::new().mt_1())
                    .children([filter].into_iter().map(|current| {
                        FeedPane::new(current, items.clone())
                            .key(current.value())
                            .when_some(fresh_item_id.clone(), |parent, fresh_item_id| {
                                parent.fresh_item_id(fresh_item_id)
                            })
                    })),
            )
            .children(children)
    }
}
