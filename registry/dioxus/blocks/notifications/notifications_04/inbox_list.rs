use dioxus::prelude::*;
use ndekoui_dioxus::icons::{ArchiveIcon, CheckCheckIcon, InboxIcon};
use ndekoui_dioxus::motion::{
    PresenceMode, PresenceRow, Transition, TravelGroup, use_presence_list, use_row_presence,
    use_travel, use_travel_group,
};
use ndekoui_dioxus::{cn, use_id, use_prefers_reduced_motion};

use crate::components::lib::motion_presets::spring_of;
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant, button_variants};
use crate::components::ui::tabs::{Tabs, TabsList, TabsListVariant, TabsTab};
use crate::components::ui::tooltip::{Tooltip, TooltipContent, TooltipTrigger};

use super::data::{DAY_ORDER, DayGroup, InboxFilter, InboxItem, NotificationKind, day_label_of};
use super::glyphs::{IssueTypeGem, SenderAvatar};
use super::motion_parts::{UnreadDot, row_collapse_of};

/// Moves the focus to the row `step` away from the focused one, held
/// between the first and the last row of the inbox.
const MOVE_ROW_FOCUS: &str = r#"
const step = await dioxus.recv();
const active = document.activeElement;
const list = active?.closest("section[aria-label='Notifications']");
if (!list) {
  return;
}
const rows = Array.from(list.querySelectorAll("[data-inbox-row]"));
if (rows.length === 0) {
  return;
}
const current = rows.indexOf(active);
const target = current + step;
const lastIndex = rows.length - 1;
const clamped = Math.max(0, target);
const next = Math.min(lastIndex, clamped);
rows[next].focus();
"#;

const ROW_ACTION: &str = "relative z-10 inline-flex size-6 cursor-pointer items-center justify-center rounded-md text-muted-foreground outline-none transition-colors duration-150 hover:bg-foreground/5 hover:text-foreground focus-visible:ring-[3px] focus-visible:ring-ring/25";

const TITLE: &str = "truncate text-[13px] font-medium transition-colors duration-200";

const COUNT_BADGE: &str = "bg-foreground/[0.07] text-muted-foreground inline-flex h-4 min-w-4 items-center justify-center rounded-[5px] px-1 text-[11px] tabular-nums";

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

/// What the list says when a filter leaves it empty.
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

fn step_of(key: &Key) -> i32 {
    if *key == Key::ArrowDown {
        return 1;
    }
    if *key == Key::ArrowUp {
        return -1;
    }
    0
}

/// The notifications of one day. A day that leaves keeps the rows it last
/// had while it closes.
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

fn title_tone_of(is_unread: bool) -> &'static str {
    if is_unread {
        return "";
    }
    "text-muted-foreground"
}

fn empty_filters_of(is_empty: bool, filter: InboxFilter) -> Vec<InboxFilter> {
    if !is_empty {
        return Vec::new();
    }
    vec![filter]
}

/// Only the Unread tab carries a count, so only it needs a spoken label.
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

/// The tint behind the selected row, travelling to the next one as a
/// `layoutId` does.
#[component]
fn Indicator(travel: TravelGroup, transition: Transition) -> Element {
    let mark = use_travel(travel, transition);
    rsx! {
        span {
            aria_hidden: "true",
            class: "bg-foreground/[0.05] absolute inset-0 rounded-lg",
            "data-ndekoui-travel": mark.mark(),
            onmounted: move |event| mark.on_mounted(event),
        }
    }
}

/// One notification: the sender, the task and what happened, opening on a
/// press, with an archive action that shows on hover or focus. It folds
/// open as it arrives and closed as it is archived.
#[component]
fn InboxRow(
    item: InboxItem,
    presence: PresenceRow,
    is_selected: bool,
    travel: TravelGroup,
    on_select: EventHandler<&'static str>,
    on_archive: EventHandler<&'static str>,
) -> Element {
    let should_reduce_motion = use_prefers_reduced_motion();
    let motion = row_collapse_of(should_reduce_motion());
    let travel_transition = spring_of(should_reduce_motion());
    let presence = use_row_presence(presence, motion);
    let item_id = item.id;
    let title_tone = title_tone_of(item.is_unread);
    let title_class = cn(&[TITLE, title_tone]);
    let sender_line = sender_line_of(&item);
    let archive_label = format!("Archive {}", item.task.key);
    rsx! {
        li {
            class: "overflow-hidden",
            style: presence.style(),
            "data-ndekoui-presence": presence.mark(),
            onmounted: move |event| presence.on_mounted(event),
            div { class: "group/row relative flex items-start gap-3 rounded-lg py-2.5 ps-4 pe-2.5",
                if is_selected {
                    Indicator { travel, transition: travel_transition }
                }
                UnreadDot {
                    is_unread: item.is_unread,
                    class: "absolute start-1.5 top-[1.15rem]",
                }
                SenderAvatar { person: item.sender, kind: item.kind }
                button {
                    r#type: "button",
                    "data-inbox-row": "",
                    aria_current: "{is_selected}",
                    onclick: move |_| on_select.call(item_id),
                    class: "focus-visible:after:ring-ring/25 min-w-0 flex-1 cursor-pointer text-left outline-none after:absolute after:inset-0 after:rounded-lg focus-visible:after:ring-[3px]",
                    span { class: "flex min-w-0 items-center gap-1.5",
                        IssueTypeGem { issue_type: item.task.issue_type }
                        span { class: "text-muted-foreground shrink-0 text-xs tabular-nums",
                            "{item.task.key}"
                        }
                        span { class: title_class, "{item.task.title}" }
                    }
                    span { class: "text-muted-foreground mt-0.5 block truncate text-xs",
                        "{sender_line}"
                    }
                    span { class: "sr-only",
                        ", {item.time}"
                        if item.is_unread {
                            ", unread"
                        }
                    }
                }
                span { class: "relative flex h-5 shrink-0 items-center",
                    span {
                        aria_hidden: "true",
                        class: "text-muted-foreground text-xs tabular-nums transition-opacity duration-150 group-focus-within/row:opacity-0 group-hover/row:opacity-0 pointer-coarse:hidden",
                        "{item.time}"
                    }
                    span { class: "absolute end-0 flex opacity-0 transition-opacity duration-150 group-focus-within/row:opacity-100 group-hover/row:opacity-100 pointer-coarse:static pointer-coarse:opacity-100",
                        Tooltip {
                            TooltipTrigger {
                                plain: true,
                                aria_label: archive_label,
                                onclick: move |_| on_archive.call(item_id),
                                class: ROW_ACTION,
                                ArchiveIcon { class: "size-3.5" }
                            }
                            TooltipContent { "Archive" }
                        }
                    }
                }
            }
        }
    }
}

/// The notifications of one day under its name and count. It folds open as
/// its first notification arrives and closed as its last one leaves.
#[component]
fn DaySection(
    day: DayGroup,
    items: Vec<InboxItem>,
    presence: PresenceRow,
    selected_id: Option<&'static str>,
    travel: TravelGroup,
    on_select: EventHandler<&'static str>,
    on_archive: EventHandler<&'static str>,
) -> Element {
    let should_reduce_motion = use_prefers_reduced_motion();
    let motion = row_collapse_of(should_reduce_motion());
    let presence = use_row_presence(presence, motion);
    let heading_id = use_id();
    let count = items.len();
    let list = use_presence_list(&items, key_of_item, PresenceMode::Sync);
    let rows = list.rows();
    rsx! {
        section {
            aria_labelledby: "{heading_id}",
            class: "overflow-hidden",
            style: presence.style(),
            "data-ndekoui-presence": presence.mark(),
            onmounted: move |event| presence.on_mounted(event),
            h3 {
                id: "{heading_id}",
                class: "text-muted-foreground flex items-center gap-1.5 px-3 pt-3 pb-1 text-xs",
                "{day_label_of(day)}"
                span { class: "text-muted-foreground/75 tabular-nums", "{count}" }
            }
            ul {
                for row in rows {
                    InboxRow {
                        key: "{row.key}",
                        item: row.item,
                        presence: row.presence,
                        is_selected: selected_id == Some(row.key),
                        travel,
                        on_select,
                        on_archive,
                    }
                }
            }
        }
    }
}

/// What the list says once a filter leaves nothing to show, with a way
/// back to every notification on a filtered view.
#[component]
fn EmptyInbox(
    filter: InboxFilter,
    presence: PresenceRow,
    on_show_all: EventHandler<()>,
) -> Element {
    let should_reduce_motion = use_prefers_reduced_motion();
    let motion = row_collapse_of(should_reduce_motion());
    let presence = use_row_presence(presence, motion);
    let copy = empty_copy_of(filter);
    let is_filtered = filter != InboxFilter::All;
    rsx! {
        div {
            class: "overflow-hidden",
            style: presence.style(),
            "data-ndekoui-presence": presence.mark(),
            onmounted: move |event| presence.on_mounted(event),
            div { class: "flex flex-col items-center px-6 py-12 text-center",
                span { class: "keycap-3d text-muted-foreground flex size-9 items-center justify-center rounded-lg",
                    InboxIcon {}
                }
                p { class: "mt-3 text-sm font-medium", "{copy.title}" }
                p { class: "text-muted-foreground mt-1 max-w-64 text-[13px] text-balance",
                    "{copy.text}"
                }
                if is_filtered {
                    Button {
                        size: ButtonSize::Sm,
                        variant: ButtonVariant::Outline,
                        onclick: move |_| on_show_all.call(()),
                        class: "mt-4",
                        "Show all notifications"
                    }
                }
            }
        }
    }
}

/// The inbox: filter tabs, a way to read everything at once, and the
/// notifications grouped by day, walked with the arrow keys.
#[component]
pub fn InboxList(
    items: Vec<InboxItem>,
    filter: InboxFilter,
    unread_count: usize,
    selected_id: Option<&'static str>,
    on_filter_change: EventHandler<InboxFilter>,
    on_select: EventHandler<&'static str>,
    on_archive: EventHandler<&'static str>,
    on_mark_all_read: EventHandler<()>,
) -> Element {
    let travel = use_travel_group();
    let has_unread = unread_count > 0;
    let is_empty = items.is_empty();
    let blocks = day_blocks_of(&items);
    let empty_filters = empty_filters_of(is_empty, filter);
    let day_list = use_presence_list(&blocks, key_of_block, PresenceMode::Sync);
    let empty_list = use_presence_list(&empty_filters, key_of_filter, PresenceMode::Sync);
    let day_rows = day_list.rows();
    let empty_rows = empty_list.rows();
    let change_filter = move |value: String| {
        let Some(next) = filter_of(&value) else {
            return;
        };
        on_filter_change.call(next);
    };
    let move_row_focus = move |event: KeyboardEvent| {
        let step = step_of(&event.key());
        if step == 0 {
            return;
        }
        if is_empty {
            return;
        }
        event.prevent_default();
        let script = document::eval(MOVE_ROW_FOCUS);
        let _ = script.send(step);
    };
    let look = button_variants(ButtonVariant::Ghost, ButtonSize::IconSm);
    let trigger_class = cn(&[look.as_str(), "text-muted-foreground"]);
    rsx! {
        div { class: "flex h-full min-h-0 flex-col",
            div { class: "flex items-center justify-between gap-2 px-3 pt-3 pb-1",
                Tabs {
                    value: "{value_of(filter)}",
                    on_value_change: change_filter,
                    TabsList {
                        variant: TabsListVariant::Segmented,
                        aria_label: "Filter notifications",
                        for option in FILTERS.iter() {
                            TabsTab {
                                key: "{value_of(option.filter)}",
                                value: value_of(option.filter),
                                aria_label: tab_label_of(option.filter, unread_count),
                                "{option.label}"
                                if shows_count_of(option.filter, unread_count) {
                                    span {
                                        aria_hidden: "true",
                                        class: COUNT_BADGE,
                                        "{unread_count}"
                                    }
                                }
                            }
                        }
                    }
                }
                Tooltip {
                    TooltipTrigger {
                        class: trigger_class,
                        button_disabled: !has_unread,
                        onclick: move |_| on_mark_all_read.call(()),
                        aria_label: "Mark all as read",
                        CheckCheckIcon {}
                    }
                    TooltipContent { "Mark all as read" }
                }
            }
            div {
                onkeydown: move_row_focus,
                class: "min-h-0 flex-1 overflow-y-auto px-2 pb-2",
                for row in day_rows {
                    DaySection {
                        key: "{day_label_of(row.key)}",
                        day: row.key,
                        items: row.item.items,
                        presence: row.presence,
                        selected_id,
                        travel,
                        on_select,
                        on_archive,
                    }
                }
                for row in empty_rows {
                    EmptyInbox {
                        key: "{value_of(row.key)}",
                        filter: row.key,
                        presence: row.presence,
                        on_show_all: move |_| on_filter_change.call(InboxFilter::All),
                    }
                }
            }
        }
    }
}
