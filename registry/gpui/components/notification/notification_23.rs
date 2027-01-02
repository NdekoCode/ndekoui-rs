use gpui::Role;
use ndekoui_gpui::html;
use ndekoui_gpui::icons::{CheckCheckIcon, CheckIcon, MailIcon};
use ndekoui_gpui::prelude::*;

use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::tooltip::{Tooltip, TooltipContent, TooltipTrigger};

use super::parts::people::{PEOPLE, Person};
use super::parts::sender_avatar::{NotificationKind, SenderAvatar};
use super::parts::sliding_count::SlidingCount;
use super::parts::unread_dot::UnreadDot;

#[derive(Clone, Copy, PartialEq)]
struct InboxEntry {
    id: &'static str,
    kind: NotificationKind,
    sender: Person,
    verb: &'static str,
    target: &'static str,
    suffix: Option<&'static str>,
    excerpt: Option<&'static str>,
    age: &'static str,
    is_unread: bool,
}

const ENTRIES: [InboxEntry; 5] = [
    InboxEntry {
        id: "mention",
        kind: NotificationKind::Mention,
        sender: PEOPLE.sana,
        verb: "mentioned you in",
        target: "Booking calendar skips a week",
        suffix: None,
        excerpt: Some("Can you check the empty week on the phone layout?"),
        age: "4m",
        is_unread: true,
    },
    InboxEntry {
        id: "assigned",
        kind: NotificationKind::Assigned,
        sender: PEOPLE.mei,
        verb: "assigned you",
        target: "Copy for the weekly digest",
        suffix: None,
        excerpt: None,
        age: "38m",
        is_unread: true,
    },
    InboxEntry {
        id: "comment",
        kind: NotificationKind::Comment,
        sender: PEOPLE.leo,
        verb: "commented on",
        target: "Offline drafts for field notes",
        suffix: None,
        excerpt: Some("Drafts now sync as soon as the tab is back online"),
        age: "2h",
        is_unread: true,
    },
    InboxEntry {
        id: "status",
        kind: NotificationKind::Status,
        sender: PEOPLE.tomas,
        verb: "moved",
        target: "Rate limit the share links",
        suffix: Some(" to In review"),
        excerpt: None,
        age: "5h",
        is_unread: false,
    },
    InboxEntry {
        id: "invite",
        kind: NotificationKind::Invite,
        sender: PEOPLE.amara,
        verb: "invited you to",
        target: "Atlas Redesign",
        suffix: None,
        excerpt: None,
        age: "Yesterday",
        is_unread: false,
    },
];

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

fn row_look() -> Look {
    Look::new()
        .group("row")
        .relative()
        .flex()
        .items_start()
        .gap_3()
        .rounded(theme().radius_lg)
        .py_2p5()
        .pl_4()
        .pr_2p5()
        .transition(Moves::COLORS, 150, Curve::Default)
        .focus_within(|look| look.bg(theme().foreground.opacity(0.03)))
        .hover(|look| look.bg(theme().foreground.opacity(0.03)))
}

fn open_look() -> Look {
    Look::new()
        .flex()
        .min_w_0()
        .flex_1()
        .cursor_pointer()
        .flex_col()
        .text_left()
        .after(|look| look.absolute().inset_0().rounded(theme().radius_lg))
        .focus_visible(|look| look.after(|look| look.ring(px(3.0), theme().ring.opacity(0.25))))
}

fn age_look() -> Look {
    Look::new()
        .text_color(theme().muted_foreground)
        .text_xs()
        .line_height(rems(1.0))
        .tabular()
        .transition(Moves::OPACITY, 150, Curve::Default)
        .group_focus_within("row", |look| look.opacity(0.0))
        .group_hover("row", |look| look.opacity(0.0))
}

fn actions_look() -> Look {
    Look::new()
        .absolute()
        .right_0()
        .flex()
        .opacity(0.0)
        .transition(Moves::OPACITY, 150, Curve::Default)
        .group_focus_within("row", |look| look.opacity(1.0))
        .group_hover("row", |look| look.opacity(1.0))
}

fn emphasis_look() -> Look {
    Look::new()
        .font_weight(FontWeight::MEDIUM)
        .transition(Moves::COLORS, 200, Curve::Default)
}

fn panel_look() -> Look {
    Look::new()
        .bg(theme().card)
        .ring(theme().hairline, theme().border)
        .w_full()
        .max_w(rems(26.0))
        .rounded(theme().radius_xl)
        .shadow_css(&[BoxShadow::new(px(0.0), px(1.0), black().opacity(0.04)).blur_radius(px(2.0))])
}

fn unread_label_of(count: usize) -> String {
    if count == 0 {
        return "All read".to_string();
    }
    format!("{count} unread")
}

fn read_toggle_label_of(is_unread: bool) -> &'static str {
    if is_unread {
        return "Mark as read";
    }
    "Mark as unread"
}

fn with_read(entries: &[InboxEntry], entry_id: &str, is_unread: bool) -> Vec<InboxEntry> {
    let mut next = entries.to_vec();
    for entry in &mut next {
        if entry.id == entry_id {
            entry.is_unread = is_unread;
        }
    }
    next
}

fn all_read(entries: &[InboxEntry]) -> Vec<InboxEntry> {
    let mut next = entries.to_vec();
    for entry in &mut next {
        entry.is_unread = false;
    }
    next
}

fn is_unread_in(entries: &[InboxEntry], entry_id: &str) -> bool {
    let found = entries.iter().find(|entry| entry.id == entry_id);
    found.is_some_and(|entry| entry.is_unread)
}

fn unread_count_of(entries: &[InboxEntry]) -> usize {
    entries.iter().filter(|entry| entry.is_unread).count()
}

fn emphasis_of(is_unread: bool) -> Look {
    if is_unread {
        return Look::new().text_color(theme().foreground);
    }
    Look::new().text_color(theme().muted_foreground)
}

fn faded_of(is_unread: bool) -> Look {
    if is_unread {
        return Look::new();
    }
    Look::new().opacity(0.7)
}

fn unread_note_of(is_unread: bool) -> &'static str {
    if is_unread {
        return ", unread";
    }
    ""
}

struct InboxRow {
    key: Key,
    entry: InboxEntry,
    on_open: EventHandler<&'static str>,
    on_toggle_read: EventHandler<&'static str>,
}

component!(InboxRow);

impl InboxRow {
    #[track_caller]
    pub fn new(entry: InboxEntry) -> Self {
        Self {
            key: Key::here(),
            entry,
            on_open: Callback::new(|_| {}),
            on_toggle_read: Callback::new(|_| {}),
        }
    }

    pub fn on_open(mut self, on_open: impl Fn(&'static str) + 'static) -> Self {
        self.on_open = Callback::new(on_open);
        self
    }

    pub fn on_toggle_read(mut self, on_toggle_read: impl Fn(&'static str) + 'static) -> Self {
        self.on_toggle_read = Callback::new(on_toggle_read);
        self
    }
}

impl RenderOnce for InboxRow {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self {
            entry,
            on_open,
            on_toggle_read,
            ..
        } = self;

        let entry_id = entry.id;
        let read_label = read_toggle_label_of(entry.is_unread);
        let faded = faded_of(entry.is_unread);
        let avatar_look = cn([
            Look::new().transition(Moves::OPACITY, 200, Curve::Default),
            faded,
        ]);
        let emphasis = emphasis_of(entry.is_unread);
        let own_emphasis_look = cn([emphasis_look(), emphasis]);
        let unread_note = unread_note_of(entry.is_unread);
        div()
            .look(row_look())
            .child(
                UnreadDot::new()
                    .look(Look::new().absolute().left_1p5().top(rems(1.4)))
                    .is_unread(entry.is_unread),
            )
            .child(SenderAvatar::new(entry.sender, entry.kind).look(avatar_look))
            .child(
                html::button()
                    .look(open_look())
                    .on_click({
                        let entry_id = entry_id;
                        move |_| on_open.call(entry_id)
                    })
                    .child(
                        html::inline()
                            .look(
                                Look::new()
                                    .text_color(theme().muted_foreground)
                                    .block()
                                    .text_size(px(13.0))
                                    .line_height(rems(1.25)),
                            )
                            .child(
                                div()
                                    .look(own_emphasis_look.clone())
                                    .child(entry.sender.name),
                            )
                            .child(format!(" {} ", entry.verb))
                            .child(div().look(own_emphasis_look).child(entry.target))
                            .when_some(entry.suffix, |parent, suffix| parent.child(suffix)),
                    )
                    .when_some(entry.excerpt, |parent, excerpt| {
                        parent.child(
                            div()
                                .look(
                                    Look::new()
                                        .text_color(theme().muted_foreground)
                                        .mt_0p5()
                                        .block()
                                        .text_xs()
                                        .line_height(rems(1.0)),
                                )
                                .child(excerpt),
                        )
                    })
                    .child(
                        div()
                            .look(Look::new().sr_only())
                            .child(format!(", {}{unread_note}", entry.age)),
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
                            .look(age_look())
                            .data("aria-hidden", true)
                            .child(entry.age),
                    )
                    .child(
                        div().look(actions_look()).child(
                            Tooltip::new()
                                .child(
                                    TooltipTrigger::new()
                                        .look(row_action_look())
                                        .plain(true)
                                        .aria_label(read_label)
                                        .on_click(move |_| on_toggle_read.call(entry_id))
                                        .when(entry.is_unread, |parent| {
                                            parent.child(
                                                CheckIcon::new().look(Look::new().size_3p5()),
                                            )
                                        })
                                        .when(!entry.is_unread, |parent| {
                                            parent
                                                .child(MailIcon::new().look(Look::new().size_3p5()))
                                        }),
                                )
                                .child(TooltipContent::new().child(read_label)),
                        ),
                    ),
            )
    }
}

pub struct Notification23 {
    key: Key,
}

component!(Notification23);
ndekoui_gpui::default_new!(Notification23);

#[allow(dead_code)]
impl Notification23 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Notification23 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let entries = use_signal(window, cx, || ENTRIES.to_vec());
        let unread_count = unread_count_of(&entries.read());
        let has_unread = unread_count > 0;
        let open = {
            let entries = entries.clone();
            move |entry_id: &'static str| {
                let next = with_read(&entries.peek(), entry_id, false);
                entries.set(next);
            }
        };
        let toggle_read = {
            let entries = entries.clone();
            move |entry_id: &'static str| {
                let is_unread = is_unread_in(&entries.peek(), entry_id);
                let next = with_read(&entries.peek(), entry_id, !is_unread);
                entries.set(next);
            }
        };
        let mark_all_read = {
            let entries = entries.clone();
            move |_| {
                let next = all_read(&entries.peek());
                entries.set(next);
            }
        };
        div()
            .look(panel_look())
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
                            .look(Look::new().flex().items_baseline().gap_2())
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .text_size(px(13.0))
                                            .line_height(relative(1.0))
                                            .font_weight(FontWeight::SEMIBOLD),
                                    )
                                    .child("Inbox"),
                            )
                            .child(
                                SlidingCount::new(unread_label_of)
                                    .look(
                                        Look::new()
                                            .text_color(theme().muted_foreground)
                                            .text_xs()
                                            .line_height(rems(1.0)),
                                    )
                                    .value(unread_count),
                            ),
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
                div()
                    .look(Look::new().px_1p5().pb_1p5())
                    .role(Role::List)
                    .aria_label("Notifications")
                    .children(entries().into_iter().map(|entry| {
                        InboxRow::new(entry)
                            .key(entry.id)
                            .on_open(open)
                            .on_toggle_read(toggle_read)
                    })),
            )
    }
}
