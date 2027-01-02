pub mod avatar_stack;
pub mod data;
pub mod email_form;
pub mod stack;

use gpui::FocusHandle;
use ndekoui_gpui::control;
use ndekoui_gpui::effect::{on_cleanup, start_timeout, use_cleanup_effect};
use ndekoui_gpui::prelude::*;
use ndekoui_gpui::text_pattern::is_email_shaped;

use crate::components::hooks::use_autoplay::{
    AutoplayOptions, AutoplayStep, TypingOptions, typing_steps, use_autoplay,
};
use crate::components::hooks::use_kept_height::use_kept_height;
use crate::components::lib::demonstration::{PRESS_LEAD_MS, hold, spoken_unless, use_press};
use crate::components::ui::live_region::LiveRegion;
use crate::components::ui::morph_button::MorphState;
use crate::components::ui::wash::Wash;

use self::avatar_stack::AvatarStack;
use self::data::{BASE_COUNT, DEMO_EMAIL, HERO};
use self::email_form::EmailForm;
use self::stack::{Stack, initial_stack, with_demo_join, with_join};

const JOIN_DELAY_MS: u64 = 900;

const NEW_MEMBER_EVERY_MS: f64 = 2400.0;

const LOOP_AFTER_MS: f64 = 600.0;

const JOIN_KEY: &str = "join";

const DEMO_TYPING: TypingOptions = TypingOptions {
    start_after: 700.0,
    character_ms: 55.0,
};

fn email_error_of(value: &str) -> Option<&'static str> {
    let trimmed = value.trim();
    if trimmed.is_empty() {
        return Some(HERO.empty_error);
    }
    let is_email_shaped = is_email_shaped(trimmed);
    if !is_email_shaped {
        return Some(HERO.shape_error);
    }
    None
}

fn announcement_of(error: Option<&'static str>, status: MorphState) -> &'static str {
    if let Some(error) = error {
        return error;
    }
    if status == MorphState::Done {
        return HERO.done_announcement;
    }
    ""
}

fn finish_join(status: Signal<MorphState>, email: Signal<String>, stack: Signal<Stack>) {
    status.set(MorphState::Done);
    let name = email.peek().clone();
    stack.with_mut(|current| with_join(current, &name));
}

fn focus_input(input_ref: Signal<Option<FocusHandle>>) {
    let Some(input) = input_ref.peek().clone() else {
        return;
    };
    spawn(async move {
        control::focus(&input);
    });
}

pub struct Heroes10 {
    key: Key,
}

component!(Heroes10);
ndekoui_gpui::default_new!(Heroes10);

#[allow(dead_code)]
impl Heroes10 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Heroes10 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let email = use_signal(window, cx, String::new);
        let status = use_signal(window, cx, || MorphState::Idle);
        let error = use_signal(window, cx, || None::<&'static str>);
        let has_tried_submit = use_signal(window, cx, || false);
        let stack = use_signal(window, cx, initial_stack);
        let input_ref = use_signal(window, cx, || None::<FocusHandle>);
        let (pressed, press) = use_press::<&'static str>(window, cx);
        use_cleanup_effect(window, cx, {
            let email = email.clone();
            let stack = stack.clone();
            let status = status.clone();
            move || {
                let is_busy = status() == MorphState::Busy;
                if !is_busy {
                    return;
                }
                let timeout = start_timeout(
                    {
                        let email = email.clone();
                        let stack = stack.clone();
                        let status = status.clone();
                        move || finish_join(status, email, stack)
                    },
                    JOIN_DELAY_MS,
                );
                on_cleanup(move || timeout.clear());
            }
        });
        let change_email = {
            let email = email.clone();
            let error = error.clone();
            let has_tried_submit = has_tried_submit.clone();
            move |value: String| {
                let has_tried = *has_tried_submit.peek();
                if has_tried {
                    error.set(email_error_of(&value));
                }
                email.set(value);
            }
        };
        let submit = {
            let email = email.clone();
            let error = error.clone();
            let has_tried_submit = has_tried_submit.clone();
            let input_ref = input_ref.clone();
            let status = status.clone();
            move || {
                let next_error = email_error_of(&email.peek());
                has_tried_submit.set(true);
                error.set(next_error);
                if next_error.is_some() {
                    focus_input(input_ref);
                    return;
                }
                status.set(MorphState::Busy);
            }
        };
        let start_over = {
            let email = email.clone();
            let error = error.clone();
            let status = status.clone();
            move || {
                email.set(String::new());
                status.set(MorphState::Idle);
                error.set(None);
                has_tried_submit.set(false);
            }
        };
        let start_another = {
            let input_ref = input_ref.clone();
            let start_over = start_over.clone();
            move |()| {
                start_over();
                focus_input(input_ref);
            }
        };
        let add_demo_member = {
            let stack = stack.clone();
            move || stack.with_mut(with_demo_join)
        };
        let mut steps = vec![
            AutoplayStep::new(NEW_MEMBER_EVERY_MS, add_demo_member),
            AutoplayStep::new(NEW_MEMBER_EVERY_MS, add_demo_member),
        ];
        let typing = typing_steps(
            DEMO_EMAIL,
            {
                let email = email.clone();
                move |text: String| email.set(text)
            },
            DEMO_TYPING,
        );
        steps.extend(typing);
        steps.push(AutoplayStep::new(500.0, move || press.call(JOIN_KEY)));
        steps.push(AutoplayStep::new(PRESS_LEAD_MS as f64, submit));
        steps.push(AutoplayStep::new(NEW_MEMBER_EVERY_MS, add_demo_member));
        steps.push(AutoplayStep::new(NEW_MEMBER_EVERY_MS, hold));
        let options = AutoplayOptions::new()
            .loop_after(LOOP_AFTER_MS)
            .on_reset(start_over);
        let autoplay = use_autoplay(window, cx, steps, options);
        let kept = use_kept_height(window, cx);
        let current_stack = stack();
        let has_joined = current_stack.count > BASE_COUNT;
        let is_pressed = pressed() == Some(JOIN_KEY);
        let announcement = announcement_of(error(), status());
        let message = spoken_unless(autoplay.is_autoplaying(), announcement);
        div().look(Look::new().container()).child(
            div()
                .look(cn([
                    Look::new().min_h(kept.min_height()),
                    Look::new().relative(),
                ]))
                .child(Wash::new().look(Look::new().h(rems(28.0))))
                .child(
                    div()
                        .look(
                            Look::new()
                                .mx_auto()
                                .flex()
                                .max_w(rems(48.0))
                                .flex_col()
                                .items_center()
                                .gap_6()
                                .px_4()
                                .py_16()
                                .text_center()
                                .at_container(px(672.0), |look| look.px_6().py_24()),
                        )
                        .child(
                            div()
                                .look(
                                    Look::new()
                                        .text_color(theme().primary_ink)
                                        .text_sm()
                                        .line_height(rems(1.25))
                                        .font_weight(FontWeight::MEDIUM),
                                )
                                .child(HERO.eyebrow),
                        )
                        .child(
                            div()
                                .look(
                                    Look::new()
                                        .text_size(rems(2.25))
                                        .line_height(rems(2.5))
                                        .font_weight(FontWeight::SEMIBOLD)
                                        .balance()
                                        .at_container(px(672.0), |look| {
                                            look.text_size(rems(3.0)).line_height(relative(1.0))
                                        }),
                                )
                                .child(HERO.title),
                        )
                        .child(
                            div()
                                .look(
                                    Look::new()
                                        .text_color(theme().muted_foreground)
                                        .max_w(rems(36.0))
                                        .text_base()
                                        .line_height(rems(1.5)),
                                )
                                .child(HERO.description),
                        )
                        .child(
                            EmailForm::new(status(), input_ref)
                                .email(email())
                                .when_some(error(), |parent, error| parent.error(error))
                                .is_pressed(is_pressed)
                                .on_email_change(change_email)
                                .on_submit(move |()| submit())
                                .on_use_another(start_another),
                        )
                        .child(AvatarStack::new(current_stack).has_joined(has_joined))
                        .child(LiveRegion::new().message(message.to_string())),
                )
                .child(autoplay.probe())
                .child(kept.probe()),
        )
    }
}
