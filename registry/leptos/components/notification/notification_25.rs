use leptos::prelude::*;
use ndekoui_leptos::cn;
use ndekoui_leptos::icons::{BellIcon, CheckCheckIcon};
use ndekoui_leptos::motion::{
    CubicBezier, PresenceMotion, PresenceRow, Target, Transition, use_row_presence, use_swap,
};

use crate::components::ui::animated_size::AnimatedSize;
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant, button_variants};
use crate::components::ui::popover::{Align, Popover, PopoverContent, PopoverTrigger};
use crate::components::ui::tabs::{Tabs, TabsList, TabsListVariant, TabsTab};

use super::parts::people::{PEOPLE, Person};
use super::parts::sender_avatar::{NotificationKind, SenderAvatar};
use super::parts::unread_dot::UnreadDot;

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

fn is_unread_in(entries: &[BellEntry], entry_id: &str) -> bool {
    let found = entries.iter().find(|entry| entry.id == entry_id);
    found.is_some_and(|entry| entry.is_unread)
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
fn BellRow(
    entry: BellEntry,
    entries: RwSignal<Vec<BellEntry>>,
    on_open: Callback<&'static str>,
) -> impl IntoView {
    let entry_id = entry.id;
    let read_state = move || entries.with(|all| is_unread_in(all, entry_id));
    let is_unread = Signal::derive(read_state);
    let text_class = move || {
        let tone = read_tone_of(is_unread.get());
        cn(&[
            "block text-[13px] leading-5 transition-colors duration-200",
            tone,
        ])
    };
    view! {
        <li>
            <button type="button" on:click=move |_| on_open.run(entry_id) class=BELL_ROW>
                <UnreadDot is_unread=is_unread class="absolute start-1.5 top-[1.15rem]" />
                <SenderAvatar person=entry.sender kind=entry.kind surface_class="bg-popover" />
                <span class="min-w-0 flex-1">
                    <span class=text_class>
                        <span class="font-medium">{entry.sender.name}</span>
                        " "
                        <span class="text-muted-foreground">{entry.verb}</span>
                        " "
                        <span class="font-medium">{entry.target}</span>
                    </span>
                    <span class="text-muted-foreground block text-xs tabular-nums">
                        {entry.age}
                        <Show when=move || is_unread.get()>
                            <span class="sr-only">", unread"</span>
                        </Show>
                    </span>
                </span>
            </button>
        </li>
    }
}

/// One filter of the panel, with its unread count.
#[component]
fn FilterTab(item: TabItem, entries: RwSignal<Vec<BellEntry>>) -> impl IntoView {
    let unread = Signal::derive(move || entries.with(|all| unread_in_tab(all, item.tab)));
    let label = move || tab_label_of(item.label, unread.get());
    let has_count = move || unread.get() > 0;
    view! {
        <TabsTab value=item.value attr:aria-label=label>
            {item.label}
            <Show when=has_count>
                <span aria-hidden="true" class=TAB_COUNT>
                    {move || unread.get()}
                </span>
            </Show>
        </TabsTab>
    }
}

/// The notifications of one filter, fading in and out as the filter
/// changes. The rows keep their order, only their read state changes.
#[component]
fn TabEntries(
    tab: InboxTab,
    presence: PresenceRow,
    entries: RwSignal<Vec<BellEntry>>,
    on_open: Callback<&'static str>,
) -> impl IntoView {
    let presence = use_row_presence(presence, FADE_VARIANTS);
    view! {
        <ul
            aria-label="Notifications"
            class=LIST
            style=move || presence.style()
            node_ref=presence.node()
        >
            <For each=move || entries_of(&ENTRIES, tab) key=|entry| entry.id let:entry>
                <BellRow entry=entry entries=entries on_open=on_open />
            </For>
        </ul>
    }
}

/// The content of the bell: one component, drawn inline in the preview and
/// inside the real popover.
#[component]
fn InboxPanel(
    entries: RwSignal<Vec<BellEntry>>,
    tab: RwSignal<InboxTab>,
    on_open: Callback<&'static str>,
) -> impl IntoView {
    let unread_count = move || entries.with(|all| unread_count_of(all));
    let has_no_unread = Signal::derive(move || unread_count() == 0);
    let tab_value = Signal::derive(move || tab_value_of(tab.get()).to_string());
    let change_tab = Callback::new(move |value: String| {
        let chosen = inbox_tab_of(&value);
        if let Some(next) = chosen {
            tab.set(next);
        }
    });
    let mark_all_read = move |_| entries.update(|current| *current = all_read(current));
    let swap = use_swap(tab, |tab: &InboxTab| *tab);
    view! {
        <div class="flex flex-col">
            <div class="flex h-11 items-center justify-between gap-2 ps-4 pe-2">
                <p class="text-[13px] font-semibold">"Notifications"</p>
                <Button
                    variant=ButtonVariant::Ghost
                    size=ButtonSize::Sm
                    disabled=has_no_unread
                    on_click=mark_all_read
                    class="text-muted-foreground"
                >
                    <CheckCheckIcon />
                    "Mark all as read"
                </Button>
            </div>
            <Tabs value=tab_value on_value_change=change_tab class="gap-1">
                <TabsList
                    variant=TabsListVariant::Segmented
                    attr:aria-label="Filter notifications"
                    class="mx-3"
                >
                    <For each=move || TABS key=|item| item.value let:item>
                        <FilterTab item=item entries=entries />
                    </For>
                </TabsList>
            </Tabs>
            <AnimatedSize>
                <div class="relative">
                    <For each=move || swap.rows() key=|row| row.key let:row>
                        <TabEntries
                            tab=row.item
                            presence=row.presence
                            entries=entries
                            on_open=on_open
                        />
                    </For>
                </div>
            </AnimatedSize>
        </div>
    }
}

/// A bell whose popover lists the notifications by filter, drawn inline
/// too.
#[component]
pub fn Notification25() -> impl IntoView {
    let entries = RwSignal::new(ENTRIES.to_vec());
    let tab = RwSignal::new(InboxTab::All);
    let unread_count = Signal::derive(move || entries.with(|all| unread_count_of(all)));
    let has_unread = Signal::derive(move || unread_count.get() > 0);
    let bell_label = move || bell_label_of(unread_count.get());
    let open = Callback::new(move |entry_id: &'static str| {
        entries.update(|current| *current = with_read(current, entry_id));
    });
    let trigger_variants = button_variants(ButtonVariant::Ghost, ButtonSize::Icon);
    // The merge drops the size's corner for the variant's, as the React render does.
    let trigger_class = cn(&[&trigger_variants]);
    view! {
        <div class="flex w-full max-w-[26rem] flex-col items-end gap-2">
            <Popover>
                <PopoverTrigger class=trigger_class attr:aria-label=bell_label>
                    <BellIcon />
                    <UnreadDot
                        is_unread=has_unread
                        class="ring-card absolute top-1.5 right-1.5 size-2 ring-2"
                    />
                </PopoverTrigger>
                <PopoverContent align=Align::End class="w-[26rem] max-w-[calc(100vw-1rem)] p-0">
                    <InboxPanel entries=entries tab=tab on_open=open />
                </PopoverContent>
            </Popover>
            <div class="surface-raised w-full rounded-xl">
                <InboxPanel entries=entries tab=tab on_open=open />
            </div>
        </div>
    }
}
