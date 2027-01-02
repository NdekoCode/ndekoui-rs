use gpui::Role;
use ndekoui_gpui::html;
use ndekoui_gpui::icons::{BellIcon, CheckCheckIcon};
use ndekoui_gpui::motion::{
    CubicBezier, PresenceMotion, PresenceRow, Target, Transition, use_row_presence, use_swap,
};
use ndekoui_gpui::prelude::*;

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

fn bell_row_look() -> Look {
    Look::new()
        .relative()
        .flex()
        .w_full()
        .cursor_pointer()
        .items_start()
        .gap_3()
        .rounded(theme().radius_lg)
        .py_2()
        .pl_4()
        .pr_2p5()
        .text_left()
        .hover(|look| look.bg(theme().foreground.opacity(0.03)))
        .focus_visible(|look| look.ring(px(3.0), theme().ring.opacity(0.25)))
}

fn tab_count_look() -> Look {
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

fn list_look() -> Look {
    Look::new()
        .max_h(rems(22.0))
        .overflow_y_scroll()
        .px_1p5()
        .pt_1()
        .pb_1p5()
}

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

fn read_tone_of(is_unread: bool) -> Look {
    if is_unread {
        return Look::new();
    }
    Look::new().text_color(theme().muted_foreground)
}

struct BellRow {
    key: Key,
    entry: BellEntry,
    on_open: EventHandler<&'static str>,
}

component!(BellRow);

impl BellRow {
    #[track_caller]
    pub fn new(entry: BellEntry) -> Self {
        Self {
            key: Key::here(),
            entry,
            on_open: Callback::new(|_| {}),
        }
    }

    pub fn on_open(mut self, on_open: impl Fn(&'static str) + 'static) -> Self {
        self.on_open = Callback::new(on_open);
        self
    }
}

impl RenderOnce for BellRow {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { entry, on_open, .. } = self;

        let entry_id = entry.id;
        let tone = read_tone_of(entry.is_unread);
        let text_look = cn([
            Look::new()
                .block()
                .text_size(px(13.0))
                .line_height(rems(1.25))
                .transition(Moves::COLORS, 200, Curve::Default),
            tone,
        ]);
        div().child(
            html::button()
                .look(bell_row_look())
                .on_click(move |_| on_open.call(entry_id))
                .child(
                    UnreadDot::new()
                        .look(Look::new().absolute().left_1p5().top(rems(1.15)))
                        .is_unread(entry.is_unread),
                )
                .child(
                    SenderAvatar::new(entry.sender, entry.kind)
                        .surface_look(Look::new().bg(theme().popover)),
                )
                .child(
                    div()
                        .look(Look::new().min_w_0().flex_1())
                        .child(
                            div()
                                .look(text_look)
                                .child(
                                    div()
                                        .look(Look::new().font_weight(FontWeight::MEDIUM))
                                        .child(entry.sender.name),
                                )
                                .child(" ")
                                .child(
                                    div()
                                        .look(Look::new().text_color(theme().muted_foreground))
                                        .child(entry.verb),
                                )
                                .child(" ")
                                .child(
                                    div()
                                        .look(Look::new().font_weight(FontWeight::MEDIUM))
                                        .child(entry.target),
                                ),
                        )
                        .child(
                            html::inline()
                                .look(
                                    Look::new()
                                        .text_color(theme().muted_foreground)
                                        .block()
                                        .text_xs()
                                        .line_height(rems(1.0))
                                        .tabular(),
                                )
                                .child(entry.age)
                                .when(entry.is_unread, |parent| {
                                    parent
                                        .child(div().look(Look::new().sr_only()).child(", unread"))
                                }),
                        ),
                ),
        )
    }
}

struct FilterTab {
    key: Key,
    item: TabItem,
    unread: usize,
}

component!(FilterTab);

impl FilterTab {
    #[track_caller]
    pub fn new(item: TabItem) -> Self {
        Self {
            key: Key::here(),
            item,
            unread: 0,
        }
    }

    pub fn unread(mut self, unread: usize) -> Self {
        self.unread = unread;
        self
    }
}

impl RenderOnce for FilterTab {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { item, unread, .. } = self;

        let label = tab_label_of(item.label, unread);
        TabsTab::new()
            .value(item.value)
            .aria_label(label)
            .child(item.label)
            .when(unread > 0, |parent| {
                parent.child(
                    div()
                        .look(tab_count_look())
                        .data("aria-hidden", true)
                        .child(unread.to_string()),
                )
            })
    }
}

struct TabEntries {
    key: Key,
    tab: InboxTab,
    presence: PresenceRow,
    entries: Signal<Vec<BellEntry>>,
    on_open: EventHandler<&'static str>,
}

component!(TabEntries);

impl TabEntries {
    #[track_caller]
    pub fn new(tab: InboxTab, presence: PresenceRow, entries: Signal<Vec<BellEntry>>) -> Self {
        Self {
            key: Key::here(),
            tab,
            presence,
            entries,
            on_open: Callback::new(|_| {}),
        }
    }

    pub fn on_open(mut self, on_open: impl Fn(&'static str) + 'static) -> Self {
        self.on_open = Callback::new(on_open);
        self
    }
}

impl RenderOnce for TabEntries {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            tab,
            presence,
            entries,
            on_open,
            ..
        } = self;

        let presence = use_row_presence(window, cx, presence, FADE_VARIANTS);
        let tab_entries = entries_of(&entries.read(), tab);
        div()
            .look(cn([list_look(), presence.look()]))
            .role(Role::List)
            .aria_label("Notifications")
            .children(tab_entries.into_iter().map(|entry| {
                BellRow::new(entry).key(entry.id).on_open({
                    let on_open = on_open.clone();
                    move |event| on_open.call(event)
                })
            }))
            .carried(presence)
    }
}

struct InboxPanel {
    key: Key,
    entries: Signal<Vec<BellEntry>>,
    tab: Signal<InboxTab>,
    on_open: EventHandler<&'static str>,
}

component!(InboxPanel);

impl InboxPanel {
    #[track_caller]
    pub fn new(entries: Signal<Vec<BellEntry>>, tab: Signal<InboxTab>) -> Self {
        Self {
            key: Key::here(),
            entries,
            tab,
            on_open: Callback::new(|_| {}),
        }
    }

    pub fn on_open(mut self, on_open: impl Fn(&'static str) + 'static) -> Self {
        self.on_open = Callback::new(on_open);
        self
    }
}

impl RenderOnce for InboxPanel {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            entries,
            tab,
            on_open,
            ..
        } = self;

        let entries = entries;
        let tab = tab;
        let has_unread = unread_count_of(&entries.read()) > 0;
        let tab_value = tab_value_of(tab());
        let change_tab = {
            let tab = tab.clone();
            move |value: String| {
                let chosen = inbox_tab_of(&value);
                if let Some(next) = chosen {
                    tab.set(next);
                }
            }
        };
        let mark_all_read = {
            let entries = entries.clone();
            move |_| {
                let next = all_read(&entries.peek());
                entries.set(next);
            }
        };
        let list = use_swap(window, cx, &tab(), |tab: &InboxTab| *tab);
        let rows = list.rows();
        div()
            .look(Look::new().flex().flex_col())
            .child(
                div()
                    .look(
                        Look::new()
                            .flex()
                            .h_11()
                            .items_center()
                            .justify_between()
                            .gap_2()
                            .pl_4()
                            .pr_2(),
                    )
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .text_size(px(13.0))
                                    .font_weight(FontWeight::SEMIBOLD),
                            )
                            .child("Notifications"),
                    )
                    .child(
                        Button::new()
                            .look(Look::new().text_color(theme().muted_foreground))
                            .variant(ButtonVariant::Ghost)
                            .size(ButtonSize::Sm)
                            .disabled(!has_unread)
                            .on_click(mark_all_read)
                            .child(CheckCheckIcon::new())
                            .child("Mark all as read"),
                    ),
            )
            .child(
                Tabs::new()
                    .look(Look::new().gap_1())
                    .value(tab_value)
                    .on_value_change(change_tab)
                    .child(
                        TabsList::new()
                            .look(Look::new().mx_3())
                            .variant(TabsListVariant::Segmented)
                            .aria_label("Filter notifications")
                            .children(TABS.into_iter().map(|item| {
                                FilterTab::new(item)
                                    .key(item.value)
                                    .unread(unread_in_tab(&entries.read(), item.tab))
                            })),
                    ),
            )
            .child(
                AnimatedSize::new().child(div().look(Look::new().relative()).children(
                    rows.into_iter().map(|row| {
                        TabEntries::new(row.item, row.presence, entries)
                            .key(tab_value_of(row.key))
                            .on_open({
                                let on_open = on_open.clone();
                                move |event| on_open.call(event)
                            })
                    }),
                )),
            )
    }
}

pub struct Notification25 {
    key: Key,
}

component!(Notification25);
ndekoui_gpui::default_new!(Notification25);

#[allow(dead_code)]
impl Notification25 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Notification25 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let entries = use_signal(window, cx, || ENTRIES.to_vec());
        let tab = use_signal(window, cx, || InboxTab::All);
        let unread_count = unread_count_of(&entries.read());
        let has_unread = unread_count > 0;
        let bell_label = bell_label_of(unread_count);
        let open = {
            let entries = entries.clone();
            move |entry_id: &'static str| {
                let next = with_read(&entries.peek(), entry_id);
                entries.set(next);
            }
        };
        let trigger_variants = button_variants(ButtonVariant::Ghost, ButtonSize::Icon);
        let trigger_look = trigger_variants;
        div()
            .look(
                Look::new()
                    .flex()
                    .w_full()
                    .max_w(rems(26.0))
                    .flex_col()
                    .items_end()
                    .gap_2(),
            )
            .child(
                Popover::new()
                    .child(
                        PopoverTrigger::new()
                            .look(trigger_look)
                            .aria_label(bell_label)
                            .child(BellIcon::new())
                            .child(
                                UnreadDot::new()
                                    .look(
                                        Look::new()
                                            .ring(px(2.0), theme().card)
                                            .absolute()
                                            .top_1p5()
                                            .right_1p5()
                                            .size_2(),
                                    )
                                    .is_unread(has_unread),
                            ),
                    )
                    .child(
                        PopoverContent::new()
                            .look(Look::new().w(rems(26.0)).max_w(vw(100.0) + px(-16.0)).p_0())
                            .align(Align::End)
                            .child(InboxPanel::new(entries, tab).on_open(open)),
                    ),
            )
            .child(
                div()
                    .look(
                        Look::new()
                            .surface_raised()
                            .w_full()
                            .rounded(theme().radius_xl),
                    )
                    .child(InboxPanel::new(entries, tab).on_open(open)),
            )
    }
}
