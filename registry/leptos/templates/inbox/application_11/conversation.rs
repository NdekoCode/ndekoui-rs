use leptos::ev;
use leptos::prelude::*;
use ndekoui_leptos::icons::{CheckIcon, CircleXIcon, ImageIcon, InboxIcon, MenuIcon};
use ndekoui_leptos::motion::{PresenceMode, PresenceRow, use_presence_list, use_row_presence};
use ndekoui_leptos::use_prefers_reduced_motion;

use crate::components::hooks::use_follow_bottom::{FollowBottomOptions, use_follow_bottom};
use crate::components::lib::motion_presets::row_presence_of;
use crate::components::ui::avatar::Avatar;
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::replay_button::ReplayButton;

use super::data::{ME_NAME, REFUND, Ticket, TicketStatus, ticket_of};
use super::session::{OpenTicket, RefundStatus, TicketLive, live_of};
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

fn ticket_in(open: &Option<OpenTicket>) -> Option<&'static Ticket> {
    let open = open.as_ref()?;
    Some(open.ticket)
}

fn status_in(open: &Option<OpenTicket>) -> TicketStatus {
    let Some(open) = open else {
        return TicketStatus::Open;
    };
    open.live.status
}

fn row_class_of(entry: &MessageEntry) -> &'static str {
    if let MessageEntry::Reply(_) = entry {
        return "-mx-1 overflow-hidden px-1";
    }
    "overflow-hidden"
}

#[component]
fn PersonAvatar(name: &'static str) -> impl IntoView {
    view! { <Avatar class="size-7 shrink-0" seed=name /> }
}

#[component]
fn CustomerBubble(ticket: &'static Ticket) -> impl IntoView {
    let attachment = ticket.attachment.map(|name| {
        view! {
            <span class="bg-foreground/[0.04] text-muted-foreground flex h-7 w-fit items-center gap-1.5 rounded-lg px-2 text-xs">
                <ImageIcon class="size-3.5" />
                {name}
            </span>
        }
    });

    view! {
        <div class="flex items-end gap-2 pb-4">
            <PersonAvatar name=ticket.customer.name />
            <div class="flex max-w-[85%] flex-col gap-1.5">
                <p class=CUSTOMER_BUBBLE>{ticket.message}</p>
                {attachment}
            </div>
        </div>
    }
}

#[component]
fn ReplyBubble(text: String) -> impl IntoView {
    view! {
        <div class="flex items-end justify-end gap-2 pb-4">
            <p class=REPLY_BUBBLE>{text}</p>
            <PersonAvatar name=ME_NAME />
        </div>
    }
}

fn refund_line(status: RefundStatus) -> AnyView {
    if status == RefundStatus::Issued {
        let line = format!("Refund of {} issued to {}", REFUND.amount, REFUND.card);
        return view! {
            <p class=EVENT_LINE>
                <CheckIcon class="text-success-foreground size-3.5" />
                {line}
            </p>
        }
        .into_any();
    }
    view! {
        <p class=EVENT_LINE>
            <CircleXIcon class="size-3.5" />
            "No refund was issued"
        </p>
    }
    .into_any()
}

fn entry_view(entry: MessageEntry) -> AnyView {
    match entry {
        MessageEntry::Refund(status) => refund_line(status),
        MessageEntry::Reply(text) => view! { <ReplyBubble text=text /> }.into_any(),
        MessageEntry::Solved => view! {
            <p class=EVENT_LINE>
                <CheckIcon class="text-success-foreground size-3.5" />
                "Marked as solved"
            </p>
        }
        .into_any(),
    }
}

#[component]
fn MessageRow(entry: MessageEntry, presence: PresenceRow) -> impl IntoView {
    let should_reduce_motion = use_prefers_reduced_motion();
    let motion = Signal::derive(move || row_presence_of(should_reduce_motion.get()));
    let presence = use_row_presence(presence, motion);
    let row_class = row_class_of(&entry);

    view! {
        <div class=row_class style=move || presence.style() node_ref=presence.node()>
            {entry_view(entry)}
        </div>
    }
}

#[component]
pub fn ConversationHeader(
    #[prop(into)] open: Signal<Option<OpenTicket>>,
    #[prop(into)] can_replay: Signal<bool>,
    on_replay: Callback<()>,
    on_open_list: Callback<()>,
    on_open_copilot: Callback<()>,
) -> impl IntoView {
    let ticket = Memo::new(move |_| open.with(ticket_in));
    let status = Memo::new(move |_| open.with(status_in));
    let has_open = move || ticket.with(Option::is_some);
    let heading = move || {
        let ticket = ticket.get()?;
        let view = view! {
            <div class="flex min-w-0 flex-1 flex-col leading-tight">
                <h1 class="truncate text-sm font-medium">{ticket.subject}</h1>
                <p class="text-muted-foreground truncate text-xs">{ticket.customer.name}</p>
            </div>
            <span class="hidden @sm:inline-flex">
                <PriorityBars priority=ticket.priority />
            </span>
        };
        Some(view)
    };

    view! {
        <header class="flex h-14 shrink-0 items-center gap-2.5 px-3 @2xl:px-4">
            <Button
                r#type="button"
                variant=ButtonVariant::Ghost
                size=ButtonSize::IconSm
                attr:data-sheet-open="list"
                attr:aria-label="Open the ticket list"
                attr:aria-haspopup="dialog"
                on_click=move |_: ev::MouseEvent| on_open_list.run(())
                class="text-muted-foreground @4xl:hidden"
            >
                <MenuIcon />
            </Button>
            <Show when=move || !has_open()>
                <h1 class="min-w-0 flex-1 truncate text-sm font-medium">"Inbox"</h1>
            </Show>
            {heading}
            <Show when=has_open>
                <StatusBadge status=status />
            </Show>
            <ReplayButton is_shown=can_replay on_replay=on_replay label="Replay" />
            <Button
                r#type="button"
                variant=ButtonVariant::Outline
                size=ButtonSize::Sm
                attr:data-sheet-open="copilot"
                attr:aria-haspopup="dialog"
                on_click=move |_: ev::MouseEvent| on_open_copilot.run(())
                class="@2xl:hidden"
            >
                "Copilot"
            </Button>
        </header>
    }
}

#[component]
fn EmptyConversation() -> impl IntoView {
    view! {
        <div class="m-auto flex max-w-xs flex-col items-center gap-3 px-4 text-center">
            <span
                aria-hidden="true"
                class="keycap-3d text-muted-foreground inline-flex size-10 items-center justify-center rounded-lg"
            >
                <InboxIcon class="size-5" />
            </span>
            <p class="text-sm font-medium">"Pick a ticket"</p>
            <p class="text-muted-foreground text-[13px] leading-relaxed">
                "The copilot reads it, looks up the customer and drafts a reply you can insert, edit or discard."
            </p>
        </div>
    }
}

/// The refund belongs to one ticket: on any other, `refund` is `None` and
/// no line about it shows.
#[component]
fn Messages(
    ticket: &'static Ticket,
    #[prop(into)] live: Signal<TicketLive>,
    #[prop(into)] refund: Signal<RefundStatus>,
) -> impl IntoView {
    let follow = use_follow_bottom(FollowBottomOptions::default());
    let entries = Signal::derive(move || {
        let current = refund.get();
        live.with(|live| entries_of(live, current))
    });
    let list = use_presence_list(entries, entry_key_of, PresenceMode::Sync);

    view! {
        <div
            node_ref=follow.scroller
            on:scroll=move |_| follow.update_pinned()
            class="min-h-24 flex-1 overflow-y-auto"
        >
            <div
                node_ref=follow.content.node()
                class="mx-auto flex w-full max-w-2xl flex-col px-4 pt-4"
            >
                <CustomerBubble ticket=ticket />
                <For each=move || list.rows() key=|row| row.key.clone() let:row>
                    <MessageRow entry=row.item.1 presence=row.presence />
                </For>
            </div>
        </div>
    }
}

/// Drawn again for each ticket, so opening another one swaps the messages
/// without replaying their entrance.
#[component]
pub fn Conversation(
    #[prop(into)] open_id: Signal<Option<&'static str>>,
    #[prop(into)] live: Signal<Vec<TicketLive>>,
    #[prop(into)] refund: Signal<RefundStatus>,
) -> impl IntoView {
    move || {
        let Some(id) = open_id.get() else {
            return view! {
                <div class="flex min-h-0 flex-1">
                    <EmptyConversation />
                </div>
            }
            .into_any();
        };
        let ticket = ticket_of(id);
        let ticket_live = Signal::derive(move || live.with(|live| live_of(live, id)));
        view! { <Messages ticket=ticket live=ticket_live refund=refund /> }.into_any()
    }
}
