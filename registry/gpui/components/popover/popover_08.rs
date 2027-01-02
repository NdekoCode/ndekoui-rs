use gpui::Role;
use ndekoui_gpui::control;
use ndekoui_gpui::control::prevent_default;
use ndekoui_gpui::icons::CircleCheckIcon;
use ndekoui_gpui::motion::{CubicBezier, PresenceMotion, Target, Transition, use_presence};
use ndekoui_gpui::prelude::*;
use ndekoui_gpui::text_field::FormEvent;

use crate::components::ui::button::{Button, ButtonSize, ButtonVariant, button_variants};
use crate::components::ui::popover::{Popover, PopoverContent, PopoverTitle, PopoverTrigger};
use crate::components::ui::textarea::Textarea;

const SWAP_TRANSITION: Transition = Transition::tween(0.15, CubicBezier::new(0.2, 0.0, 0.0, 1.0));

const NOTICE_VARIANTS: PresenceMotion = PresenceMotion {
    initial: Target {
        opacity: Some(0.0),
        blur: Some(2.0),
        ..Target::NONE
    },
    animate: Target {
        opacity: Some(1.0),
        blur: Some(0.0),
        ..Target::NONE
    },
    exit: Target {
        opacity: Some(0.0),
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

fn notice_variants_of(should_reduce_motion: bool) -> PresenceMotion {
    if should_reduce_motion {
        return FADE_VARIANTS;
    }
    NOTICE_VARIANTS
}

pub struct Popover08 {
    key: Key,
}

component!(Popover08);
ndekoui_gpui::default_new!(Popover08);

#[allow(dead_code)]
impl Popover08 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Popover08 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let message = use_signal(window, cx, || "".to_string());
        let is_sent = use_signal(window, cx, || false);
        let should_reduce_motion = use_prefers_reduced_motion(window, cx);
        let notice_variants = notice_variants_of(should_reduce_motion());
        let trimmed_message = message().trim().to_string();
        let has_message = trimmed_message.encode_utf16().count() > 0;
        let presence = use_presence(window, cx, is_sent(), notice_variants);
        let look = button_variants(ButtonVariant::Outline, ButtonSize::Default);
        let disabled = !has_message;
        let update_message = {
            let is_sent = is_sent.clone();
            let message = message.clone();
            move |value: String| {
                message.set(value.clone());
                is_sent.set(false);
            }
        };
        let send_feedback = {
            let is_sent = is_sent.clone();
            let message = message.clone();
            move |_: FormEvent| {
                prevent_default();
                if !has_message {
                    return;
                }
                message.set("".to_string());
                is_sent.set(true);
            }
        };
        let reset_after_closing = {
            let message = message.clone();
            move |is_open: bool| {
                if is_open {
                    return;
                }
                message.set("".to_string());
                is_sent.set(false);
            }
        };
        Popover::new()
            .on_open_change_complete(reset_after_closing)
            .child(PopoverTrigger::new().look(look).child("Feedback"))
            .child(
                PopoverContent::new()
                    .look(Look::new().flex().flex_col().gap_3())
                    .child(PopoverTitle::new().child("Send us feedback"))
                    .child(control::form(
                        send_feedback,
                        div()
                            .look(Look::new().flex().flex_col().gap_3())
                            .child(
                                Textarea::new()
                                    .value(message())
                                    .on_value_change(update_message)
                                    .placeholder("What would make this page better?")
                                    .aria_label("Feedback"),
                            )
                            .child(
                                div()
                                    .look(
                                        Look::new().flex().items_center().justify_between().gap_3(),
                                    )
                                    .child(div().look(Look::new().flex()).role(Role::Status).when(
                                        presence.is_mounted(),
                                        |parent| {
                                            parent.child(
                                                div()
                                                    .look(cn([
                                                        Look::new()
                                                            .text_color(theme().muted_foreground)
                                                            .flex()
                                                            .items_center()
                                                            .gap_1p5()
                                                            .text_xs()
                                                            .line_height(rems(1.0)),
                                                        presence.look(),
                                                    ]))
                                                    .child(
                                                        CircleCheckIcon::new().look(
                                                            Look::new()
                                                                .text_color(
                                                                    theme().success_foreground,
                                                                )
                                                                .size_3p5(),
                                                        ),
                                                    )
                                                    .child("Sent. Thank you.")
                                                    .carried(presence),
                                            )
                                        },
                                    ))
                                    .child(
                                        Button::new()
                                            .look(Look::new().ml_auto())
                                            .r#type("submit")
                                            .size(ButtonSize::Sm)
                                            .disabled(disabled)
                                            .focusable_when_disabled(true)
                                            .child("Send feedback"),
                                    ),
                            ),
                    )),
            )
    }
}
