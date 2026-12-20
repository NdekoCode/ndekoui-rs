use leptos::ev;
use leptos::prelude::*;
use ndekoui_leptos::icons::{
    ArchiveIcon, ArrowLeftIcon, ArrowRightIcon, ArrowUpRightIcon, CheckIcon, InboxIcon, MailIcon,
    SendIcon,
};
use ndekoui_leptos::motion::{
    PresenceMode, PresenceMotion, PresenceRow, Target, Transition, use_presence_list,
    use_row_presence, use_swap,
};
use ndekoui_leptos::{cn, use_id, use_prefers_reduced_motion};

use crate::components::lib::motion_presets::EASE_OUT_STRONG;
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant, button_variants};
use crate::components::ui::textarea::Textarea;
use crate::components::ui::tooltip::{Tooltip, TooltipContent, TooltipTrigger};

use super::Reply;
use super::data::{INBOX, InboxItem, NotificationKind, Person, StatusId, YOU};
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

fn read_glyph_of(is_unread: bool) -> AnyView {
    if is_unread {
        return view! { <CheckIcon /> }.into_any();
    }
    view! { <MailIcon /> }.into_any()
}

fn first_name_of(name: &'static str) -> &'static str {
    let Some((first_name, _)) = name.split_once(' ') else {
        return name;
    };
    first_name
}

fn is_send_key(event: &ev::KeyboardEvent) -> bool {
    let is_enter = event.key() == "Enter";
    let has_modifier = event.meta_key() || event.ctrl_key();
    is_enter && has_modifier
}

fn replies_of(replies: &[Reply], item_id: &str) -> Vec<Reply> {
    let of_item = replies.iter().filter(|reply| reply.item_id == item_id);
    of_item.cloned().collect()
}

/// The selected notification, or the last one shown while the pane goes
/// away with none selected.
fn kept_item_of(found: Option<InboxItem>, previous: Option<&InboxItem>) -> InboxItem {
    if let Some(item) = found {
        return item;
    }
    if let Some(item) = previous {
        return *item;
    }
    INBOX[0]
}

/// One of your replies under the notification, folding open as it arrives.
#[component]
fn ReplyRow(reply: Reply, presence: PresenceRow) -> impl IntoView {
    let should_reduce_motion = use_prefers_reduced_motion();
    let motion = Signal::derive(move || row_collapse_of(should_reduce_motion.get()));
    let presence = use_row_presence(presence, motion);
    view! {
        <li class="overflow-hidden" style=move || presence.style() node_ref=presence.node()>
            <div class="flex items-start gap-3 pb-4">
                <PersonAvatar person=YOU />
                <div class="min-w-0">
                    <p class="text-xs">
                        <span class="font-medium">{YOU.name}</span>
                        <span class="text-muted-foreground">" · now"</span>
                    </p>
                    <p class="mt-0.5 text-[13px] leading-5 whitespace-pre-wrap">{reply.text}</p>
                </div>
            </div>
        </li>
    }
}

/// The message of a mention or a comment, your replies under it and a
/// field to answer; Cmd or Ctrl and Enter sends.
#[component]
fn ReplyThread(
    item_id: &'static str,
    quote: &'static str,
    sender_name: &'static str,
    replies: Signal<Vec<Reply>>,
    on_reply: Callback<(&'static str, String)>,
) -> impl IntoView {
    let field_id = use_id();
    let label_for = field_id.clone();
    let draft = RwSignal::new(String::new());
    let trimmed = Signal::derive(move || draft.with(|text| text.trim().to_string()));
    let can_send = Signal::derive(move || trimmed.with(|text| !text.is_empty()));
    let cannot_send = Signal::derive(move || !can_send.get());
    let placeholder = format!("Reply to {}", first_name_of(sender_name));
    let label = placeholder.clone();
    let thread = Memo::new(move |_| replies.with(|all| replies_of(all, item_id)));
    let list = use_presence_list(thread, |reply: &Reply| reply.number, PresenceMode::Sync);
    let submit = move || {
        if !can_send.get_untracked() {
            return;
        }
        on_reply.run((item_id, trimmed.get_untracked()));
        draft.set(String::new());
    };
    let handle_submit = move |event: ev::SubmitEvent| {
        event.prevent_default();
        submit();
    };
    let send_on_shortcut = move |event: ev::KeyboardEvent| {
        if !is_send_key(&event) {
            return;
        }
        event.prevent_default();
        submit();
    };
    view! {
        <div class="flex flex-col gap-4">
            <blockquote class="bg-foreground/[0.025] hairline-ring ring-border rounded-xl px-4 py-3 text-[13px] leading-6">
                {quote}
            </blockquote>
            <ul aria-label="Your replies" class="flex flex-col">
                <For each=move || list.rows() key=|row| row.key let:row>
                    <ReplyRow reply=row.item presence=row.presence />
                </For>
            </ul>
            <form on:submit=handle_submit class="flex flex-col gap-2">
                <label for=label_for class="sr-only">
                    {label}
                </label>
                <Textarea
                    value=draft
                    on_value_change=move |text: String| draft.set(text)
                    on:keydown=send_on_shortcut
                    attr:id=field_id
                    attr:placeholder=placeholder
                    attr:rows=2
                    class="min-h-16 resize-none"
                />
                <div class="flex justify-end">
                    <Button r#type="submit" size=ButtonSize::Sm disabled=cannot_send>
                        <SendIcon />
                        "Reply"
                    </Button>
                </div>
            </form>
        </div>
    }
}

/// The facts of a task assigned to you.
#[component]
fn AssignmentFacts(
    due: &'static str,
    estimate: &'static str,
    status: StatusId,
    sender: Person,
) -> impl IntoView {
    view! {
        <dl class="grid grid-cols-[7rem_minmax(0,1fr)] gap-y-3 text-[13px]">
            <dt class="text-muted-foreground">"Status"</dt>
            <dd>
                <StatusChip status=status />
            </dd>
            <dt class="text-muted-foreground">"Due"</dt>
            <dd>{due}</dd>
            <dt class="text-muted-foreground">"Estimate"</dt>
            <dd class="tabular-nums">{estimate}</dd>
            <dt class="text-muted-foreground">"Assigned by"</dt>
            <dd class="flex items-center gap-2">
                <PersonAvatar person=sender class="size-5 text-[9px]" />
                {sender.name}
            </dd>
        </dl>
    }
}

/// The status a task left and the one it reached.
#[component]
fn StatusChange(from: StatusId, to: StatusId) -> impl IntoView {
    view! {
        <p class="flex flex-wrap items-center gap-2">
            <StatusChip status=from />
            <ArrowRightIcon class="text-muted-foreground size-3.5" />
            <span class="sr-only">"to"</span>
            <StatusChip status=to />
        </p>
    }
}

fn kind_view_of(
    item: InboxItem,
    replies: Signal<Vec<Reply>>,
    on_reply: Callback<(&'static str, String)>,
) -> AnyView {
    match item.kind {
        NotificationKind::Mention { quote } | NotificationKind::Comment { quote } => view! {
            <ReplyThread
                item_id=item.id
                quote=quote
                sender_name=item.sender.name
                replies=replies
                on_reply=on_reply
            />
        }
        .into_any(),
        NotificationKind::Assigned {
            due,
            estimate,
            status,
        } => view! {
            <AssignmentFacts due=due estimate=estimate status=status sender=item.sender />
        }
        .into_any(),
        NotificationKind::Status { from, to } => {
            view! { <StatusChange from=from to=to /> }.into_any()
        }
    }
}

/// What a notification is about: the task, who did what and when, then the
/// message, the assignment or the status change. It fades in place of the
/// one shown before.
#[component]
fn DetailBody(
    item: InboxItem,
    presence: PresenceRow,
    replies: Signal<Vec<Reply>>,
    on_reply: Callback<(&'static str, String)>,
) -> impl IntoView {
    let presence = use_row_presence(presence, PANE_FADE);
    let event = event_of(item.kind);
    let kind_view = kind_view_of(item, replies, on_reply);
    view! {
        <div
            class="mx-auto w-full max-w-xl px-4 pt-2 pb-8 md:px-8"
            style=move || presence.style()
            node_ref=presence.node()
        >
            <div class="flex flex-col gap-5">
                <div>
                    <h2 class="text-lg font-semibold text-balance">{item.task.title}</h2>
                    <p class="text-muted-foreground mt-1 text-xs">
                        {item.task.project} " · " {item.task.key}
                    </p>
                </div>
                <div class="flex items-center gap-3">
                    <SenderAvatar person=item.sender kind=item.kind />
                    <p class="text-muted-foreground text-[13px]">
                        <span class="text-foreground font-medium">{item.sender.name}</span>
                        " "
                        {event}
                        <span class="tabular-nums">" · " {item.time}</span>
                    </p>
                </div>
                {kind_view}
            </div>
        </div>
    }
}

/// The pane says this when no notification is selected.
#[component]
fn NothingSelected() -> impl IntoView {
    view! {
        <div class="flex h-full flex-col items-center justify-center px-6 text-center">
            <span class="keycap-3d text-muted-foreground flex size-9 items-center justify-center rounded-lg">
                <InboxIcon />
            </span>
            <p class="mt-3 text-sm font-medium">"Nothing selected"</p>
            <p class="text-muted-foreground mt-1 max-w-60 text-[13px] text-balance">
                "Pick a notification to read it here, or press the arrows in the list"
            </p>
        </div>
    }
}

/// The selected notification with its actions above it.
#[component]
fn DetailPane(
    item: Signal<Option<InboxItem>>,
    replies: Signal<Vec<Reply>>,
    on_back: Callback<()>,
    on_toggle_read: Callback<&'static str>,
    on_archive: Callback<&'static str>,
    on_reply: Callback<(&'static str, String)>,
) -> impl IntoView {
    let shown = Memo::new(move |previous: Option<&InboxItem>| kept_item_of(item.get(), previous));
    let is_unread = Signal::derive(move || shown.with(|item| item.is_unread));
    let read_key = Signal::derive(move || is_unread.get().to_string());
    let read_label = move || read_label_of(is_unread.get());
    let task_key = move || shown.with(|item| item.task.key);
    let issue_type = Memo::new(move |_| shown.with(|item| item.task.issue_type));
    let gem = move || view! { <IssueTypeGem issue_type=issue_type.get() /> };
    let back = move |_: ev::MouseEvent| on_back.run(());
    let toggle_read = move |_: ev::MouseEvent| {
        let item_id = shown.with_untracked(|item| item.id);
        on_toggle_read.run(item_id);
    };
    let archive = move |_: ev::MouseEvent| {
        let item_id = shown.with_untracked(|item| item.id);
        on_archive.run(item_id);
    };
    let look = button_variants(ButtonVariant::Ghost, ButtonSize::IconSm);
    let action_class = cn(&[look.as_str(), "text-muted-foreground"]);
    let read_class = action_class.clone();
    let swap = use_swap(shown, |item: &InboxItem| item.id);
    view! {
        <div class="flex h-full min-h-0 flex-col">
            <div class="flex h-12 shrink-0 items-center gap-1 px-3 md:px-5">
                <Button
                    variant=ButtonVariant::Ghost
                    size=ButtonSize::IconSm
                    attr:aria-label="Back to the inbox"
                    on_click=back
                    class="text-muted-foreground -ms-1 md:hidden"
                >
                    <ArrowLeftIcon />
                </Button>
                <span class="flex min-w-0 items-center gap-1.5 text-xs">
                    {gem}
                    <span class="text-muted-foreground tabular-nums">{task_key}</span>
                </span>
                <div class="ms-auto flex items-center gap-1">
                    <Tooltip>
                        <TooltipTrigger
                            class=read_class
                            on_click=toggle_read
                            attr:aria-label=read_label
                        >
                            <Swap swap_key=read_key>{move || read_glyph_of(is_unread.get())}</Swap>
                        </TooltipTrigger>
                        <TooltipContent>{read_label}</TooltipContent>
                    </Tooltip>
                    <Tooltip>
                        <TooltipTrigger
                            class=action_class
                            on_click=archive
                            attr:aria-label="Archive"
                        >
                            <ArchiveIcon />
                        </TooltipTrigger>
                        <TooltipContent>"Archive"</TooltipContent>
                    </Tooltip>
                    <Button
                        size=ButtonSize::Sm
                        variant=ButtonVariant::Outline
                        href="#"
                        class="ms-1"
                    >
                        "Open task"
                        <ArrowUpRightIcon />
                    </Button>
                </div>
            </div>
            <div class="relative min-h-0 flex-1 overflow-y-auto">
                <For each=move || swap.rows() key=|row| row.key let:row>
                    <DetailBody
                        item=row.item
                        presence=row.presence
                        replies=replies
                        on_reply=on_reply
                    />
                </For>
            </div>
        </div>
    }
}

/// The selected notification: back to the list on a phone, read and
/// archive actions, a link to the task, and its body; or a note when none
/// is selected.
#[component]
pub fn NotificationDetail(
    #[prop(into)] item: Signal<Option<InboxItem>>,
    #[prop(into)] replies: Signal<Vec<Reply>>,
    on_back: Callback<()>,
    on_toggle_read: Callback<&'static str>,
    on_archive: Callback<&'static str>,
    on_reply: Callback<(&'static str, String)>,
) -> impl IntoView {
    let has_item = move || item.with(Option::is_some);
    view! {
        <Show when=has_item fallback=|| view! { <NothingSelected /> }>
            <DetailPane
                item=item
                replies=replies
                on_back=on_back
                on_toggle_read=on_toggle_read
                on_archive=on_archive
                on_reply=on_reply
            />
        </Show>
    }
}
