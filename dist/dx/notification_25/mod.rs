use dioxus::prelude::*;
use ndekoui_dioxus::cn;
use ndekoui_dioxus::icons::{BellIcon, CheckCheckIcon};
use ndekoui_dioxus::motion::{
    CubicBezier, PresenceMotion, PresenceRow, Target, Transition, use_row_presence, use_swap,
};

use crate::components::animated_size::AnimatedSize;
use crate::components::button::{Button, ButtonSize, ButtonVariant, button_variants};
use crate::components::popover::{Align, Popover, PopoverContent, PopoverTrigger};
use crate::components::tabs::{Tabs, TabsList, TabsListVariant, TabsTab};

use self::parts::people::{PEOPLE, Person};
use self::parts::sender_avatar::{NotificationKind, SenderAvatar};
use self::parts::unread_dot::UnreadDot;

#[derive(Clone, Copy, PartialEq, Eq, Hash)]
enum InboxTab {
    All,
    Mentions,
    Invites,
}

#[derive(Clone, Copy, PartialEq)]
struct BellEntry {
    id: &'static str,
    kind: NotificationKind,
    sender: Person,
    verb: &'static str,
    target: &'static str,
    age: &'static str,
    is_unread: bool,
}

const ENTRIES: [BellEntry; 6] = [
    BellEntry {
        id: "mention-1",
        kind: NotificationKind::Mention,
        sender: PEOPLE.sana,
        verb: "mentioned you in",
        target: "Booking calendar skips a week",
        age: "4m",
        is_unread: true,
    },
    BellEntry {
        id: "invite-1",
        kind: NotificationKind::Invite,
        sender: PEOPLE.amara,
        verb: "invited you to",
        target: "Atlas Redesign",
        age: "20m",
        is_unread: true,
    },
    BellEntry {
        id: "comment-1",
        kind: NotificationKind::Comment,
        sender: PEOPLE.leo,
        verb: "commented on",
        target: "Offline drafts for field notes",
        age: "1h",
        is_unread: true,
    },
    BellEntry {
        id: "mention-2",
        kind: NotificationKind::Mention,
        sender: PEOPLE.tomas,
        verb: "mentioned you in",
        target: "Expiry of shared links",
        age: "3h",
        is_unread: false,
    },
    BellEntry {
        id: "assigned-1",
        kind: NotificationKind::Assigned,
        sender: PEOPLE.mei,
        verb: "assigned you",
        target: "Copy for the weekly digest",
        age: "Yesterday",
        is_unread: false,
    },
    BellEntry {
        id: "invite-2",
        kind: NotificationKind::Invite,
        sender: PEOPLE.jonas,
        verb: "invited you to",
        target: "Platform guild",
        age: "Mon",
        is_unread: false,
    },
];

#[derive(Clone, Copy, PartialEq)]
struct TabItem {
    tab: InboxTab,
    value: &'static str,
    label: &'static str,
}

const TABS: [TabItem; 3] = [
    TabItem {
        tab: InboxTab::All,
        value: "all",
        label: "All",
    },
    TabItem {
        tab: InboxTab::Mentions,
        value: "mentions",
        label: "Mentions",
    },
    TabItem {
        tab: InboxTab::Invites,
        value: "invites",
        label: "Invites",
    },
];

const FADE_TRANSITION: Transition = Transition::tween(0.15, CubicBezier::new(0.23, 1.0, 0.32, 1.0));

const FADE_HIDDEN: Target = Target {
    opacity: Some(0.0),
    ..Target::NONE
};

const FADE_VARIANTS: PresenceMotion = PresenceMotion {
    initial: FADE_HIDDEN,
    animate: Target {
        opacity: Some(1.0),
        ..Target::NONE
    },
    exit: FADE_HIDDEN,
    transition: FADE_TRANSITION,
    delay: 0.0,
    exit_transition: FADE_TRANSITION,
    exit_delay: 0.0,
};

const BELL_ROW: &str = "hover:bg-foreground/[0.03] focus-visible:ring-ring/25 relative flex w-full cursor-pointer items-start gap-3 rounded-lg py-2 ps-4 pe-2.5 text-left outline-none focus-visible:ring-[3px]";

const TAB_COUNT: &str = "bg-foreground/[0.07] text-muted-foreground inline-flex h-4 min-w-4 items-center justify-center rounded-[5px] px-1 text-[11px] tabular-nums";

const LIST: &str = "max-h-[22rem] overflow-y-auto px-1.5 pt-1 pb-1.5";

fn inbox_tab_of(value: &str) -> Option<InboxTab> {
    let found = TABS.iter().find(|item| item.value == value);
    found.map(|item| item.tab)
}

fn tab_value_of(tab: InboxTab) -> &'static str {
    let found = TABS.iter().find(|item| item.tab == tab);
    let value = found.map(|item| item.value);
    value.unwrap_or_default()
}

fn belongs_to(entry: &BellEntry, tab: InboxTab) -> bool {
    if tab == InboxTab::Mentions {
        return entry.kind == NotificationKind::Mention;
    }
    if tab == InboxTab::Invites {
        return entry.kind == NotificationKind::Invite;
    }
    true
}

fn entries_of(entries: &[BellEntry], tab: InboxTab) -> Vec<BellEntry> {
    let in_tab = |entry: &&BellEntry| belongs_to(entry, tab);
    entries.iter().filter(in_tab).copied().collect()
}

fn unread_count_of(entries: &[BellEntry]) -> usize {
    entries.iter().filter(|entry| entry.is_unread).count()
}

fn unread_in_tab(entries: &[BellEntry], tab: InboxTab) -> usize {
    let tab_entries = entries_of(entries, tab);
    unread_count_of(&tab_entries)
}

fn bell_label_of(unread_count: usize) -> String {
    if unread_count == 0 {
        return "Notifications, nothing unread".to_string();
    }
    if unread_count == 1 {
        return "Notifications, 1 unread".to_string();
    }
    format!("Notifications, {unread_count} unread")
}

fn tab_label_of(label: &str, unread_count: usize) -> String {
    if unread_count == 0 {
        return label.to_string();
    }
    format!("{label}, {unread_count} unread")
}

fn with_read(entries: &[BellEntry], entry_id: &str) -> Vec<BellEntry> {
    let mut next = entries.to_vec();
    for entry in &mut next {
        if entry.id == entry_id {
            entry.is_unread = false;
        }
    }
    next
}

fn all_read(entries: &[BellEntry]) -> Vec<BellEntry> {
    let mut next = entries.to_vec();
    for entry in &mut next {
        entry.is_unread = false;
    }
    next
}

fn read_tone_of(is_unread: bool) -> &'static str {
    if is_unread {
        return "";
    }
    "text-muted-foreground"
}

#[component]
fn BellRow(entry: BellEntry, on_open: EventHandler<&'static str>) -> Element {
    let entry_id = entry.id;
    let tone = read_tone_of(entry.is_unread);
    let text_class = cn(&[
        "block text-[13px] leading-5 transition-colors duration-200",
        tone,
    ]);
    rsx! {
        li {
            button {
                r#type: "button",
                onclick: move |_| on_open.call(entry_id),
                class: BELL_ROW,
                UnreadDot {
                    is_unread: entry.is_unread,
                    class: "absolute start-1.5 top-[1.15rem]",
                }
                SenderAvatar {
                    person: entry.sender,
                    kind: entry.kind,
                    surface_class: "bg-popover",
                }
                span { class: "min-w-0 flex-1",
                    span { class: text_class,
                        span { class: "font-medium", "{entry.sender.name}" }
                        " "
                        span { class: "text-muted-foreground", "{entry.verb}" }
                        " "
                        span { class: "font-medium", "{entry.target}" }
                    }
                    span { class: "text-muted-foreground block text-xs tabular-nums",
                        "{entry.age}"
                        if entry.is_unread {
                            span { class: "sr-only", ", unread" }
                        }
                    }
                }
            }
        }
    }
}

/// One filter of the panel, with its unread count.
#[component]
fn FilterTab(item: TabItem, unread: usize) -> Element {
    let label = tab_label_of(item.label, unread);
    rsx! {
        TabsTab { value: item.value, aria_label: label,
            "{item.label}"
            if unread > 0 {
                span { aria_hidden: "true", class: TAB_COUNT, "{unread}" }
            }
        }
    }
}

/// The notifications of one filter, fading in and out as the filter
/// changes.
#[component]
fn TabEntries(
    tab: InboxTab,
    presence: PresenceRow,
    entries: Signal<Vec<BellEntry>>,
    on_open: EventHandler<&'static str>,
) -> Element {
    let presence = use_row_presence(presence, FADE_VARIANTS);
    let tab_entries = entries_of(&entries.read(), tab);
    rsx! {
        ul {
            aria_label: "Notifications",
            class: LIST,
            style: presence.style(),
            "data-ndekoui-pop": presence.pop_id(),
            "data-ndekoui-presence": presence.mark(),
            onmounted: move |event| presence.on_mounted(event),
            for entry in tab_entries {
                BellRow { key: "{entry.id}", entry, on_open }
            }
        }
    }
}

/// The content of the bell: one component, drawn inline in the preview and
/// inside the real popover.
#[component]
fn InboxPanel(
    entries: Signal<Vec<BellEntry>>,
    tab: Signal<InboxTab>,
    on_open: EventHandler<&'static str>,
) -> Element {
    let mut entries = entries;
    let mut tab = tab;
    let has_unread = unread_count_of(&entries.read()) > 0;
    let tab_value = tab_value_of(tab());
    let change_tab = move |value: String| {
        let chosen = inbox_tab_of(&value);
        if let Some(next) = chosen {
            tab.set(next);
        }
    };
    let mark_all_read = move |_| {
        let next = all_read(&entries.peek());
        entries.set(next);
    };
    let list = use_swap(&tab(), |tab: &InboxTab| *tab);
    let rows = list.rows();
    rsx! {
        div { class: "flex flex-col",
            div { class: "flex h-11 items-center justify-between gap-2 ps-4 pe-2",
                p { class: "text-[13px] font-semibold", "Notifications" }
                Button {
                    variant: ButtonVariant::Ghost,
                    size: ButtonSize::Sm,
                    disabled: !has_unread,
                    onclick: mark_all_read,
                    class: "text-muted-foreground",
                    CheckCheckIcon {}
                    "Mark all as read"
                }
            }
            Tabs {
                value: tab_value,
                on_value_change: change_tab,
                class: "gap-1",
                TabsList {
                    variant: TabsListVariant::Segmented,
                    aria_label: "Filter notifications",
                    class: "mx-3",
                    for item in TABS {
                        FilterTab {
                            key: "{item.value}",
                            item,
                            unread: unread_in_tab(&entries.read(), item.tab),
                        }
                    }
                }
            }
            AnimatedSize {
                div { class: "relative",
                    for row in rows {
                        TabEntries {
                            key: "{tab_value_of(row.key)}",
                            tab: row.item,
                            presence: row.presence,
                            entries,
                            on_open,
                        }
                    }
                }
            }
        }
    }
}

/// A bell whose popover lists the notifications by filter, drawn inline
/// too.
#[component]
pub fn Notification25() -> Element {
    let mut entries = use_signal(|| ENTRIES.to_vec());
    let tab = use_signal(|| InboxTab::All);
    let unread_count = unread_count_of(&entries.read());
    let has_unread = unread_count > 0;
    let bell_label = bell_label_of(unread_count);
    let open = move |entry_id: &'static str| {
        let next = with_read(&entries.peek(), entry_id);
        entries.set(next);
    };
    let trigger_variants = button_variants(ButtonVariant::Ghost, ButtonSize::Icon);
    // The merge drops the size's corner for the variant's, as the React render does.
    let trigger_class = cn(&[&trigger_variants]);
    rsx! {
        div { class: "flex w-full max-w-[26rem] flex-col items-end gap-2",
            Popover {
                PopoverTrigger { class: trigger_class, aria_label: bell_label,
                    BellIcon {}
                    UnreadDot {
                        is_unread: has_unread,
                        class: "ring-card absolute top-1.5 right-1.5 size-2 ring-2",
                    }
                }
                PopoverContent {
                    align: Align::End,
                    class: "w-[26rem] max-w-[calc(100vw-1rem)] p-0",
                    InboxPanel { entries, tab, on_open: open }
                }
            }
            div { class: "surface-raised w-full rounded-xl",
                InboxPanel { entries, tab, on_open: open }
            }
        }
    }
}

/// The parts this component shares with others of its category.
pub mod parts;
