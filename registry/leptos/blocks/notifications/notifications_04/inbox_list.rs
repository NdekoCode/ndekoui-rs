use leptos::ev;
use leptos::prelude::*;
use leptos::wasm_bindgen::JsCast;
use leptos::web_sys::{Element, HtmlElement, NodeList};
use ndekoui_leptos::icons::{ArchiveIcon, CheckCheckIcon, InboxIcon};
use ndekoui_leptos::motion::{
    PresenceMode, PresenceRow, Transition, TravelGroup, use_presence_list, use_row_presence,
    use_travel, use_travel_group,
};
use ndekoui_leptos::{cn, use_id, use_prefers_reduced_motion};

use crate::components::lib::motion_presets::spring_of;
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant, button_variants};
use crate::components::ui::tabs::{Tabs, TabsList, TabsListVariant, TabsTab};
use crate::components::ui::tooltip::{Tooltip, TooltipContent, TooltipTrigger};

use super::data::{DAY_ORDER, DayGroup, InboxFilter, InboxItem, NotificationKind, day_label_of};
use super::glyphs::{IssueTypeGem, SenderAvatar};
use super::motion_parts::{UnreadDot, row_collapse_of};

const ROW_SELECTOR: &str = "[data-inbox-row]";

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

fn step_of(key: &str) -> i64 {
    if key == "ArrowDown" {
        return 1;
    }
    if key == "ArrowUp" {
        return -1;
    }
    0
}

/// The place of the focused row among `rows`, or -1 when none has the focus.
fn index_of_active(rows: &NodeList, active: Option<Element>) -> i64 {
    let Some(active) = active else {
        return -1;
    };
    for index in 0..rows.length() {
        let Some(row) = rows.item(index) else {
            continue;
        };
        if row.is_same_node(Some(&active)) {
            return i64::from(index);
        }
    }
    -1
}

/// The row `step` away from `current`, held between the first and the last.
fn next_index_of(current: i64, step: i64, count: u32) -> u32 {
    let target = current + step;
    let last_index = i64::from(count) - 1;
    let clamped = target.max(0);
    let next = clamped.min(last_index);
    u32::try_from(next).unwrap_or(0)
}

/// Up and down move between rows, like a mail list; Tab still walks every
/// control.
fn move_row_focus(event: ev::KeyboardEvent) {
    let key = event.key();
    let step = step_of(&key);
    if step == 0 {
        return;
    }
    let Some(target) = event.current_target() else {
        return;
    };
    let Ok(list) = target.dyn_into::<Element>() else {
        return;
    };
    let Ok(rows) = list.query_selector_all(ROW_SELECTOR) else {
        return;
    };
    let count = rows.length();
    if count == 0 {
        return;
    }
    event.prevent_default();
    let active = document().active_element();
    let current = index_of_active(&rows, active);
    let next = next_index_of(current, step, count);
    let Some(row) = rows.item(next) else {
        return;
    };
    let Ok(row) = row.dyn_into::<HtmlElement>() else {
        return;
    };
    let _ = row.focus();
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

/// The items of `day`, or the ones it last had once it has none, so a day
/// that leaves keeps its rows while it closes.
fn kept_day_items_of(
    items: &[InboxItem],
    day: DayGroup,
    previous: Option<&Vec<InboxItem>>,
) -> Vec<InboxItem> {
    let current = items_of_day(items, day);
    if !current.is_empty() {
        return current;
    }
    let Some(previous) = previous else {
        return current;
    };
    previous.clone()
}

fn unread_of(items: &[InboxItem], item_id: &str) -> Option<bool> {
    let item = items.iter().find(|item| item.id == item_id)?;
    Some(item.is_unread)
}

/// The read state of a row, or the last one it had once its notification
/// has left the list, so a row that closes keeps its look.
fn kept_unread_of(found: Option<bool>, previous: Option<&bool>) -> bool {
    if let Some(is_unread) = found {
        return is_unread;
    }
    let Some(is_unread) = previous else {
        return false;
    };
    *is_unread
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

fn filter_tab_of(
    option: &'static FilterOption,
    unread_count: Signal<usize>,
) -> impl IntoView + use<> {
    let filter = option.filter;
    let label = move || tab_label_of(filter, unread_count.get());
    let badge = move || {
        let count = unread_count.get();
        let shows_count = shows_count_of(filter, count);
        shows_count.then(|| {
            view! {
                <span aria-hidden="true" class=COUNT_BADGE>
                    {count}
                </span>
            }
        })
    };
    view! {
        <TabsTab value=value_of(filter) attr:aria-label=label>
            {option.label}
            {badge}
        </TabsTab>
    }
}

/// The tint behind the selected row, travelling to the next one as a
/// `layoutId` does.
#[component]
fn Indicator(travel: TravelGroup, transition: Signal<Transition>) -> impl IntoView {
    let mark = use_travel(travel, transition);
    view! {
        <span
            aria-hidden="true"
            node_ref=mark.node()
            class="bg-foreground/[0.05] absolute inset-0 rounded-lg"
        ></span>
    }
}

/// One notification: the sender, the task and what happened, opening on a
/// press, with an archive action that shows on hover or focus. It folds
/// open as it arrives and closed as it is archived.
#[component]
fn InboxRow(
    item: InboxItem,
    presence: PresenceRow,
    #[prop(into)] items: Signal<Vec<InboxItem>>,
    selected_id: Signal<Option<&'static str>>,
    travel: TravelGroup,
    on_select: Callback<&'static str>,
    on_archive: Callback<&'static str>,
) -> impl IntoView {
    let should_reduce_motion = use_prefers_reduced_motion();
    let motion = Signal::derive(move || row_collapse_of(should_reduce_motion.get()));
    let travel_transition = Signal::derive(move || spring_of(should_reduce_motion.get()));
    let presence = use_row_presence(presence, motion);
    let item_id = item.id;
    let is_unread = Memo::new(move |previous: Option<&bool>| {
        let found = items.with(|all| unread_of(all, item_id));
        kept_unread_of(found, previous)
    });
    let is_selected = Memo::new(move |_| selected_id.get() == Some(item_id));
    let is_current = move || is_selected.get().to_string();
    let title_class = move || {
        let tone = title_tone_of(is_unread.get());
        cn(&[TITLE, tone])
    };
    let sender_line = sender_line_of(&item);
    let unread_note = move || is_unread.get().then_some(", unread");
    let archive_label = format!("Archive {}", item.task.key);
    let select = move |_: ev::MouseEvent| on_select.run(item_id);
    let archive = move |_: ev::MouseEvent| on_archive.run(item_id);
    view! {
        <li class="overflow-hidden" style=move || presence.style() node_ref=presence.node()>
            <div class="group/row relative flex items-start gap-3 rounded-lg py-2.5 ps-4 pe-2.5">
                <Show when=move || is_selected.get()>
                    <Indicator travel=travel transition=travel_transition />
                </Show>
                <UnreadDot is_unread=is_unread class="absolute start-1.5 top-[1.15rem]" />
                <SenderAvatar person=item.sender kind=item.kind />
                <button
                    type="button"
                    data-inbox-row=""
                    aria-current=is_current
                    on:click=select
                    class="focus-visible:after:ring-ring/25 min-w-0 flex-1 cursor-pointer text-left outline-none after:absolute after:inset-0 after:rounded-lg focus-visible:after:ring-[3px]"
                >
                    <span class="flex min-w-0 items-center gap-1.5">
                        <IssueTypeGem issue_type=item.task.issue_type />
                        <span class="text-muted-foreground shrink-0 text-xs tabular-nums">
                            {item.task.key}
                        </span>
                        <span class=title_class>{item.task.title}</span>
                    </span>
                    <span class="text-muted-foreground mt-0.5 block truncate text-xs">
                        {sender_line}
                    </span>
                    <span class="sr-only">", " {item.time} {unread_note}</span>
                </button>
                <span class="relative flex h-5 shrink-0 items-center">
                    <span
                        aria-hidden="true"
                        class="text-muted-foreground text-xs tabular-nums transition-opacity duration-150 group-focus-within/row:opacity-0 group-hover/row:opacity-0 pointer-coarse:hidden"
                    >
                        {item.time}
                    </span>
                    <span class="absolute end-0 flex opacity-0 transition-opacity duration-150 group-focus-within/row:opacity-100 group-hover/row:opacity-100 pointer-coarse:static pointer-coarse:opacity-100">
                        <Tooltip>
                            <TooltipTrigger
                                attr:aria-label=archive_label
                                plain=true
                                on_click=archive
                                class=ROW_ACTION
                            >
                                <ArchiveIcon class="size-3.5" />
                            </TooltipTrigger>
                            <TooltipContent>"Archive"</TooltipContent>
                        </Tooltip>
                    </span>
                </span>
            </div>
        </li>
    }
}

/// The notifications of one day under its name and count. It folds open as
/// its first notification arrives and closed as its last one leaves.
#[component]
fn DaySection(
    day: DayGroup,
    presence: PresenceRow,
    items: Signal<Vec<InboxItem>>,
    selected_id: Signal<Option<&'static str>>,
    travel: TravelGroup,
    on_select: Callback<&'static str>,
    on_archive: Callback<&'static str>,
) -> impl IntoView {
    let should_reduce_motion = use_prefers_reduced_motion();
    let motion = Signal::derive(move || row_collapse_of(should_reduce_motion.get()));
    let presence = use_row_presence(presence, motion);
    let heading_id = use_id();
    let labelled_by = heading_id.clone();
    let day_items = Memo::new(move |previous: Option<&Vec<InboxItem>>| {
        items.with(|all| kept_day_items_of(all, day, previous))
    });
    let count = move || day_items.with(Vec::len);
    let list = use_presence_list(day_items, |item: &InboxItem| item.id, PresenceMode::Sync);
    view! {
        <section
            aria-labelledby=labelled_by
            class="overflow-hidden"
            style=move || presence.style()
            node_ref=presence.node()
        >
            <h3
                id=heading_id
                class="text-muted-foreground flex items-center gap-1.5 px-3 pt-3 pb-1 text-xs"
            >
                {day_label_of(day)}
                <span class="text-muted-foreground/75 tabular-nums">{count}</span>
            </h3>
            <ul>
                <For each=move || list.rows() key=|row| row.key let:row>
                    <InboxRow
                        item=row.item
                        presence=row.presence
                        items=day_items
                        selected_id=selected_id
                        travel=travel
                        on_select=on_select
                        on_archive=on_archive
                    />
                </For>
            </ul>
        </section>
    }
}

/// What the list says once a filter leaves nothing to show, with a way
/// back to every notification on a filtered view.
#[component]
fn EmptyInbox(
    filter: InboxFilter,
    presence: PresenceRow,
    on_show_all: Callback<ev::MouseEvent>,
) -> impl IntoView {
    let should_reduce_motion = use_prefers_reduced_motion();
    let motion = Signal::derive(move || row_collapse_of(should_reduce_motion.get()));
    let presence = use_row_presence(presence, motion);
    let copy = empty_copy_of(filter);
    let is_filtered = filter != InboxFilter::All;
    let show_all = is_filtered.then(|| {
        view! {
            <Button
                size=ButtonSize::Sm
                variant=ButtonVariant::Outline
                on_click=on_show_all
                class="mt-4"
            >
                "Show all notifications"
            </Button>
        }
    });
    view! {
        <div class="overflow-hidden" style=move || presence.style() node_ref=presence.node()>
            <div class="flex flex-col items-center px-6 py-12 text-center">
                <span class="keycap-3d text-muted-foreground flex size-9 items-center justify-center rounded-lg">
                    <InboxIcon />
                </span>
                <p class="mt-3 text-sm font-medium">{copy.title}</p>
                <p class="text-muted-foreground mt-1 max-w-64 text-[13px] text-balance">
                    {copy.text}
                </p>
                {show_all}
            </div>
        </div>
    }
}

/// The inbox: filter tabs, a way to read everything at once, and the
/// notifications grouped by day, walked with the arrow keys.
#[component]
pub fn InboxList(
    #[prop(into)] items: Signal<Vec<InboxItem>>,
    #[prop(into)] filter: Signal<InboxFilter>,
    #[prop(into)] unread_count: Signal<usize>,
    #[prop(into)] selected_id: Signal<Option<&'static str>>,
    on_filter_change: Callback<InboxFilter>,
    on_select: Callback<&'static str>,
    on_archive: Callback<&'static str>,
    on_mark_all_read: Callback<()>,
) -> impl IntoView {
    let travel = use_travel_group();
    let has_none_unread = Signal::derive(move || unread_count.get() == 0);
    let is_empty = Memo::new(move |_| items.with(Vec::is_empty));
    let days = Memo::new(move |_| items.with(|all| days_of(all)));
    let empty_filters = Memo::new(move |_| empty_filters_of(is_empty.get(), filter.get()));
    let day_list = use_presence_list(days, |day: &DayGroup| *day, PresenceMode::Sync);
    let empty_list = use_presence_list(
        empty_filters,
        |filter: &InboxFilter| *filter,
        PresenceMode::Sync,
    );
    let tab_value = Signal::derive(move || value_of(filter.get()).to_string());
    let change_filter = move |value: String| {
        let Some(next) = filter_of(&value) else {
            return;
        };
        on_filter_change.run(next);
    };
    let show_all = Callback::new(move |_: ev::MouseEvent| on_filter_change.run(InboxFilter::All));
    let mark_all_read = move |_: ev::MouseEvent| on_mark_all_read.run(());
    let look = button_variants(ButtonVariant::Ghost, ButtonSize::IconSm);
    let trigger_class = cn(&[look.as_str(), "text-muted-foreground"]);
    // Drawn inside the tabs, whose state each tab reads.
    let tabs = move || {
        let tab_views = FILTERS
            .iter()
            .map(|option| filter_tab_of(option, unread_count));
        tab_views.collect_view()
    };
    view! {
        <div class="flex h-full min-h-0 flex-col">
            <div class="flex items-center justify-between gap-2 px-3 pt-3 pb-1">
                <Tabs value=tab_value on_value_change=change_filter>
                    <TabsList
                        variant=TabsListVariant::Segmented
                        attr:aria-label="Filter notifications"
                    >
                        {tabs}
                    </TabsList>
                </Tabs>
                <Tooltip>
                    <TooltipTrigger
                        class=trigger_class
                        button_disabled=has_none_unread
                        on_click=mark_all_read
                        attr:aria-label="Mark all as read"
                    >
                        <CheckCheckIcon />
                    </TooltipTrigger>
                    <TooltipContent>"Mark all as read"</TooltipContent>
                </Tooltip>
            </div>
            <div on:keydown=move_row_focus class="min-h-0 flex-1 overflow-y-auto px-2 pb-2">
                <For each=move || day_list.rows() key=|row| row.key let:row>
                    <DaySection
                        day=row.item
                        presence=row.presence
                        items=items
                        selected_id=selected_id
                        travel=travel
                        on_select=on_select
                        on_archive=on_archive
                    />
                </For>
                <For each=move || empty_list.rows() key=|row| row.key let:row>
                    <EmptyInbox filter=row.item presence=row.presence on_show_all=show_all />
                </For>
            </div>
        </div>
    }
}
