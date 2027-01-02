use gpui::{KeyDownEvent, Role};
use ndekoui_gpui::control::prevent_default;
use ndekoui_gpui::html::WebKey;
use ndekoui_gpui::icons::{ArchiveIcon, CheckCheckIcon, InboxIcon};
use ndekoui_gpui::motion::{
    PresenceMode, PresenceRow, Transition, TravelGroup, use_presence_list, use_row_presence,
    use_travel, use_travel_group,
};
use ndekoui_gpui::prelude::*;
use ndekoui_gpui::{html, page};

use crate::components::lib::motion_presets::spring_of;
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant, button_variants};
use crate::components::ui::tabs::{Tabs, TabsList, TabsListVariant, TabsTab};
use crate::components::ui::tooltip::{Tooltip, TooltipContent, TooltipTrigger};

use super::data::{DAY_ORDER, DayGroup, InboxFilter, InboxItem, NotificationKind, day_label_of};
use super::glyphs::{IssueTypeGem, SenderAvatar};
use super::motion_parts::{UnreadDot, row_collapse_of};

fn row_action_look() -> Look {
    Look::new()
        .relative()
        .z(10)
        .flex()
        .size_6()
        .cursor_pointer()
        .items_center()
        .justify_center()
        .rounded(theme().radius_md)
        .text_color(theme().muted_foreground)
        .transition(Moves::COLORS, 150, Curve::Default)
        .hover(|look| {
            look.bg(theme().foreground.opacity(0.05))
                .text_color(theme().foreground)
        })
        .focus_visible(|look| look.ring(px(3.0), theme().ring.opacity(0.25)))
}

fn title_look() -> Look {
    Look::new()
        .truncate()
        .text_size(px(13.0))
        .font_weight(FontWeight::MEDIUM)
        .transition(Moves::COLORS, 200, Curve::Default)
}

fn count_badge_look() -> Look {
    Look::new()
        .bg(theme().foreground.opacity(0.07))
        .text_color(theme().muted_foreground)
        .flex()
        .h_4()
        .min_w_4()
        .items_center()
        .justify_center()
        .rounded(px(5.0))
        .px_1()
        .text_size(px(11.0))
        .tabular()
}

#[derive(Clone)]
struct FilterOption {
    filter: InboxFilter,
    label: &'static str,
}

const FILTERS: &[FilterOption] = &[
    FilterOption {
        filter: InboxFilter::All,
        label: "All",
    },
    FilterOption {
        filter: InboxFilter::Unread,
        label: "Unread",
    },
    FilterOption {
        filter: InboxFilter::Mentions,
        label: "Mentions",
    },
];

#[derive(Clone)]
struct EmptyCopy {
    title: &'static str,
    text: &'static str,
}

fn empty_copy_of(filter: InboxFilter) -> EmptyCopy {
    match filter {
        InboxFilter::All => EmptyCopy {
            title: "Your inbox is empty",
            text: "Mentions, assignments and changes on your tasks arrive here",
        },
        InboxFilter::Unread => EmptyCopy {
            title: "You are all caught up",
            text: "Everything in your inbox has been read",
        },
        InboxFilter::Mentions => EmptyCopy {
            title: "No mentions",
            text: "When someone writes your name, it shows up here",
        },
    }
}

fn value_of(filter: InboxFilter) -> &'static str {
    match filter {
        InboxFilter::All => "all",
        InboxFilter::Unread => "unread",
        InboxFilter::Mentions => "mentions",
    }
}

fn filter_of(value: &str) -> Option<InboxFilter> {
    let option = FILTERS
        .iter()
        .find(|option| value_of(option.filter) == value)?;
    Some(option.filter)
}

fn step_of(key: &WebKey) -> i64 {
    if *key == WebKey::ArrowDown {
        return 1;
    }
    if *key == WebKey::ArrowUp {
        return -1;
    }
    0
}

#[derive(Clone, PartialEq)]
struct DayBlock {
    day: DayGroup,
    items: Vec<InboxItem>,
}

fn key_of_block(block: &DayBlock) -> DayGroup {
    block.day
}

fn key_of_item(item: &InboxItem) -> &'static str {
    item.id
}

fn key_of_filter(filter: &InboxFilter) -> InboxFilter {
    *filter
}

fn sender_line_of(item: &InboxItem) -> String {
    let name = item.sender.name;
    match item.kind {
        NotificationKind::Mention { .. } => format!("{name} mentioned you"),
        NotificationKind::Comment { .. } => format!("{name} commented"),
        NotificationKind::Assigned { .. } => format!("{name} assigned it to you"),
        NotificationKind::Status { .. } => format!("{name} changed the status"),
    }
}

fn items_of_day(items: &[InboxItem], day: DayGroup) -> Vec<InboxItem> {
    let of_day = items.iter().filter(|item| item.day == day);
    of_day.copied().collect()
}

fn days_of(items: &[InboxItem]) -> Vec<DayGroup> {
    let mut days = Vec::new();
    for day in DAY_ORDER {
        let has_items = items.iter().any(|item| item.day == day);
        if has_items {
            days.push(day);
        }
    }
    days
}

fn day_blocks_of(items: &[InboxItem]) -> Vec<DayBlock> {
    let days = days_of(items);
    let mut blocks = Vec::new();
    for day in days {
        let day_items = items_of_day(items, day);
        blocks.push(DayBlock {
            day,
            items: day_items,
        });
    }
    blocks
}

fn title_tone_of(is_unread: bool) -> Look {
    if is_unread {
        return Look::new();
    }
    Look::new().text_color(theme().muted_foreground)
}

fn empty_filters_of(is_empty: bool, filter: InboxFilter) -> Vec<InboxFilter> {
    if !is_empty {
        return Vec::new();
    }
    vec![filter]
}

fn tab_label_of(filter: InboxFilter, unread_count: usize) -> Option<String> {
    if filter != InboxFilter::Unread {
        return None;
    }
    if unread_count == 0 {
        return Some("Unread".to_string());
    }
    Some(format!("Unread, {unread_count}"))
}

fn shows_count_of(filter: InboxFilter, unread_count: usize) -> bool {
    let is_unread_tab = filter == InboxFilter::Unread;
    let has_unread = unread_count > 0;
    is_unread_tab && has_unread
}

struct Indicator {
    key: Key,
    travel: TravelGroup,
    transition: Transition,
}

component!(Indicator);

impl Indicator {
    #[track_caller]
    pub fn new(travel: TravelGroup, transition: Transition) -> Self {
        Self {
            key: Key::here(),
            travel,
            transition,
        }
    }
}

impl RenderOnce for Indicator {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            travel, transition, ..
        } = self;

        let mark = use_travel(window, cx, travel, transition);
        div()
            .look(
                Look::new()
                    .bg(theme().foreground.opacity(0.05))
                    .absolute()
                    .inset_0()
                    .rounded(theme().radius_lg),
            )
            .data("aria-hidden", true)
            .carried(mark)
    }
}

struct InboxRow {
    key: Key,
    item: InboxItem,
    presence: PresenceRow,
    is_selected: bool,
    travel: TravelGroup,
    on_select: EventHandler<&'static str>,
    on_archive: EventHandler<&'static str>,
}

component!(InboxRow);

impl InboxRow {
    #[track_caller]
    pub fn new(item: InboxItem, presence: PresenceRow, travel: TravelGroup) -> Self {
        Self {
            key: Key::here(),
            item,
            presence,
            is_selected: false,
            travel,
            on_select: Callback::new(|_| {}),
            on_archive: Callback::new(|_| {}),
        }
    }

    pub fn is_selected(mut self, is_selected: bool) -> Self {
        self.is_selected = is_selected;
        self
    }

    pub fn on_select(mut self, on_select: impl Fn(&'static str) + 'static) -> Self {
        self.on_select = Callback::new(on_select);
        self
    }

    pub fn on_archive(mut self, on_archive: impl Fn(&'static str) + 'static) -> Self {
        self.on_archive = Callback::new(on_archive);
        self
    }
}

impl RenderOnce for InboxRow {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            item,
            presence,
            is_selected,
            travel,
            on_select,
            on_archive,
            ..
        } = self;

        let should_reduce_motion = use_prefers_reduced_motion(window, cx);
        let motion = row_collapse_of(should_reduce_motion());
        let travel_transition = spring_of(should_reduce_motion());
        let presence = use_row_presence(window, cx, presence, motion);
        let item_id = item.id;
        let title_tone = title_tone_of(item.is_unread);
        let own_title_look = cn([title_look(), title_tone]);
        let sender_line = sender_line_of(&item);
        let archive_label = format!("Archive {}", item.task.key);
        div()
            .look(cn([Look::new().overflow_hidden(), presence.look()]))
            .child(
                div()
                    .look(
                        Look::new()
                            .group("row")
                            .relative()
                            .flex()
                            .items_start()
                            .gap_3()
                            .rounded(theme().radius_lg)
                            .py_2p5()
                            .pl_4()
                            .pr_2p5(),
                    )
                    .when(is_selected, |parent| {
                        parent.child(Indicator::new(travel, travel_transition))
                    })
                    .child(
                        UnreadDot::new()
                            .look(Look::new().absolute().left_1p5().top(rems(1.15)))
                            .is_unread(item.is_unread),
                    )
                    .child(SenderAvatar::new(item.sender, item.kind))
                    .child(
                        html::button()
                            .look(
                                Look::new()
                                    .flex()
                                    .flex_col()
                                    .min_w_0()
                                    .flex_1()
                                    .cursor_pointer()
                                    .text_left()
                                    .after(|look| {
                                        look.absolute().inset_0().rounded(theme().radius_lg)
                                    })
                                    .focus_visible(|look| {
                                        look.after(|look| {
                                            look.ring(px(3.0), theme().ring.opacity(0.25))
                                        })
                                    }),
                            )
                            .data("inbox-row", true)
                            .when(is_selected, |parent| parent.aria_current(true))
                            .on_click({
                                let item_id = item_id;
                                move |_| on_select.call(item_id)
                            })
                            .child(
                                div()
                                    .look(Look::new().flex().min_w_0().items_center().gap_1p5())
                                    .child(IssueTypeGem::new(item.task.issue_type))
                                    .child(
                                        div()
                                            .look(
                                                Look::new()
                                                    .text_color(theme().muted_foreground)
                                                    .flex_shrink_0()
                                                    .text_xs()
                                                    .line_height(rems(1.0))
                                                    .tabular(),
                                            )
                                            .child(item.task.key),
                                    )
                                    .child(div().look(own_title_look).child(item.task.title)),
                            )
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .text_color(theme().muted_foreground)
                                            .mt_0p5()
                                            .block()
                                            .truncate()
                                            .text_xs()
                                            .line_height(rems(1.0)),
                                    )
                                    .child(sender_line),
                            )
                            .child(
                                div()
                                    .look(Look::new().sr_only())
                                    .child(format!(", {}", item.time))
                                    .when(item.is_unread, |parent| parent.child(", unread")),
                            ),
                    )
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .relative()
                                    .flex()
                                    .h_5()
                                    .flex_shrink_0()
                                    .items_center(),
                            )
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .text_color(theme().muted_foreground)
                                            .text_xs()
                                            .line_height(rems(1.0))
                                            .tabular()
                                            .transition(Moves::OPACITY, 150, Curve::Default)
                                            .group_focus_within("row", |look| look.opacity(0.0))
                                            .group_hover("row", |look| look.opacity(0.0)),
                                    )
                                    .data("aria-hidden", true)
                                    .child(item.time),
                            )
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .absolute()
                                            .right_0()
                                            .flex()
                                            .opacity(0.0)
                                            .transition(Moves::OPACITY, 150, Curve::Default)
                                            .group_focus_within("row", |look| look.opacity(1.0))
                                            .group_hover("row", |look| look.opacity(1.0)),
                                    )
                                    .child(
                                        Tooltip::new()
                                            .child(
                                                TooltipTrigger::new()
                                                    .look(row_action_look())
                                                    .plain(true)
                                                    .aria_label(archive_label)
                                                    .on_click(move |_| on_archive.call(item_id))
                                                    .child(
                                                        ArchiveIcon::new()
                                                            .look(Look::new().size_3p5()),
                                                    ),
                                            )
                                            .child(TooltipContent::new().child("Archive")),
                                    ),
                            ),
                    ),
            )
            .carried(presence)
    }
}

struct DaySection {
    key: Key,
    day: DayGroup,
    items: Vec<InboxItem>,
    presence: PresenceRow,
    selected_id: Option<&'static str>,
    travel: TravelGroup,
    on_select: EventHandler<&'static str>,
    on_archive: EventHandler<&'static str>,
}

component!(DaySection);

impl DaySection {
    #[track_caller]
    pub fn new(
        day: DayGroup,
        items: Vec<InboxItem>,
        presence: PresenceRow,
        travel: TravelGroup,
    ) -> Self {
        Self {
            key: Key::here(),
            day,
            items,
            presence,
            selected_id: None,
            travel,
            on_select: Callback::new(|_| {}),
            on_archive: Callback::new(|_| {}),
        }
    }

    pub fn selected_id(mut self, selected_id: &'static str) -> Self {
        self.selected_id = Some(selected_id);
        self
    }

    pub fn on_select(mut self, on_select: impl Fn(&'static str) + 'static) -> Self {
        self.on_select = Callback::new(on_select);
        self
    }

    pub fn on_archive(mut self, on_archive: impl Fn(&'static str) + 'static) -> Self {
        self.on_archive = Callback::new(on_archive);
        self
    }
}

impl RenderOnce for DaySection {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            day,
            items,
            presence,
            selected_id,
            travel,
            on_select,
            on_archive,
            ..
        } = self;

        let should_reduce_motion = use_prefers_reduced_motion(window, cx);
        let motion = row_collapse_of(should_reduce_motion());
        let presence = use_row_presence(window, cx, presence, motion);
        let count = items.len();
        let list = use_presence_list(window, cx, &items, key_of_item, PresenceMode::Sync);
        let rows = list.rows();
        div()
            .look(cn([Look::new().overflow_hidden(), presence.look()]))
            .child(
                div()
                    .look(
                        Look::new()
                            .text_color(theme().muted_foreground)
                            .flex()
                            .items_center()
                            .gap_1p5()
                            .px_3()
                            .pt_3()
                            .pb_1()
                            .text_xs()
                            .line_height(rems(1.0)),
                    )
                    .child(day_label_of(day))
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .text_color(theme().muted_foreground.opacity(0.75))
                                    .tabular(),
                            )
                            .child(count.to_string()),
                    ),
            )
            .child(
                div()
                    .look(Look::new())
                    .role(Role::List)
                    .children(rows.into_iter().map(|row| {
                        InboxRow::new(row.item, row.presence, travel)
                            .key(row.key)
                            .is_selected(selected_id == Some(row.key))
                            .on_select({
                                let on_select = on_select.clone();
                                move |event| on_select.call(event)
                            })
                            .on_archive({
                                let on_archive = on_archive.clone();
                                move |event| on_archive.call(event)
                            })
                    })),
            )
            .carried(presence)
    }
}

struct EmptyInbox {
    key: Key,
    filter: InboxFilter,
    presence: PresenceRow,
    on_show_all: EventHandler<()>,
}

component!(EmptyInbox);

impl EmptyInbox {
    #[track_caller]
    pub fn new(filter: InboxFilter, presence: PresenceRow) -> Self {
        Self {
            key: Key::here(),
            filter,
            presence,
            on_show_all: Callback::new(|_| {}),
        }
    }

    pub fn on_show_all(mut self, on_show_all: impl Fn(()) + 'static) -> Self {
        self.on_show_all = Callback::new(on_show_all);
        self
    }
}

impl RenderOnce for EmptyInbox {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            filter,
            presence,
            on_show_all,
            ..
        } = self;

        let should_reduce_motion = use_prefers_reduced_motion(window, cx);
        let motion = row_collapse_of(should_reduce_motion());
        let presence = use_row_presence(window, cx, presence, motion);
        let copy = empty_copy_of(filter);
        let is_filtered = filter != InboxFilter::All;
        div()
            .look(cn([Look::new().overflow_hidden(), presence.look()]))
            .child(
                div()
                    .look(
                        Look::new()
                            .flex()
                            .flex_col()
                            .items_center()
                            .px_6()
                            .py_12()
                            .text_center(),
                    )
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .keycap_3d()
                                    .text_color(theme().muted_foreground)
                                    .flex()
                                    .size_9()
                                    .items_center()
                                    .justify_center()
                                    .rounded(theme().radius_lg),
                            )
                            .child(InboxIcon::new()),
                    )
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .mt_3()
                                    .text_sm()
                                    .line_height(rems(1.25))
                                    .font_weight(FontWeight::MEDIUM),
                            )
                            .child(copy.title),
                    )
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .text_color(theme().muted_foreground)
                                    .mt_1()
                                    .max_w_64()
                                    .text_size(px(13.0))
                                    .balance(),
                            )
                            .child(copy.text),
                    )
                    .when(is_filtered, |parent| {
                        parent.child(
                            Button::new()
                                .look(Look::new().mt_4())
                                .size(ButtonSize::Sm)
                                .variant(ButtonVariant::Outline)
                                .on_click(move |_| on_show_all.call(()))
                                .child("Show all notifications"),
                        )
                    }),
            )
            .carried(presence)
    }
}

pub struct InboxList {
    key: Key,
    items: Vec<InboxItem>,
    filter: InboxFilter,
    unread_count: usize,
    selected_id: Option<&'static str>,
    on_filter_change: EventHandler<InboxFilter>,
    on_select: EventHandler<&'static str>,
    on_archive: EventHandler<&'static str>,
    on_mark_all_read: EventHandler<()>,
}

component!(InboxList);

#[allow(dead_code)]
impl InboxList {
    #[track_caller]
    pub fn new(items: Vec<InboxItem>, filter: InboxFilter) -> Self {
        Self {
            key: Key::here(),
            items,
            filter,
            unread_count: 0,
            selected_id: None,
            on_filter_change: Callback::new(|_| {}),
            on_select: Callback::new(|_| {}),
            on_archive: Callback::new(|_| {}),
            on_mark_all_read: Callback::new(|_| {}),
        }
    }

    pub fn unread_count(mut self, unread_count: usize) -> Self {
        self.unread_count = unread_count;
        self
    }

    pub fn selected_id(mut self, selected_id: &'static str) -> Self {
        self.selected_id = Some(selected_id);
        self
    }

    pub fn on_filter_change(mut self, on_filter_change: impl Fn(InboxFilter) + 'static) -> Self {
        self.on_filter_change = Callback::new(on_filter_change);
        self
    }

    pub fn on_select(mut self, on_select: impl Fn(&'static str) + 'static) -> Self {
        self.on_select = Callback::new(on_select);
        self
    }

    pub fn on_archive(mut self, on_archive: impl Fn(&'static str) + 'static) -> Self {
        self.on_archive = Callback::new(on_archive);
        self
    }

    pub fn on_mark_all_read(mut self, on_mark_all_read: impl Fn(()) + 'static) -> Self {
        self.on_mark_all_read = Callback::new(on_mark_all_read);
        self
    }
}

impl RenderOnce for InboxList {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            items,
            filter,
            unread_count,
            selected_id,
            on_filter_change,
            on_select,
            on_archive,
            on_mark_all_read,
            ..
        } = self;

        let travel = use_travel_group(window, cx);
        let has_unread = unread_count > 0;
        let is_empty = items.is_empty();
        let blocks = day_blocks_of(&items);
        let empty_filters = empty_filters_of(is_empty, filter);
        let day_list = use_presence_list(window, cx, &blocks, key_of_block, PresenceMode::Sync);
        let empty_list = use_presence_list(
            window,
            cx,
            &empty_filters,
            key_of_filter,
            PresenceMode::Sync,
        );
        let day_rows = day_list.rows();
        let empty_rows = empty_list.rows();
        let change_filter = {
            let on_filter_change = on_filter_change.clone();
            move |value: String| {
                let Some(next) = filter_of(&value) else {
                    return;
                };
                on_filter_change.call(next);
            }
        };
        let move_row_focus = move |event: KeyDownEvent| {
            let step = step_of(&html::key_of(&event));
            if step == 0 {
                return;
            }
            if is_empty {
                return;
            }
            prevent_default();
            move_row_focus_script(step);
        };
        let look = button_variants(ButtonVariant::Ghost, ButtonSize::IconSm);
        let trigger_look = cn([look, Look::new().text_color(theme().muted_foreground)]);
        div()
            .look(Look::new().flex().h_full().min_h_0().flex_col())
            .child(
                div()
                    .look(
                        Look::new()
                            .flex()
                            .items_center()
                            .justify_between()
                            .gap_2()
                            .px_3()
                            .pt_3()
                            .pb_1(),
                    )
                    .child(
                        Tabs::new()
                            .value(value_of(filter))
                            .on_value_change(change_filter)
                            .child(
                                TabsList::new()
                                    .variant(TabsListVariant::Segmented)
                                    .aria_label("Filter notifications")
                                    .children(FILTERS.iter().map(|option| {
                                        TabsTab::new()
                                            .key(value_of(option.filter))
                                            .value(value_of(option.filter))
                                            .when_some(
                                                tab_label_of(option.filter, unread_count),
                                                |parent, text| parent.aria_label(text),
                                            )
                                            .child(option.label)
                                            .when(
                                                shows_count_of(option.filter, unread_count),
                                                |parent| {
                                                    parent.child(
                                                        div()
                                                            .look(count_badge_look())
                                                            .data("aria-hidden", true)
                                                            .child(unread_count.to_string()),
                                                    )
                                                },
                                            )
                                    })),
                            ),
                    )
                    .child(
                        Tooltip::new()
                            .child(
                                TooltipTrigger::new()
                                    .look(trigger_look)
                                    .button_disabled(!has_unread)
                                    .on_click(move |_| on_mark_all_read.call(()))
                                    .aria_label("Mark all as read")
                                    .child(CheckCheckIcon::new()),
                            )
                            .child(TooltipContent::new().child("Mark all as read")),
                    ),
            )
            .child(
                html::tag()
                    .look(
                        Look::new()
                            .min_h_0()
                            .flex_1()
                            .overflow_y_scroll()
                            .px_2()
                            .pb_2(),
                    )
                    .on_key_down(move_row_focus)
                    .children(day_rows.into_iter().map(|row| {
                        DaySection::new(row.key, row.item.items, row.presence, travel)
                            .key(day_label_of(row.key))
                            .when_some(selected_id, |parent, selected_id| {
                                parent.selected_id(selected_id)
                            })
                            .on_select({
                                let on_select = on_select.clone();
                                move |event| on_select.call(event)
                            })
                            .on_archive({
                                let on_archive = on_archive.clone();
                                move |event| on_archive.call(event)
                            })
                    }))
                    .children(empty_rows.into_iter().map(|row| {
                        EmptyInbox::new(row.key, row.presence)
                            .key(value_of(row.key))
                            .on_show_all({
                                let on_filter_change = on_filter_change.clone();
                                move |_| on_filter_change.call(InboxFilter::All)
                            })
                    })),
            )
    }
}

pub(super) fn move_row_focus_script(step: i64) {
    page::step_among("[data-inbox-row]", step);
}
