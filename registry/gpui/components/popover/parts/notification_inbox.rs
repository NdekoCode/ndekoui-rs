use gpui::{Empty, Role};
use ndekoui_gpui::html;
use ndekoui_gpui::icons::BellIcon;
use ndekoui_gpui::motion::{CubicBezier, PresenceMotion, Target, Transition, use_presence};
use ndekoui_gpui::prelude::*;

use crate::components::core::motion_number::MotionNumber;
use crate::components::ui::avatar::Avatar;
use crate::components::ui::badge::Badge;
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant, button_variants};
use crate::components::ui::popover::{Popover, PopoverContent, PopoverTitle, PopoverTrigger};

#[derive(Clone)]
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

fn row_look() -> Look {
    Look::new()
        .relative()
        .flex()
        .items_start()
        .gap_3()
        .rounded(theme().radius_md)
        .px_3()
        .py_2()
        .transition(Moves::COLORS, 150, Curve::Default)
        .hover(|look| look.bg(theme().foreground.opacity(0.05)))
        .has_focus_visible(|look| look.bg(theme().foreground.opacity(0.05)))
}

fn count_badge_look() -> Look {
    Look::new()
        .bg(theme().primary)
        .text_color(theme().primary_foreground)
        .min_w_5()
        .overflow_hidden()
        .px_1()
        .tabular()
}

fn row_text_look() -> Look {
    Look::new()
        .text_color(theme().muted_foreground)
        .text_left()
        .after(|look| look.absolute().inset_0())
}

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

fn initial_unread_ids() -> Vec<u32> {
    let unread = INITIAL_NOTIFICATIONS.iter().filter(is_initially_unread);
    let ids = unread.map(id_of);
    ids.collect()
}

fn mark_read(unread_ids: &mut Vec<u32>, id: u32) {
    unread_ids.retain(|unread| *unread != id);
}

struct Pop {
    key: Key,
    is_shown: bool,
    motion: PresenceMotion,
    look: Look,
    children: Vec<AnyElement>,
}

component!(Pop);

impl Pop {
    #[track_caller]
    pub fn new(motion: PresenceMotion) -> Self {
        Self {
            key: Key::here(),
            is_shown: false,
            motion,
            look: Look::new(),
            children: Vec::new(),
        }
    }

    pub fn is_shown(mut self, is_shown: bool) -> Self {
        self.is_shown = is_shown;
        self
    }

    pub fn look(mut self, look: Look) -> Self {
        self.look = look;
        self
    }
}

impl ParentElement for Pop {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

impl RenderOnce for Pop {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            is_shown,
            motion,
            look,
            children,
            ..
        } = self;

        let presence = use_presence(window, cx, is_shown, motion);
        if presence.is_mounted() {
            div()
                .look(cn([look, presence.look()]))
                .children(children)
                .carried(presence)
                .into_any_element()
        } else {
            Empty.into_any_element()
        }
    }
}

pub struct NotificationInbox {
    key: Key,
    with_avatar: bool,
}

component!(NotificationInbox);
ndekoui_gpui::default_new!(NotificationInbox);

#[allow(dead_code)]
impl NotificationInbox {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            with_avatar: false,
        }
    }

    pub fn with_avatar(mut self, with_avatar: bool) -> Self {
        self.with_avatar = with_avatar;
        self
    }
}

impl RenderOnce for NotificationInbox {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self { with_avatar, .. } = self;

        let unread_ids = use_signal(window, cx, initial_unread_ids);
        let should_reduce_motion = use_prefers_reduced_motion(window, cx);
        let pop_variants = pop_variants_of(should_reduce_motion());
        let unread_count = unread_ids.read().len();
        let has_unread = unread_count > 0;
        let bell_label = notifications_label_of(unread_count);
        let shown_count = shown_count_of(unread_count);
        let overflow_mark = overflow_mark_of(unread_count);
        let trigger_look = button_variants(ButtonVariant::Outline, ButtonSize::Icon);
        Popover::new()
            .child(
                PopoverTrigger::new()
                    .look(trigger_look)
                    .aria_label(bell_label)
                    .child(BellIcon::new())
                    .child(
                        Pop::new(pop_variants)
                            .look(
                                Look::new()
                                    .absolute()
                                    .top_neg_2()
                                    .left_full()
                                    .translate_x(relative(-0.5)),
                            )
                            .is_shown(has_unread)
                            .child(
                                Badge::new().look(count_badge_look()).child(
                                    MotionNumber::new()
                                        .value(shown_count)
                                        .when_some(overflow_mark, |parent, suffix| {
                                            parent.suffix(suffix)
                                        }),
                                ),
                            ),
                    ),
            )
            .child(
                PopoverContent::new()
                    .look(Look::new().w_80().p_1())
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .flex()
                                    .items_baseline()
                                    .justify_between()
                                    .gap_4()
                                    .px_3()
                                    .py_2(),
                            )
                            .child(PopoverTitle::new().child("Notifications"))
                            .child(
                                Button::new()
                                    .look(
                                        Look::new().h_auto().p_0().text_xs().line_height(rems(1.0)),
                                    )
                                    .variant(ButtonVariant::Link)
                                    .size(ButtonSize::Sm)
                                    .on_click({
                                        let unread_ids = unread_ids.clone();
                                        move |_| unread_ids.write().clear()
                                    })
                                    .disabled(!has_unread)
                                    .focusable_when_disabled(true)
                                    .child("Mark all as read"),
                            ),
                    )
                    .child(
                        div()
                            .look(Look::new().flex().flex_col())
                            .role(Role::List)
                            .children(INITIAL_NOTIFICATIONS.iter().map(|notification| {
                                div()
                                    .id(notification.id.to_string())
                                    .look(row_look())
                                    .when(with_avatar, |parent| {
                                        parent.child(
                                            Avatar::new()
                                                .look(Look::new().size_9())
                                                .seed(notification.user)
                                                .data("aria-hidden", true),
                                        )
                                    })
                                    .child(
                                        div()
                                            .look(
                                                Look::new()
                                                    .flex()
                                                    .min_w_0()
                                                    .flex_1()
                                                    .flex_col()
                                                    .gap_1(),
                                            )
                                            .child(
                                                html::button()
                                                    .look(row_text_look())
                                                    .on_click({
                                                        let notification = notification.clone();
                                                        let unread_ids = unread_ids.clone();
                                                        move |_| {
                                                            mark_read(
                                                                &mut unread_ids.write(),
                                                                notification.id,
                                                            )
                                                        }
                                                    })
                                                    .child(
                                                        div()
                                                            .look(
                                                                Look::new()
                                                                    .text_color(theme().foreground)
                                                                    .font_weight(
                                                                        FontWeight::MEDIUM,
                                                                    ),
                                                            )
                                                            .child(notification.user),
                                                    )
                                                    .child(format!(" {} ", notification.action))
                                                    .child(
                                                        div()
                                                            .look(
                                                                Look::new()
                                                                    .text_color(theme().foreground)
                                                                    .font_weight(
                                                                        FontWeight::MEDIUM,
                                                                    ),
                                                            )
                                                            .child(notification.target),
                                                    )
                                                    .child("."),
                                            )
                                            .child(
                                                div()
                                                    .look(
                                                        Look::new()
                                                            .text_color(theme().muted_foreground)
                                                            .text_xs()
                                                            .line_height(rems(1.0)),
                                                    )
                                                    .child(notification.timestamp),
                                            ),
                                    )
                                    .child(
                                        div()
                                            .look(
                                                Look::new()
                                                    .flex()
                                                    .size_1p5()
                                                    .flex_shrink_0()
                                                    .self_center(),
                                            )
                                            .child(
                                                Pop::new(pop_variants)
                                                    .look(
                                                        Look::new()
                                                            .bg(theme().primary)
                                                            .size_1p5()
                                                            .rounded_full(),
                                                    )
                                                    .is_shown(
                                                        unread_ids
                                                            .read()
                                                            .contains(&notification.id),
                                                    )
                                                    .child(
                                                        div()
                                                            .look(Look::new().sr_only())
                                                            .child("Unread"),
                                                    ),
                                            ),
                                    )
                            })),
                    ),
            )
    }
}
