use dioxus::prelude::*;
use ndekoui_dioxus::icons::{
    ArchiveIcon, ArrowLeftIcon, ArrowRightIcon, ArrowUpRightIcon, CheckIcon, InboxIcon, MailIcon,
    SendIcon,
};
use ndekoui_dioxus::motion::{
    PresenceMode, PresenceMotion, PresenceRow, Target, Transition, use_presence_list,
    use_row_presence, use_swap,
};
use ndekoui_dioxus::{cn, use_id, use_prefers_reduced_motion};

use crate::components::lib::motion_presets::EASE_OUT_STRONG;
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant, button_variants};
use crate::components::ui::textarea::Textarea;
use crate::components::ui::tooltip::{Tooltip, TooltipContent, TooltipTrigger};

use super::Reply;
use super::data::{InboxItem, NotificationKind, Person, StatusId, YOU};
use super::glyphs::{IssueTypeGem, PersonAvatar, SenderAvatar, StatusChip};
use super::motion_parts::{Swap, row_collapse_of};

const PANE_FADE_TRANSITION: Transition = Transition::tween(0.14, EASE_OUT_STRONG);

const PANE_HIDDEN: Target = Target {
    opacity: Some(0.0),
    ..Target::NONE
};

const PANE_FADE: PresenceMotion = PresenceMotion {
    initial: PANE_HIDDEN,
    animate: Target {
        opacity: Some(1.0),
        ..Target::NONE
    },
    exit: PANE_HIDDEN,
    transition: PANE_FADE_TRANSITION,
    delay: 0.0,
    exit_transition: PANE_FADE_TRANSITION,
    exit_delay: 0.0,
};

fn event_of(kind: NotificationKind) -> &'static str {
    match kind {
        NotificationKind::Mention { .. } => "mentioned you",
        NotificationKind::Comment { .. } => "commented",
        NotificationKind::Assigned { .. } => "assigned this task to you",
        NotificationKind::Status { .. } => "changed the status",
    }
}

fn read_label_of(is_unread: bool) -> &'static str {
    if is_unread {
        return "Mark as read";
    }
    "Mark as unread"
}

fn first_name_of(name: &'static str) -> &'static str {
    let Some((first_name, _)) = name.split_once(' ') else {
        return name;
    };
    first_name
}

fn is_send_key(event: &KeyboardEvent) -> bool {
    let is_enter = event.key() == Key::Enter;
    let modifiers = event.modifiers();
    let has_modifier = modifiers.meta() || modifiers.ctrl();
    is_enter && has_modifier
}

fn replies_of(replies: &[Reply], item_id: &str) -> Vec<Reply> {
    let of_item = replies.iter().filter(|reply| reply.item_id == item_id);
    of_item.cloned().collect()
}

fn key_of_reply(reply: &Reply) -> usize {
    reply.number
}

fn key_of_item(item: &InboxItem) -> &'static str {
    item.id
}

/// One of your replies under the notification, folding open as it arrives.
#[component]
fn ReplyRow(reply: Reply, presence: PresenceRow) -> Element {
    let should_reduce_motion = use_prefers_reduced_motion();
    let motion = row_collapse_of(should_reduce_motion());
    let presence = use_row_presence(presence, motion);
    rsx! {
        li {
            class: "overflow-hidden",
            style: presence.style(),
            "data-ndekoui-presence": presence.mark(),
            onmounted: move |event| presence.on_mounted(event),
            div { class: "flex items-start gap-3 pb-4",
                PersonAvatar { person: YOU }
                div { class: "min-w-0",
                    p { class: "text-xs",
                        span { class: "font-medium", "{YOU.name}" }
                        span { class: "text-muted-foreground", " · now" }
                    }
                    p { class: "mt-0.5 text-[13px] leading-5 whitespace-pre-wrap",
                        "{reply.text}"
                    }
                }
            }
        }
    }
}

/// The message of a mention or a comment, your replies under it and a
/// field to answer; Cmd or Ctrl and Enter sends.
#[component]
fn ReplyThread(
    item_id: &'static str,
    quote: &'static str,
    sender_name: &'static str,
    replies: Vec<Reply>,
    on_reply: EventHandler<(&'static str, String)>,
) -> Element {
    let field_id = use_id();
    let mut draft = use_signal(String::new);
    let trimmed = draft.read().trim().to_string();
    let can_send = !trimmed.is_empty();
    let placeholder = format!("Reply to {}", first_name_of(sender_name));
    let thread = replies_of(&replies, item_id);
    let list = use_presence_list(&thread, key_of_reply, PresenceMode::Sync);
    let rows = list.rows();
    let mut submit = move || {
        let trimmed = draft.peek().trim().to_string();
        if trimmed.is_empty() {
            return;
        }
        on_reply.call((item_id, trimmed));
        draft.set(String::new());
    };
    let handle_submit = move |event: FormEvent| {
        event.prevent_default();
        submit();
    };
    let send_on_shortcut = move |event: KeyboardEvent| {
        if !is_send_key(&event) {
            return;
        }
        event.prevent_default();
        submit();
    };
    rsx! {
        div { class: "flex flex-col gap-4",
            blockquote { class: "bg-foreground/[0.025] hairline-ring ring-border rounded-xl px-4 py-3 text-[13px] leading-6",
                "{quote}"
            }
            ul { aria_label: "Your replies", class: "flex flex-col",
                for row in rows {
                    ReplyRow {
                        key: "{row.key}",
                        reply: row.item,
                        presence: row.presence,
                    }
                }
            }
            form { onsubmit: handle_submit, class: "flex flex-col gap-2",
                label { r#for: "{field_id}", class: "sr-only", "{placeholder}" }
                Textarea {
                    id: "{field_id}",
                    value: draft(),
                    on_value_change: move |text: String| draft.set(text),
                    onkeydown: send_on_shortcut,
                    placeholder: "{placeholder}",
                    rows: "2",
                    class: "min-h-16 resize-none",
                }
                div { class: "flex justify-end",
                    Button {
                        r#type: "submit",
                        size: ButtonSize::Sm,
                        disabled: !can_send,
                        SendIcon {}
                        "Reply"
                    }
                }
            }
        }
    }
}

/// The facts of a task assigned to you.
#[component]
fn AssignmentFacts(
    due: &'static str,
    estimate: &'static str,
    status: StatusId,
    sender: Person,
) -> Element {
    rsx! {
        dl { class: "grid grid-cols-[7rem_minmax(0,1fr)] gap-y-3 text-[13px]",
            dt { class: "text-muted-foreground", "Status" }
            dd {
                StatusChip { status }
            }
            dt { class: "text-muted-foreground", "Due" }
            dd { "{due}" }
            dt { class: "text-muted-foreground", "Estimate" }
            dd { class: "tabular-nums", "{estimate}" }
            dt { class: "text-muted-foreground", "Assigned by" }
            dd { class: "flex items-center gap-2",
                PersonAvatar { person: sender, class: "size-5 text-[9px]" }
                "{sender.name}"
            }
        }
    }
}

/// The status a task left and the one it reached.
#[component]
fn StatusChange(from: StatusId, to: StatusId) -> Element {
    rsx! {
        p { class: "flex flex-wrap items-center gap-2",
            StatusChip { status: from }
            ArrowRightIcon { class: "text-muted-foreground size-3.5" }
            span { class: "sr-only", "to" }
            StatusChip { status: to }
        }
    }
}

fn kind_view_of(
    item: InboxItem,
    replies: Vec<Reply>,
    on_reply: EventHandler<(&'static str, String)>,
) -> Element {
    match item.kind {
        NotificationKind::Mention { quote } | NotificationKind::Comment { quote } => rsx! {
            ReplyThread {
                item_id: item.id,
                quote,
                sender_name: item.sender.name,
                replies,
                on_reply,
            }
        },
        NotificationKind::Assigned {
            due,
            estimate,
            status,
        } => rsx! {
            AssignmentFacts {
                due,
                estimate,
                status,
                sender: item.sender,
            }
        },
        NotificationKind::Status { from, to } => rsx! {
            StatusChange { from, to }
        },
    }
}

/// What a notification is about: the task, who did what and when, then the
/// message, the assignment or the status change. It fades in place of the
/// one shown before.
#[component]
fn DetailBody(
    item: InboxItem,
    presence: PresenceRow,
    replies: Vec<Reply>,
    on_reply: EventHandler<(&'static str, String)>,
) -> Element {
    let presence = use_row_presence(presence, PANE_FADE);
    let event = event_of(item.kind);
    let kind_view = kind_view_of(item, replies, on_reply);
    rsx! {
        div {
            class: "mx-auto w-full max-w-xl px-4 pt-2 pb-8 md:px-8",
            style: presence.style(),
            "data-ndekoui-pop": presence.pop_id(),
            "data-ndekoui-presence": presence.mark(),
            onmounted: move |event| presence.on_mounted(event),
            div { class: "flex flex-col gap-5",
                div {
                    h2 { class: "text-lg font-semibold text-balance", "{item.task.title}" }
                    p { class: "text-muted-foreground mt-1 text-xs",
                        "{item.task.project} · {item.task.key}"
                    }
                }
                div { class: "flex items-center gap-3",
                    SenderAvatar { person: item.sender, kind: item.kind }
                    p { class: "text-muted-foreground text-[13px]",
                        span { class: "text-foreground font-medium", "{item.sender.name}" }
                        " {event}"
                        span { class: "tabular-nums", " · {item.time}" }
                    }
                }
                {kind_view}
            }
        }
    }
}

/// The bodies of the notification shown and of the one it replaces, the
/// old one fading out where it stood.
#[component]
fn DetailBodies(
    item: InboxItem,
    replies: Vec<Reply>,
    on_reply: EventHandler<(&'static str, String)>,
) -> Element {
    let list = use_swap(&item, key_of_item);
    let rows = list.rows();
    rsx! {
        div { class: "relative min-h-0 flex-1 overflow-y-auto",
            for row in rows {
                DetailBody {
                    key: "{row.key}",
                    item: row.item,
                    presence: row.presence,
                    replies: replies.clone(),
                    on_reply,
                }
            }
        }
    }
}

/// The pane says this when no notification is selected.
#[component]
fn NothingSelected() -> Element {
    rsx! {
        div { class: "flex h-full flex-col items-center justify-center px-6 text-center",
            span { class: "keycap-3d text-muted-foreground flex size-9 items-center justify-center rounded-lg",
                InboxIcon {}
            }
            p { class: "mt-3 text-sm font-medium", "Nothing selected" }
            p { class: "text-muted-foreground mt-1 max-w-60 text-[13px] text-balance",
                "Pick a notification to read it here, or press the arrows in the list"
            }
        }
    }
}

/// The selected notification: back to the list on a phone, read and
/// archive actions, a link to the task, and its body; or a note when none
/// is selected.
#[component]
pub fn NotificationDetail(
    item: Option<InboxItem>,
    replies: Vec<Reply>,
    on_back: EventHandler<()>,
    on_toggle_read: EventHandler<&'static str>,
    on_archive: EventHandler<&'static str>,
    on_reply: EventHandler<(&'static str, String)>,
) -> Element {
    let Some(item) = item else {
        return rsx! {
            NothingSelected {}
        };
    };
    let item_id = item.id;
    let read_label = read_label_of(item.is_unread);
    let look = button_variants(ButtonVariant::Ghost, ButtonSize::IconSm);
    let action_class = cn(&[look.as_str(), "text-muted-foreground"]);
    let read_class = action_class.clone();
    rsx! {
        div { class: "flex h-full min-h-0 flex-col",
            div { class: "flex h-12 shrink-0 items-center gap-1 px-3 md:px-5",
                Button {
                    variant: ButtonVariant::Ghost,
                    size: ButtonSize::IconSm,
                    aria_label: "Back to the inbox",
                    onclick: move |_| on_back.call(()),
                    class: "text-muted-foreground -ms-1 md:hidden",
                    ArrowLeftIcon {}
                }
                span { class: "flex min-w-0 items-center gap-1.5 text-xs",
                    IssueTypeGem { issue_type: item.task.issue_type }
                    span { class: "text-muted-foreground tabular-nums", "{item.task.key}" }
                }
                div { class: "ms-auto flex items-center gap-1",
                    Tooltip {
                        TooltipTrigger {
                            class: read_class,
                            onclick: move |_| on_toggle_read.call(item_id),
                            aria_label: read_label,
                            Swap { swap_key: "{item.is_unread}",
                                if item.is_unread {
                                    CheckIcon {}
                                }
                                if !item.is_unread {
                                    MailIcon {}
                                }
                            }
                        }
                        TooltipContent { "{read_label}" }
                    }
                    Tooltip {
                        TooltipTrigger {
                            class: action_class,
                            onclick: move |_| on_archive.call(item_id),
                            aria_label: "Archive",
                            ArchiveIcon {}
                        }
                        TooltipContent { "Archive" }
                    }
                    Button {
                        size: ButtonSize::Sm,
                        variant: ButtonVariant::Outline,
                        href: "#",
                        class: "ms-1",
                        "Open task"
                        ArrowUpRightIcon {}
                    }
                }
            }
            DetailBodies { item, replies, on_reply }
        }
    }
}
