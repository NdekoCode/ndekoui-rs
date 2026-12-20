pub mod data;
pub mod glyphs;
pub mod inbox_list;
pub mod motion_parts;
pub mod notification_detail;

use dioxus::prelude::*;
use ndekoui_dioxus::icons::{ChevronRightIcon, RotateCcwIcon};
use ndekoui_dioxus::motion::{
    PresenceMode, PresenceMotion, PresenceRow, Target, Transition, use_presence_list,
    use_row_presence,
};
use ndekoui_dioxus::{cn, use_prefers_reduced_motion};

use crate::components::hooks::use_timeouts::use_timeouts;
use crate::components::lib::motion_presets::EASE_OUT_STRONG;
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};

use self::data::{INBOX, InboxFilter, InboxItem, NotificationKind, WORKSPACE_NAME};
use self::inbox_list::InboxList;
use self::notification_detail::NotificationDetail;

const FIRST_ID: &str = INBOX[0].id;

const UNDO_VISIBLE_MS: u64 = 6000;

const LIST_PANE: &str =
    "hairline-r border-border relative min-h-0 w-full flex-col md:flex md:w-[23rem] md:shrink-0";

const DETAIL_PANE: &str = "min-h-0 min-w-0 flex-1 md:block";

const PILL_ARRIVE: Transition = Transition::tween(0.2, EASE_OUT_STRONG);

const PILL_LEAVE: Transition = Transition::tween(0.12, EASE_OUT_STRONG);

const PILL_OFFSET: f64 = 8.0;

const PILL_SHOWN: Target = Target {
    opacity: Some(1.0),
    y: Some(0.0),
    ..Target::NONE
};

const PILL_RISE: PresenceMotion = PresenceMotion {
    initial: Target {
        opacity: Some(0.0),
        y: Some(PILL_OFFSET),
        ..Target::NONE
    },
    animate: PILL_SHOWN,
    exit: Target {
        opacity: Some(0.0),
        y: Some(PILL_OFFSET),
        ..Target::NONE
    },
    transition: PILL_ARRIVE,
    delay: 0.0,
    exit_transition: PILL_LEAVE,
    exit_delay: 0.0,
};

const PILL_FADE: PresenceMotion = PresenceMotion {
    initial: Target {
        opacity: Some(0.0),
        ..Target::NONE
    },
    animate: PILL_SHOWN,
    exit: Target {
        opacity: Some(0.0),
        ..Target::NONE
    },
    transition: PILL_ARRIVE,
    delay: 0.0,
    exit_transition: PILL_LEAVE,
    exit_delay: 0.0,
};

/// A notification archived a moment ago, with the place it held, so Undo
/// puts it back there.
#[derive(Clone, Copy, PartialEq)]
struct Archived {
    item: InboxItem,
    index: usize,
}

/// A reply you wrote under a notification. `number` counts every reply, so
/// each one keeps its row.
#[derive(Clone, PartialEq)]
pub struct Reply {
    pub number: usize,
    pub item_id: &'static str,
    pub text: String,
}

fn set_read(items: &mut [InboxItem], item_id: &str, is_unread: bool) {
    for item in items.iter_mut() {
        if item.id == item_id {
            item.is_unread = is_unread;
        }
    }
}

fn flip_read(items: &mut [InboxItem], item_id: &str) {
    for item in items.iter_mut() {
        if item.id == item_id {
            item.is_unread = !item.is_unread;
        }
    }
}

fn mark_all_read(items: &mut [InboxItem]) {
    for item in items.iter_mut() {
        item.is_unread = false;
    }
}

fn initial_items() -> Vec<InboxItem> {
    let mut items = INBOX.to_vec();
    set_read(&mut items, FIRST_ID, false);
    items
}

/// On the Unread filter the selected notification stays, so reading it
/// does not pull it from under the pointer.
fn is_visible(item: &InboxItem, filter: InboxFilter, selected_id: Option<&str>) -> bool {
    if filter == InboxFilter::Mentions {
        return matches!(item.kind, NotificationKind::Mention { .. });
    }
    if filter == InboxFilter::Unread {
        let is_selected = selected_id == Some(item.id);
        return item.is_unread || is_selected;
    }
    true
}

fn visible_of(
    items: &[InboxItem],
    filter: InboxFilter,
    selected_id: Option<&str>,
) -> Vec<InboxItem> {
    let visible = items
        .iter()
        .filter(|item| is_visible(item, filter, selected_id));
    visible.copied().collect()
}

fn item_of(items: &[InboxItem], selected_id: Option<&str>) -> Option<InboxItem> {
    let selected_id = selected_id?;
    let item = items.iter().find(|item| item.id == selected_id)?;
    Some(*item)
}

fn index_of(items: &[InboxItem], item_id: &str) -> Option<usize> {
    items.iter().position(|item| item.id == item_id)
}

/// The notification to select once `item_id` is archived: the next one in
/// the list, or the one before when it was the last.
fn neighbour_of(visible: &[InboxItem], item_id: &str) -> Option<&'static str> {
    let found = index_of(visible, item_id);
    let next_index = found.map_or(0, |index| index + 1);
    if let Some(next) = visible.get(next_index) {
        return Some(next.id);
    }
    let index = found?;
    let previous_index = index.checked_sub(1)?;
    let previous = visible.get(previous_index)?;
    Some(previous.id)
}

fn insert_archived(items: &mut Vec<InboxItem>, archived: Archived) {
    let index = archived.index.min(items.len());
    items.insert(index, archived.item);
}

fn add_reply(replies: &mut Vec<Reply>, item_id: &'static str, text: String) {
    let number = replies.len();
    replies.push(Reply {
        number,
        item_id,
        text,
    });
}

fn unread_count_of(items: &[InboxItem]) -> usize {
    let unread = items.iter().filter(|item| item.is_unread);
    unread.count()
}

fn unread_label_of(count: usize) -> String {
    if count == 0 {
        return "Nothing unread".to_string();
    }
    format!("{count} unread")
}

fn pill_motion_of(should_reduce_motion: bool) -> PresenceMotion {
    if should_reduce_motion {
        return PILL_FADE;
    }
    PILL_RISE
}

/// On a phone one pane shows at a time: the list until a notification
/// opens.
fn list_pane_of(is_detail_open_on_phone: bool) -> &'static str {
    if is_detail_open_on_phone {
        return "hidden";
    }
    "flex"
}

fn detail_pane_of(is_detail_open_on_phone: bool) -> &'static str {
    if is_detail_open_on_phone {
        return "block";
    }
    "hidden"
}

fn key_of_archived(archived: &Archived) -> &'static str {
    archived.item.id
}

/// The pill that says what was just archived, with a way to bring it back.
#[component]
fn UndoPill(
    archived: Archived,
    presence: PresenceRow,
    motion: PresenceMotion,
    on_undo: EventHandler<()>,
) -> Element {
    let presence = use_row_presence(presence, motion);
    rsx! {
        div {
            role: "status",
            class: "surface-raised absolute inset-x-3 bottom-3 flex items-center gap-2 rounded-full py-1 ps-4 pe-1 text-[13px]",
            style: presence.style(),
            "data-ndekoui-presence": presence.mark(),
            onmounted: move |event| presence.on_mounted(event),
            span { class: "min-w-0 flex-1 truncate",
                "Archived "
                span { class: "text-muted-foreground tabular-nums", "{archived.item.task.key}" }
            }
            Button {
                size: ButtonSize::Sm,
                variant: ButtonVariant::Ghost,
                onclick: move |_| on_undo.call(()),
                RotateCcwIcon {}
                "Undo"
            }
        }
    }
}

/// A two-pane inbox: notifications grouped by day with filters on the left,
/// the selected one on the right with replies, read and archive actions.
/// An archived notification can come back for a few seconds; on a phone the
/// panes take turns.
#[component]
pub fn Notifications04() -> Element {
    let should_reduce_motion = use_prefers_reduced_motion();
    let mut items = use_signal(initial_items);
    let mut filter = use_signal(|| InboxFilter::All);
    let mut selected_id = use_signal(|| Some(FIRST_ID));
    let mut is_detail_open_on_phone = use_signal(|| false);
    let mut replies = use_signal(Vec::<Reply>::new);
    let mut archived = use_signal(|| None::<Archived>);
    let timers = use_timeouts();
    let current_filter = filter();
    let current_id = selected_id();
    let visible_items = visible_of(&items.read(), current_filter, current_id);
    let selected = item_of(&items.read(), current_id);
    let unread_count = unread_count_of(&items.read());
    let unread_label = unread_label_of(unread_count);
    let pills: Vec<Archived> = archived().into_iter().collect();
    let pill_motion = pill_motion_of(should_reduce_motion());
    let pill_list = use_presence_list(&pills, key_of_archived, PresenceMode::Sync);
    let pill_rows = pill_list.rows();
    let list_pane = list_pane_of(is_detail_open_on_phone());
    let list_class = cn(&[LIST_PANE, list_pane]);
    let detail_pane = detail_pane_of(is_detail_open_on_phone());
    let detail_class = cn(&[DETAIL_PANE, detail_pane]);
    let select = move |item_id: &'static str| {
        selected_id.set(Some(item_id));
        is_detail_open_on_phone.set(true);
        let mut all = items.write();
        set_read(&mut all, item_id, false);
    };
    let toggle_read = move |item_id: &'static str| {
        let mut all = items.write();
        flip_read(&mut all, item_id);
    };
    let archive = move |item_id: &'static str| {
        let Some(index) = index_of(&items.peek(), item_id) else {
            return;
        };
        let current_id = *selected_id.peek();
        let is_selected = current_id == Some(item_id);
        if is_selected {
            let current_filter = *filter.peek();
            let visible = visible_of(&items.peek(), current_filter, current_id);
            let neighbour_id = neighbour_of(&visible, item_id);
            selected_id.set(neighbour_id);
        }
        let item = items.peek()[index];
        archived.set(Some(Archived { item, index }));
        timers.clear_all();
        timers.schedule(move || archived.set(None), UNDO_VISIBLE_MS);
        let mut all = items.write();
        all.retain(|entry| entry.id != item_id);
    };
    let undo_archive = move |_| {
        let Some(restored) = *archived.peek() else {
            return;
        };
        selected_id.set(Some(restored.item.id));
        archived.set(None);
        let mut all = items.write();
        insert_archived(&mut all, restored);
    };
    let read_all = move |_| {
        let mut all = items.write();
        mark_all_read(&mut all);
    };
    let reply = move |(item_id, text): (&'static str, String)| {
        let mut all = replies.write();
        add_reply(&mut all, item_id, text);
    };
    let back_to_list = move |_| is_detail_open_on_phone.set(false);
    let change_filter = move |next: InboxFilter| filter.set(next);
    rsx! {
        div { class: "bg-background text-foreground flex h-svh min-h-[32rem] w-full flex-col",
            header { class: "hairline-b border-border flex h-11 shrink-0 items-center justify-between gap-3 px-3 sm:px-5",
                nav {
                    aria_label: "Breadcrumb",
                    class: "flex min-w-0 items-center gap-1.5 text-[13px]",
                    span { class: "text-muted-foreground", "{WORKSPACE_NAME}" }
                    ChevronRightIcon { class: "text-muted-foreground size-3.5" }
                    span { class: "font-medium", "Inbox" }
                }
                p { class: "text-muted-foreground text-xs tabular-nums", "{unread_label}" }
            }
            div { class: "flex min-h-0 flex-1",
                section { aria_label: "Notifications", class: list_class,
                    InboxList {
                        items: visible_items,
                        filter: current_filter,
                        unread_count,
                        selected_id: current_id,
                        on_filter_change: change_filter,
                        on_select: select,
                        on_archive: archive,
                        on_mark_all_read: read_all,
                    }
                    for row in pill_rows {
                        UndoPill {
                            key: "{row.key}",
                            archived: row.item,
                            presence: row.presence,
                            motion: pill_motion,
                            on_undo: undo_archive,
                        }
                    }
                }
                section { aria_label: "Selected notification", class: detail_class,
                    NotificationDetail {
                        item: selected,
                        replies: replies(),
                        on_back: back_to_list,
                        on_toggle_read: toggle_read,
                        on_archive: archive,
                        on_reply: reply,
                    }
                }
            }
        }
    }
}
