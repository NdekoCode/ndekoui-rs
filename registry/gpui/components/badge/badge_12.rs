use gpui::Empty;
use ndekoui_gpui::icons::XIcon;
use ndekoui_gpui::motion::{CubicBezier, PresenceMotion, Target, Transition, use_presence};
use ndekoui_gpui::prelude::*;

use crate::components::ui::badge::Badge;
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};

const REMOVE_TRANSITION: Transition = Transition::tween(0.15, CubicBezier::new(0.2, 0.0, 0.0, 1.0));

const REMOVE_VARIANTS: PresenceMotion = PresenceMotion {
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
    transition: REMOVE_TRANSITION,
    delay: 0.0,
    exit_transition: REMOVE_TRANSITION,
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
    transition: REMOVE_TRANSITION,
    delay: 0.0,
    exit_transition: REMOVE_TRANSITION,
    exit_delay: 0.0,
};

fn remove_variants_of(should_reduce_motion: bool) -> PresenceMotion {
    if should_reduce_motion {
        return FADE_VARIANTS;
    }
    REMOVE_VARIANTS
}

pub struct Badge12 {
    key: Key,
}

component!(Badge12);
ndekoui_gpui::default_new!(Badge12);

#[allow(dead_code)]
impl Badge12 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Badge12 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let is_shown = use_signal(window, cx, || true);
        let should_reduce_motion = use_prefers_reduced_motion(window, cx);
        let remove_variants = remove_variants_of(should_reduce_motion());
        let presence = use_presence(window, cx, is_shown(), remove_variants);
        let remove = move |_| is_shown.set(false);
        if presence.is_mounted() {
            div()
                .look(cn([Look::new().flex(), presence.look()]))
                .child(
                    Badge::new()
                        .look(Look::new().gap_0())
                        .child("Design")
                        .child(
                            Button::new()
                                .look(
                                    Look::new()
                                        .text_color(theme().primary_ink.opacity(0.6))
                                        .mr_neg_1p5()
                                        .size_5()
                                        .rounded_inherit()
                                        .hover(|look| {
                                            look.text_color(theme().primary_ink)
                                                .bg(transparent_black())
                                        }),
                                )
                                .variant(ButtonVariant::Ghost)
                                .size(ButtonSize::IconSm)
                                .aria_label("Remove Design")
                                .on_click(remove)
                                .child(XIcon::new().look(Look::new().size_3())),
                        ),
                )
                .carried(presence)
                .into_any_element()
        } else {
            Empty.into_any_element()
        }
    }
}
