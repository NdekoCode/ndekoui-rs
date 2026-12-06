use leptos::prelude::*;
use ndekoui_leptos::icons::{CheckCheckIcon, CheckIcon, MailIcon};
use ndekoui_leptos::{cn, use_id};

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

const ROW_ACTION: &str = "relative z-10 inline-flex size-6 cursor-pointer items-center justify-center rounded-md text-muted-foreground outline-none transition-colors duration-150 hover:bg-foreground/5 hover:text-foreground focus-visible:ring-[3px] focus-visible:ring-ring/25";

const ROW: &str = "group/row hover:bg-foreground/[0.03] focus-within:bg-foreground/[0.03] relative flex items-start gap-3 rounded-lg py-2.5 ps-4 pe-2.5 transition-colors duration-150";

const OPEN: &str = "focus-visible:after:ring-ring/25 min-w-0 flex-1 cursor-pointer text-left outline-none after:absolute after:inset-0 after:rounded-lg focus-visible:after:ring-[3px]";

const AGE: &str = "text-muted-foreground text-xs tabular-nums transition-opacity duration-150 group-focus-within/row:opacity-0 group-hover/row:opacity-0 pointer-coarse:hidden";

const ACTIONS: &str = "absolute end-0 flex opacity-0 transition-opacity duration-150 group-focus-within/row:opacity-100 group-hover/row:opacity-100 pointer-coarse:static pointer-coarse:opacity-100";

const EMPHASIS: &str = "font-medium transition-colors duration-200";

const PANEL: &str = "bg-card hairline-ring ring-border w-full max-w-[26rem] rounded-xl shadow-[0_1px_2px_rgb(0_0_0/0.04)]";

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

fn emphasis_of(is_unread: bool) -> &'static str {
    if is_unread {
        return "text-foreground";
    }
    "text-muted-foreground"
}

fn faded_of(is_unread: bool) -> &'static str {
    if is_unread {
        return "";
    }
    "opacity-70"
}

/// One notification: opening it reads it, and its action marks it read or
/// unread again.
#[component]
fn InboxRow(
    entry: InboxEntry,
    is_unread: Signal<bool>,
    on_open: Callback<&'static str>,
    on_toggle_read: Callback<&'static str>,
) -> impl IntoView {
    let entry_id = entry.id;
    let read_label = move || read_toggle_label_of(is_unread.get());
    let avatar_class = Signal::derive(move || {
        let faded = faded_of(is_unread.get());
        cn(&["transition-opacity duration-200", faded])
    });
    let emphasis_class = move || {
        let emphasis = emphasis_of(is_unread.get());
        cn(&[EMPHASIS, emphasis])
    };
    let unread_note = move || is_unread.get().then_some(", unread");
    let excerpt = entry.excerpt.map(|excerpt| {
        view! {
            <span class="text-muted-foreground mt-0.5 line-clamp-1 block text-xs">{excerpt}</span>
        }
    });
    let toggle_read = Callback::new(move |_| on_toggle_read.run(entry_id));
    view! {
        <li class=ROW>
            <UnreadDot is_unread=is_unread class="absolute start-1.5 top-[1.4rem]" />
            <SenderAvatar person=entry.sender kind=entry.kind class=avatar_class />
            <button type="button" on:click=move |_| on_open.run(entry_id) class=OPEN>
                <span class="text-muted-foreground block text-[13px] leading-5">
                    <span class=emphasis_class>{entry.sender.name}</span>
                    " "
                    {entry.verb}
                    " "
                    <span class=emphasis_class>{entry.target}</span>
                    {entry.suffix}
                </span>
                {excerpt}
                <span class="sr-only">", " {entry.age} {unread_note}</span>
            </button>
            <span class="relative flex h-5 shrink-0 items-center">
                <span aria-hidden="true" class=AGE>
                    {entry.age}
                </span>
                <span class=ACTIONS>
                    <Tooltip>
                        <TooltipTrigger
                            plain=true
                            attr:aria-label=read_label
                            on_click=toggle_read
                            class=ROW_ACTION
                        >
                            <Show when=move || is_unread.get()>
                                <CheckIcon class="size-3.5" />
                            </Show>
                            <Show when=move || !is_unread.get()>
                                <MailIcon class="size-3.5" />
                            </Show>
                        </TooltipTrigger>
                        <TooltipContent>{read_label}</TooltipContent>
                    </Tooltip>
                </span>
            </span>
        </li>
    }
}

/// An inbox whose unread count slides as notifications are read.
#[component]
pub fn Notification23() -> impl IntoView {
    let title_id = use_id();
    let labelled_by = title_id.clone();
    let entries = RwSignal::new(ENTRIES.to_vec());
    let unread_count = Signal::derive(move || entries.with(|all| unread_count_of(all)));
    let has_no_unread = Signal::derive(move || unread_count.get() == 0);
    let open = Callback::new(move |entry_id: &'static str| {
        entries.update(|current| *current = with_read(current, entry_id, false));
    });
    let toggle_read = Callback::new(move |entry_id: &'static str| {
        entries.update(|current| {
            let is_unread = is_unread_in(current, entry_id);
            *current = with_read(current, entry_id, !is_unread);
        });
    });
    let mark_all_read = move |_| entries.update(|current| *current = all_read(current));
    view! {
        <section aria-labelledby=labelled_by class=PANEL>
            <header class="flex h-11 items-center justify-between gap-2 ps-4 pe-2">
                <div class="flex items-baseline gap-2">
                    <h3 id=title_id class="text-[13px] leading-none font-semibold">
                        "Inbox"
                    </h3>
                    <SlidingCount
                        value=unread_count
                        format=unread_label_of
                        class="text-muted-foreground text-xs"
                    />
                </div>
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
            </header>
            <ul aria-label="Notifications" class="px-1.5 pb-1.5">
                // The rows never change order, only their read state.
                <For each=move || ENTRIES key=|entry| entry.id let:entry>
                    <InboxRow
                        entry=entry
                        is_unread=Signal::derive(move || entries.with(|all| is_unread_in(all, entry.id)))
                        on_open=open
                        on_toggle_read=toggle_read
                    />
                </For>
            </ul>
        </section>
    }
}
