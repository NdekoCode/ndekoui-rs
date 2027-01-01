use gpui::Role;
use ndekoui_gpui::control::prevent_default;
use ndekoui_gpui::drawing::{Drawing, Roots};
use ndekoui_gpui::icons::{KeyIcon, MailIcon};
use ndekoui_gpui::prelude::*;
use ndekoui_gpui::text_field::FormEvent;
use ndekoui_gpui::toast::ToastOptions;
use ndekoui_gpui::{control, toast};

use crate::components::auth_kit::parts::email::email_problem_of;
use crate::components::auth_kit::parts::email_field::EmailField;
use crate::components::auth_kit::parts::resend_action::ResendAction;
use crate::components::auth_kit::parts::step_action::StepAction;
use crate::components::auth_kit::parts::timing::use_after;
use crate::components::ui::auth_card::{AuthCard, AuthHead, AuthMark, StepSwap, SubmitButton};
use crate::components::ui::status_orb::{StatusOrb, StatusOrbTone};

const WORK_MS: u64 = 1000;

const CHECKS: [&str; 3] = [
    "Look in the spam folder",
    "Try the address on your last invoice",
    "Ask your administrator if you use single sign-on",
];

fn key_of(is_sent: bool) -> &'static str {
    if is_sent {
        return "sent";
    }
    "form"
}

pub struct AuthKit11 {
    key: Key,
}

component!(AuthKit11);
ndekoui_gpui::default_new!(AuthKit11);

#[allow(dead_code)]
impl AuthKit11 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for AuthKit11 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let is_sent = use_signal(window, cx, || false);
        let is_sending = use_signal(window, cx, || false);
        let has_moved = use_signal(window, cx, || false);
        let email = use_signal(window, cx, String::new);
        let error = use_signal(window, cx, || None::<String>);
        let finish = {
            let is_sending = is_sending.clone();
            let is_sent = is_sent.clone();
            move || {
                is_sending.set(false);
                is_sent.set(true);
            }
        };
        use_after(
            window,
            cx,
            {
                let is_sending = is_sending.clone();
                move || *is_sending.read()
            },
            WORK_MS,
            finish,
        );

        let change_email = {
            let email = email.clone();
            let error = error.clone();
            move |text: String| {
                email.set(text);
                error.set(None);
            }
        };
        let submit = {
            let email = email.clone();
            let error = error.clone();
            let is_sending = is_sending.clone();
            move |_: FormEvent| {
                prevent_default();
                if *is_sending.peek() {
                    return;
                }
                let problem = email_problem_of(&email.peek());
                let is_ready = problem.is_none();
                error.set(problem);
                is_sending.set(is_ready);
            }
        };
        let resend = move |_: ()| {
            toast::success("Another email would be on its way", ToastOptions::new());
        };
        let change_address = {
            let has_moved = has_moved.clone();
            let is_sent = is_sent.clone();
            move |_: ()| {
                has_moved.set(true);
                is_sent.set(false);
            }
        };
        let leave = move |_: ()| {
            toast::message("The sign in screen would open here", ToastOptions::new());
        };

        let shown_step = Drawing::new({
            let is_sent = is_sent.clone();
            move || {
                match is_sent() {
                true => {
                    Roots::new()
                        .child(
                            div()
                                .look(Look::new())
                                .role(Role::Status)
                                .child(
                                    AuthHead::new()
                                        .mark(
                                            StatusOrb::new()
                                                .tone(StatusOrbTone::Info)
                                                .glyph(MailIcon::new().into_any_element())
                                                .into_any_element(),
                                        )
                                        .title("Check your inbox")
                                        .child("If an account uses ")
                                        .child(
                                            div()
                                                .look(Look::new().text_color(theme().foreground))
                                                .child(email.to_string()),
                                        )
                                        .child(
                                            ", a reset link is on its way. We say the same thing for every address, so nobody can test who has an account.",
                                        ),
                                ),
                        )
                        .child(
                            div()
                                .look(
                                    Look::new()
                                        .bg(theme().foreground.opacity(0.03))
                                        .rounded(theme().radius_lg)
                                        .p_4()
                                        .text_size(px(13.0)),
                                )
                                .child(
                                    div()
                                        .look(Look::new().font_weight(FontWeight::MEDIUM))
                                        .child("Nothing after a few minutes"),
                                )
                                .child(
                                    div()
                                        .look(
                                            Look::new()
                                                .text_color(theme().muted_foreground)
                                                .mt_2()
                                                .flex()
                                                .flex_col()
                                                .gap_1()
                                                .pl_4(),
                                        )
                                        .role(Role::List)
                                        .children(
                                            CHECKS.into_iter().map(|check| div().id(check).child(check)),
                                        ),
                                ),
                        )
                        .child(
                            div()
                                .look(Look::new().flex().flex_col().gap_2())
                                .child(
                                    ResendAction::new()
                                        .label("Send it again")
                                        .on_resend(resend.clone()),
                                )
                                .child(
                                    StepAction::new()
                                        .is_quiet(true)
                                        .on_action(change_address.clone())
                                        .child("Use another email"),
                                ),
                        )
                        .into_any_element()
                }
                false => {
                    Roots::new()
                        .child(
                            AuthHead::new()
                                .mark(
                                    AuthMark::new().child(KeyIcon::new()).into_any_element(),
                                )
                                .title("Forgot your password")
                                .child(
                                    "Tell us your email and we send a link to choose a new one.",
                                ),
                        )
                        .child(
                            control::form(
                                submit.clone(),
                                div()
                                    .look(Look::new().flex().flex_col().gap_4())
                                    .child(
                                        EmailField::new()
                                            .label("Email")
                                            .value(email())
                                            .when_some(error(), |parent, error| parent.error(error))
                                            .read_only(is_sending())
                                            .auto_focus(*has_moved.peek())
                                            .on_value_change(change_email.clone()),
                                    )
                                    .child(
                                        SubmitButton::new()
                                            .label("Send reset link")
                                            .working_label("Sending link")
                                            .is_working(is_sending()),
                                    )
                                    .child(
                                        StepAction::new()
                                            .is_quiet(true)
                                            .on_action(leave.clone())
                                            .child("Back to sign in"),
                                    ),
                            ),
                        )
                        .into_any_element()
                }
            }
            }
        });

        AuthCard::new().child(
            StepSwap::new()
                .step_key(key_of(is_sent()))
                .content(move || shown_step.clone()),
        )
    }
}
