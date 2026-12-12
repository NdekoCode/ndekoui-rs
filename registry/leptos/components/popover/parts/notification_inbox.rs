use leptos::prelude::*;
use ndekoui_leptos::icons::BellIcon;
use ndekoui_leptos::motion::{CubicBezier, PresenceMotion, Target, Transition, use_presence};
use ndekoui_leptos::use_prefers_reduced_motion;

use crate::components::core::motion_number::MotionNumber;
use crate::components::ui::avatar::Avatar;
use crate::components::ui::badge::Badge;
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant, button_variants};
use crate::components::ui::popover::{Popover, PopoverContent, PopoverTitle, PopoverTrigger};

/// One notification of the inbox.
struct Notification {
    id: u32,
    user: &'static str,
    action: &'static str,
    target: &'static str,
    timestamp: &'static str,
    is_unread: bool,
}

const INITIAL_NOTIFICATIONS: [Notification; 6] = [
    Notification {
        id: 1,
        user: "Chris Tompson",
        action: "requested review on",
        target: "PR #42: Feature implementation",
        timestamp: "15 minutes ago",
        is_unread: true,
    },
    Notification {
        id: 2,
        user: "Emma Davis",
        action: "shared",
        target: "New component library",
        timestamp: "45 minutes ago",
        is_unread: true,
    },
    Notification {
        id: 3,
        user: "James Wilson",
        action: "assigned you to",
        target: "API integration task",
        timestamp: "4 hours ago",
        is_unread: false,
    },
    Notification {
        id: 4,
        user: "Alex Morgan",
        action: "replied to your comment in",
        target: "Authentication flow",
        timestamp: "12 hours ago",
        is_unread: false,
    },
    Notification {
        id: 5,
        user: "Sarah Chen",
        action: "commented on",
        target: "Dashboard redesign",
        timestamp: "2 days ago",
        is_unread: false,
    },
    Notification {
        id: 6,
        user: "Noah Patel",
        action: "mentioned you in",
        target: "Launch page open graph image",
        timestamp: "2 weeks ago",
        is_unread: false,
    },
];

const MAX_SHOWN_COUNT: usize = 99;

const SWAP_TRANSITION: Transition = Transition::tween(0.15, CubicBezier::new(0.2, 0.0, 0.0, 1.0));

const POP_VARIANTS: PresenceMotion = PresenceMotion {
    initial: Target {
        opacity: Some(0.0),
        scale: Some(0.6),
        blur: Some(2.0),
        ..Target::NONE
    },
    animate: Target {
        opacity: Some(1.0),
        scale: Some(1.0),
        blur: Some(0.0),
        ..Target::NONE
    },
    exit: Target {
        opacity: Some(0.0),
        scale: Some(0.6),
        blur: Some(2.0),
        ..Target::NONE
    },
    transition: SWAP_TRANSITION,
    delay: 0.0,
    exit_transition: SWAP_TRANSITION,
    exit_delay: 0.0,
};

const FADE_VARIANTS: PresenceMotion = PresenceMotion {
    initial: Target {
        opacity: Some(0.0),
        ..Target::NONE
    },
    animate: Target {
        opacity: Some(1.0),
        ..Target::NONE
    },
    exit: Target {
        opacity: Some(0.0),
        ..Target::NONE
    },
    transition: SWAP_TRANSITION,
    delay: 0.0,
    exit_transition: SWAP_TRANSITION,
    exit_delay: 0.0,
};

const ROW: &str = "has-focus-visible:bg-foreground/5 hover:bg-foreground/5 relative flex items-start gap-3 rounded-md px-3 py-2 transition-colors duration-150";

const COUNT_BADGE: &str =
    "bg-primary text-primary-foreground min-w-5 overflow-hidden px-1 tabular-nums";

const ROW_TEXT: &str = "text-muted-foreground text-left outline-none after:absolute after:inset-0";

fn pop_variants_of(should_reduce_motion: bool) -> PresenceMotion {
    if should_reduce_motion {
        return FADE_VARIANTS;
    }
    POP_VARIANTS
}

fn notifications_label_of(unread_count: usize) -> String {
    if unread_count == 0 {
        return "Open notifications".to_string();
    }
    if unread_count == 1 {
        return "Open notifications, 1 unread".to_string();
    }
    format!("Open notifications, {unread_count} unread")
}

fn shown_count_of(unread_count: usize) -> f64 {
    let shown = unread_count.min(MAX_SHOWN_COUNT);
    shown as f64
}

fn overflow_mark_of(unread_count: usize) -> Option<String> {
    if unread_count > MAX_SHOWN_COUNT {
        return Some("+".to_string());
    }
    None
}

fn is_initially_unread(notification: &&Notification) -> bool {
    notification.is_unread
}

fn id_of(notification: &Notification) -> u32 {
    notification.id
}

/// The ids of the notifications unread at first.
fn initial_unread_ids() -> Vec<u32> {
    let unread = INITIAL_NOTIFICATIONS.iter().filter(is_initially_unread);
    let ids = unread.map(id_of);
    ids.collect()
}

/// Forgets that the notification `id` is unread.
fn mark_read(unread_ids: &mut Vec<u32>, id: u32) {
    unread_ids.retain(|unread| *unread != id);
}

/// A span that pops in while `is_shown` holds and pops away after.
#[component]
fn Pop(
    #[prop(into)] is_shown: Signal<bool>,
    motion: Signal<PresenceMotion>,
    class: &'static str,
    children: ChildrenFn,
) -> impl IntoView {
    let presence = use_presence(is_shown, motion);
    view! {
        <Show when=move || presence.is_mounted()>
            <span class=class style=move || presence.style() node_ref=presence.node()>
                {children()}
            </span>
        </Show>
    }
}

fn avatar_of(notification: &'static Notification) -> impl IntoView + use<> {
    let seed = notification.user;
    view! { <Avatar seed=seed class="size-9" attr:aria-hidden="true" /> }
}

fn row_of(
    notification: &'static Notification,
    unread_ids: RwSignal<Vec<u32>>,
    pop_variants: Signal<PresenceMotion>,
    with_avatar: bool,
) -> impl IntoView + use<> {
    let id = notification.id;
    let is_unread = Signal::derive(move || unread_ids.with(|ids| ids.contains(&id)));
    let mark_one_as_read = move |_| unread_ids.update(|ids| mark_read(ids, id));
    let avatar = with_avatar.then(|| avatar_of(notification));
    view! {
        <li class=ROW>
            {avatar}
            <div class="flex min-w-0 flex-1 flex-col gap-1">
                <button type="button" on:click=mark_one_as_read class=ROW_TEXT>
                    <span class="text-foreground font-medium">{notification.user}</span>
                    " "
                    {notification.action}
                    " "
                    <span class="text-foreground font-medium">{notification.target}</span>
                    "."
                </button>
                <span class="text-muted-foreground text-xs">{notification.timestamp}</span>
            </div>
            <span class="flex size-1.5 shrink-0 self-center">
                <Pop is_shown=is_unread motion=pop_variants class="bg-primary size-1.5 rounded-full">
                    <span class="sr-only">"Unread"</span>
                </Pop>
            </span>
        </li>
    }
}

/// A bell whose badge counts the unread notifications, opening the list of
/// them; a notification is read once pressed. `with_avatar` draws each
/// sender's avatar before their notification.
#[component]
pub fn NotificationInbox(#[prop(optional)] with_avatar: bool) -> impl IntoView {
    let unread_ids = RwSignal::new(initial_unread_ids());
    let should_reduce_motion = use_prefers_reduced_motion();
    let pop_variants = Signal::derive(move || pop_variants_of(should_reduce_motion.get()));
    let unread_count = Signal::derive(move || unread_ids.with(Vec::len));
    let has_unread = Signal::derive(move || unread_count.get() > 0);
    let has_none_unread = Signal::derive(move || !has_unread.get());
    let bell_label = move || notifications_label_of(unread_count.get());
    let shown_count = Signal::derive(move || shown_count_of(unread_count.get()));
    let overflow_mark = Signal::derive(move || overflow_mark_of(unread_count.get()));
    let mark_all_as_read = move |_: leptos::ev::MouseEvent| unread_ids.update(Vec::clear);
    let trigger_class = button_variants(ButtonVariant::Outline, ButtonSize::Icon);
    let rows = move || {
        let rows = INITIAL_NOTIFICATIONS
            .iter()
            .map(|notification| row_of(notification, unread_ids, pop_variants, with_avatar));
        rows.collect_view()
    };
    view! {
        <Popover>
            <PopoverTrigger class=trigger_class attr:aria-label=bell_label>
                <BellIcon />
                <Pop
                    is_shown=has_unread
                    motion=pop_variants
                    class="absolute -top-2 left-full -translate-x-1/2"
                >
                    <Badge class=COUNT_BADGE>
                        <MotionNumber value=shown_count suffix=overflow_mark />
                    </Badge>
                </Pop>
            </PopoverTrigger>
            <PopoverContent class="w-80 p-1">
                <div class="flex items-baseline justify-between gap-4 px-3 py-2">
                    <PopoverTitle>"Notifications"</PopoverTitle>
                    <Button
                        variant=ButtonVariant::Link
                        size=ButtonSize::Sm
                        on_click=mark_all_as_read
                        disabled=has_none_unread
                        focusable_when_disabled=true
                        class="h-auto p-0 text-xs"
                    >
                        "Mark all as read"
                    </Button>
                </div>
                <ul class="flex flex-col">{rows}</ul>
            </PopoverContent>
        </Popover>
    }
}
