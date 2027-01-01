use ndekoui_gpui::icons::BellIcon;
use ndekoui_gpui::motion::{CubicBezier, PresenceMotion, Target, Transition, use_presence};
use ndekoui_gpui::prelude::*;

use crate::components::ui::badge::Badge;
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};

const INITIAL_UNREAD_COUNT: i32 = 3;

const MAX_SHOWN_COUNT: i32 = 99;

const SWAP_TRANSITION: Transition = Transition::tween(0.15, CubicBezier::new(0.2, 0.0, 0.0, 1.0));

const BADGE_VARIANTS: PresenceMotion = PresenceMotion {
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

fn badge_variants_of(should_reduce_motion: bool) -> PresenceMotion {
    if should_reduce_motion {
        return FADE_VARIANTS;
    }
    BADGE_VARIANTS
}

fn notifications_label_of(unread_count: i32) -> String {
    if unread_count == 0 {
        return "Notifications".to_string();
    }
    if unread_count == 1 {
        return "Notifications, 1 unread".to_string();
    }
    format!("Notifications, {unread_count} unread")
}

fn badge_text_of(unread_count: i32) -> String {
    if unread_count > MAX_SHOWN_COUNT {
        return format!("{MAX_SHOWN_COUNT}+");
    }
    unread_count.to_string()
}

pub struct Button25 {
    key: Key,
}

component!(Button25);
ndekoui_gpui::default_new!(Button25);

#[allow(dead_code)]
impl Button25 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Button25 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let unread_count = use_signal(window, cx, || INITIAL_UNREAD_COUNT);
        let should_reduce_motion = use_prefers_reduced_motion(window, cx);
        let badge_variants = badge_variants_of(should_reduce_motion());
        let has_unread = unread_count() > 0;
        let presence = use_presence(window, cx, has_unread, badge_variants);
        let aria_label = notifications_label_of(unread_count());
        let text = badge_text_of(unread_count());
        let mark_all_as_read = move |_| unread_count.set(0);
        Button::new()
            .variant(ButtonVariant::Outline)
            .size(ButtonSize::Icon)
            .on_click(mark_all_as_read)
            .aria_label(aria_label)
            .child(BellIcon::new())
            .when(presence.is_mounted(), |parent| {
                parent.child(
                    div()
                        .look(cn([
                            Look::new()
                                .absolute()
                                .top_neg_2()
                                .left_full()
                                .translate_x(relative(-0.5)),
                            presence.look(),
                        ]))
                        .child(
                            Badge::new()
                                .look(
                                    Look::new()
                                        .bg(theme().primary)
                                        .text_color(theme().primary_foreground)
                                        .min_w_5()
                                        .px_1()
                                        .tabular(),
                                )
                                .child(text),
                        )
                        .carried(presence),
                )
            })
    }
}
