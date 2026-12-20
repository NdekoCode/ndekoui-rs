use dioxus::prelude::*;
use ndekoui_dioxus::icons::{CheckIcon, CircleXIcon, ImageIcon, InboxIcon, MenuIcon};
use ndekoui_dioxus::motion::{PresenceMode, PresenceRow, use_presence_list, use_row_presence};
use ndekoui_dioxus::use_prefers_reduced_motion;

use crate::components::hooks::use_follow_bottom::{FollowBottomOptions, use_follow_bottom};
use crate::components::lib::motion_presets::row_presence_of;
use crate::components::ui::avatar::Avatar;
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::replay_button::ReplayButton;

use super::data::{ME_NAME, REFUND, Ticket, TicketStatus};
use super::session::{OpenTicket, RefundStatus, TicketLive};
use super::ticket_list::{PriorityBars, StatusBadge};

const CUSTOMER_BUBBLE: &str =
    "bg-foreground/[0.06] rounded-2xl rounded-es-md px-3.5 py-2 text-sm leading-relaxed";

const REPLY_BUBBLE: &str = "bg-card hairline-ring ring-border dark:bg-foreground/[0.04] max-w-[85%] rounded-2xl rounded-ee-md px-3.5 py-2 text-sm leading-relaxed whitespace-pre-line shadow-[0_1px_2px_rgb(0_0_0/0.04)]";

const EVENT_LINE: &str =
    "text-muted-foreground flex items-center justify-center gap-1.5 pb-4 text-center text-xs";

/// What the conversation shows under the customer's message, each entering
/// and leaving as a row.
#[derive(Clone, Debug, PartialEq)]
enum MessageEntry {
    Refund(RefundStatus),
    Reply(String),
    Solved,
}

fn is_refund_settled(refund: RefundStatus) -> bool {
    let is_issued = refund == RefundStatus::Issued;
    let is_denied = refund == RefundStatus::Denied;
    is_issued || is_denied
}

/// The rows under the customer's message, each with the key React gives it.
fn entries_of(live: &TicketLive, refund: RefundStatus) -> Vec<(String, MessageEntry)> {
    let mut entries = Vec::new();
    if is_refund_settled(refund) {
        let entry = MessageEntry::Refund(refund);
        entries.push(("refund".to_string(), entry));
    }
    for (index, reply) in live.sent_replies.iter().enumerate() {
        let entry = MessageEntry::Reply(reply.clone());
        entries.push((format!("reply-{index}"), entry));
    }
    if live.status == TicketStatus::Solved {
        entries.push(("solved".to_string(), MessageEntry::Solved));
    }
    entries
}

fn entry_key_of(entry: &(String, MessageEntry)) -> String {
    entry.0.clone()
}

fn row_class_of(entry: &MessageEntry) -> &'static str {
    if let MessageEntry::Reply(_) = entry {
        return "-mx-1 overflow-hidden px-1";
    }
    "overflow-hidden"
}

#[component]
fn PersonAvatar(name: &'static str) -> Element {
    rsx! {
        Avatar { class: "size-7 shrink-0", seed: name }
    }
}

#[component]
fn CustomerBubble(ticket: &'static Ticket) -> Element {
    rsx! {
        div { class: "flex items-end gap-2 pb-4",
            PersonAvatar { name: ticket.customer.name }
            div { class: "flex max-w-[85%] flex-col gap-1.5",
                p { class: CUSTOMER_BUBBLE, "{ticket.message}" }
                if let Some(name) = ticket.attachment {
                    span { class: "bg-foreground/[0.04] text-muted-foreground flex h-7 w-fit items-center gap-1.5 rounded-lg px-2 text-xs",
                        ImageIcon { class: "size-3.5" }
                        "{name}"
                    }
                }
            }
        }
    }
}

#[component]
fn ReplyBubble(text: String) -> Element {
    rsx! {
        div { class: "flex items-end justify-end gap-2 pb-4",
            p { class: REPLY_BUBBLE, "{text}" }
            PersonAvatar { name: ME_NAME }
        }
    }
}

fn refund_line(status: RefundStatus) -> Element {
    if status == RefundStatus::Issued {
        let line = format!("Refund of {} issued to {}", REFUND.amount, REFUND.card);
        return rsx! {
            p { class: EVENT_LINE,
                CheckIcon { class: "text-success-foreground size-3.5" }
                "{line}"
            }
        };
    }
    rsx! {
        p { class: EVENT_LINE,
            CircleXIcon { class: "size-3.5" }
            "No refund was issued"
        }
    }
}

fn entry_view(entry: MessageEntry) -> Element {
    match entry {
        MessageEntry::Refund(status) => refund_line(status),
        MessageEntry::Reply(text) => rsx! {
            ReplyBubble { text }
        },
        MessageEntry::Solved => rsx! {
            p { class: EVENT_LINE,
                CheckIcon { class: "text-success-foreground size-3.5" }
                "Marked as solved"
            }
        },
    }
}

#[component]
fn MessageRow(entry: MessageEntry, presence: PresenceRow) -> Element {
    let should_reduce_motion = use_prefers_reduced_motion();
    let motion = row_presence_of(should_reduce_motion());
    let presence = use_row_presence(presence, motion);
    let row_class = row_class_of(&entry);

    rsx! {
        div {
            class: row_class,
            style: presence.style(),
            "data-ndekoui-presence": presence.mark(),
            onmounted: move |event| presence.on_mounted(event),
            {entry_view(entry)}
        }
    }
}

#[component]
pub fn ConversationHeader(
    #[props(!optional)] open: Option<OpenTicket>,
    can_replay: bool,
    on_replay: EventHandler<()>,
    on_open_list: EventHandler<()>,
    on_open_copilot: EventHandler<()>,
) -> Element {
    rsx! {
        header { class: "flex h-14 shrink-0 items-center gap-2.5 px-3 @2xl:px-4",
            Button {
                r#type: "button",
                variant: ButtonVariant::Ghost,
                size: ButtonSize::IconSm,
                "data-sheet-open": "list",
                aria_label: "Open the ticket list",
                aria_haspopup: "dialog",
                onclick: move |_| on_open_list.call(()),
                class: "text-muted-foreground @4xl:hidden",
                MenuIcon {}
            }
            if open.is_none() {
                h1 { class: "min-w-0 flex-1 truncate text-sm font-medium", "Inbox" }
            }
            if let Some(open) = open {
                div { class: "flex min-w-0 flex-1 flex-col leading-tight",
                    h1 { class: "truncate text-sm font-medium", "{open.ticket.subject}" }
                    p { class: "text-muted-foreground truncate text-xs",
                        "{open.ticket.customer.name}"
                    }
                }
                span { class: "hidden @sm:inline-flex",
                    PriorityBars { priority: open.ticket.priority }
                }
                StatusBadge { status: open.live.status }
            }
            ReplayButton { is_shown: can_replay, on_replay, label: "Replay" }
            Button {
                r#type: "button",
                variant: ButtonVariant::Outline,
                size: ButtonSize::Sm,
                "data-sheet-open": "copilot",
                aria_haspopup: "dialog",
                onclick: move |_| on_open_copilot.call(()),
                class: "@2xl:hidden",
                "Copilot"
            }
        }
    }
}

#[component]
fn EmptyConversation() -> Element {
    rsx! {
        div { class: "m-auto flex max-w-xs flex-col items-center gap-3 px-4 text-center",
            span {
                "aria-hidden": "true",
                class: "keycap-3d text-muted-foreground inline-flex size-10 items-center justify-center rounded-lg",
                InboxIcon { class: "size-5" }
            }
            p { class: "text-sm font-medium", "Pick a ticket" }
            p { class: "text-muted-foreground text-[13px] leading-relaxed",
                "The copilot reads it, looks up the customer and drafts a reply you can insert, edit or discard."
            }
        }
    }
}

/// The refund belongs to one ticket: on any other, `refund` is `None` and
/// no line about it shows.
#[component]
fn Messages(ticket: &'static Ticket, live: TicketLive, refund: RefundStatus) -> Element {
    let follow = use_follow_bottom(FollowBottomOptions::default());
    let entries = entries_of(&live, refund);
    let list = use_presence_list(&entries, entry_key_of, PresenceMode::Sync);
    let rows = list.rows();

    rsx! {
        div {
            onmounted: move |event| follow.on_mounted(event),
            onscroll: move |event| follow.update_pinned(event),
            class: "min-h-24 flex-1 overflow-y-auto",
            div {
                class: "mx-auto flex w-full max-w-2xl flex-col px-4 pt-4",
                onresize: move |_| follow.follow(),
                CustomerBubble { ticket }
                for row in rows {
                    MessageRow {
                        key: "{row.key}",
                        entry: row.item.1,
                        presence: row.presence,
                    }
                }
            }
        }
    }
}

/// Drawn again for each ticket, so opening another one swaps the messages
/// without replaying their entrance.
#[component]
pub fn Conversation(#[props(!optional)] open: Option<OpenTicket>, refund: RefundStatus) -> Element {
    let Some(open) = open else {
        return rsx! {
            div { class: "flex min-h-0 flex-1", EmptyConversation {} }
        };
    };

    rsx! {
        for id in [open.id] {
            Messages {
                key: "{id}",
                ticket: open.ticket,
                live: open.live.clone(),
                refund,
            }
        }
    }
}
