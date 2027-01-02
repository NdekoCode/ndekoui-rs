use gpui::FocusHandle;
use ndekoui_gpui::control::prevent_default;
use ndekoui_gpui::drawing::{Drawing, RenderRoots, Roots, roots};
use ndekoui_gpui::effect::{on_cleanup, start_timeout, use_cleanup_effect};
use ndekoui_gpui::icons::{MailIcon, ShieldCheckIcon};
use ndekoui_gpui::prelude::*;
use ndekoui_gpui::text_field::FormEvent;
use ndekoui_gpui::{control, html};

use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::field::{Field, FieldLabel};
use crate::components::ui::input::Input;
use crate::components::ui::otp_field::{OtpField, OtpFieldInput, OtpFieldSeparator};
use crate::components::ui::status_orb::{StatusOrb, StatusOrbTone};

use super::auth_kit::{
    CardHead, ErrorPresence, MarkTile, StepSwap, SubmitButton, SwapLabel, clock_of, use_countdown,
};
use super::data::{
    CHECK_DELAY_MS, CODE_LENGTH, CODE_LIFETIME_MINUTES, EMAIL_PLACEHOLDER, PREVIEW_CODE,
    PREVIEW_CODE_LABEL, PRODUCT_NAME, RESEND_SECONDS, RESENT_NOTICE_MS, SEND_DELAY_MS,
};
use super::email_check::email_problem_of;

const SEPARATOR_AFTER: usize = 2;

const MISMATCH: &str = "That code does not match. Check the latest email or send a new one";

fn row_look() -> Look {
    Look::new()
        .flex()
        .flex_col_reverse()
        .gap_3()
        .sm(|look| look.flex_row().items_center().justify_between())
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Step {
    Email,
    Code,
    Done,
}

fn key_of(step: Step) -> &'static str {
    match step {
        Step::Email => "email",
        Step::Code => "code",
        Step::Done => "done",
    }
}

fn slot_label_of(index: usize) -> String {
    let position = index + 1;
    format!("Digit {position} of {CODE_LENGTH}")
}

fn resend_label_of(seconds: u32, is_resent: bool) -> String {
    if is_resent {
        return "New code sent".to_string();
    }
    if seconds > 0 {
        let clock = clock_of(seconds);
        return format!("Send a new code in {clock}");
    }
    "Send a new code".to_string()
}

fn focus_node(node: FocusHandle) {
    spawn(async move {
        control::focus(&node);
    });
}

pub struct SignInFlow {
    key: Key,
    starts_focused: bool,
    on_create_account: EventHandler<()>,
    on_forgot_password: EventHandler<()>,
}

roots!(SignInFlow);
ndekoui_gpui::default_new!(SignInFlow);

#[allow(dead_code)]
impl SignInFlow {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            starts_focused: false,
            on_create_account: Callback::new(|_| {}),
            on_forgot_password: Callback::new(|_| {}),
        }
    }

    pub fn starts_focused(mut self, starts_focused: bool) -> Self {
        self.starts_focused = starts_focused;
        self
    }

    pub fn on_create_account(mut self, on_create_account: impl Fn(()) + 'static) -> Self {
        self.on_create_account = Callback::new(on_create_account);
        self
    }

    pub fn on_forgot_password(mut self, on_forgot_password: impl Fn(()) + 'static) -> Self {
        self.on_forgot_password = Callback::new(on_forgot_password);
        self
    }
}

impl RenderRoots for SignInFlow {
    fn render_roots(self, window: &mut Window, cx: &mut App) -> Roots {
        let Self {
            starts_focused,
            on_create_account,
            on_forgot_password,
            ..
        } = self;

        let step = use_signal(window, cx, || Step::Email);
        let has_moved = use_signal(window, cx, || starts_focused);
        let email = use_signal(window, cx, String::new);
        let email_error = use_signal(window, cx, || None::<String>);
        let is_sending = use_signal(window, cx, || false);
        let code = use_signal(window, cx, String::new);
        let code_error = use_signal(window, cx, || None::<String>);
        let checking_code = use_signal(window, cx, || None::<String>);
        let is_resent = use_signal(window, cx, || false);
        let countdown = use_countdown(window, cx);
        let email_node = use_signal(window, cx, || None::<FocusHandle>);
        let current_step = step();
        let trimmed_email = email.read().trim().to_string();
        let has_email_error = email_error.read().is_some();
        let has_code_error = code_error.read().is_some();
        let is_checking = checking_code.read().is_some();
        let resend_seconds = countdown();
        let is_resend_waiting = resend_seconds > 0;
        let was_resent = is_resent();
        let resend_label = resend_label_of(resend_seconds, was_resent);

        use_cleanup_effect(window, cx, {
            let code = code.clone();
            let code_error = code_error.clone();
            let countdown = countdown.clone();
            let has_moved = has_moved.clone();
            let is_sending = is_sending.clone();
            let step = step.clone();
            move || {
                if !is_sending() {
                    return;
                }
                let send = {
                    let code = code.clone();
                    let code_error = code_error.clone();
                    let countdown = countdown.clone();
                    let has_moved = has_moved.clone();
                    let is_sending = is_sending.clone();
                    let step = step.clone();
                    move || {
                        is_sending.set(false);
                        code.set(String::new());
                        code_error.set(None);
                        step.set(Step::Code);
                        has_moved.set(true);
                        countdown.set(RESEND_SECONDS);
                    }
                };
                let timer = start_timeout(send, SEND_DELAY_MS);
                on_cleanup(move || timer.clear());
            }
        });

        use_cleanup_effect(window, cx, {
            let checking_code = checking_code.clone();
            let code_error = code_error.clone();
            let step = step.clone();
            move || {
                let Some(checking) = checking_code() else {
                    return;
                };
                let check = {
                    let checking_code = checking_code.clone();
                    let code_error = code_error.clone();
                    let step = step.clone();
                    move || {
                        let is_right = checking == PREVIEW_CODE;
                        checking_code.set(None);
                        if is_right {
                            step.set(Step::Done);
                            return;
                        }
                        code_error.set(Some(MISMATCH.to_string()));
                    }
                };
                let timer = start_timeout(check, CHECK_DELAY_MS);
                on_cleanup(move || timer.clear());
            }
        });

        use_cleanup_effect(window, cx, {
            let is_resent = is_resent.clone();
            move || {
                if !is_resent() {
                    return;
                }
                let settle = {
                    let is_resent = is_resent.clone();
                    move || is_resent.set(false)
                };
                let timer = start_timeout(settle, RESENT_NOTICE_MS);
                on_cleanup(move || timer.clear());
            }
        });

        let change_email = {
            let email = email.clone();
            let email_error = email_error.clone();
            move |value: String| {
                email.set(value);
                email_error.set(None);
            }
        };
        let mount_email = {
            let email_node = email_node.clone();
            let has_moved = has_moved.clone();
            move |event: FocusHandle| {
                let node = event;
                email_node.set(Some(node.clone()));
                if *has_moved.peek() {
                    focus_node(node);
                }
            }
        };
        let submit_email = {
            let email = email.clone();
            let email_error = email_error.clone();
            let is_sending = is_sending.clone();
            move |_: FormEvent| {
                prevent_default();
                if *is_sending.peek() {
                    return;
                }
                let problem = email_problem_of(&email.peek(), "Enter your work email");
                let has_problem = problem.is_some();
                email_error.set(problem);
                if has_problem {
                    let node = email_node.peek().clone();
                    if let Some(node) = node {
                        focus_node(node);
                    }
                    return;
                }
                is_sending.set(true);
            }
        };
        let change_code = {
            let code = code.clone();
            let code_error = code_error.clone();
            move |value: String| {
                code.set(value);
                code_error.set(None);
            }
        };
        let complete_code = {
            let checking_code = checking_code.clone();
            move |value: String| checking_code.set(Some(value))
        };
        let submit_code = {
            let code = code.clone();
            let code_error = code_error.clone();
            move |_: FormEvent| {
                prevent_default();
                if checking_code.peek().is_some() {
                    return;
                }
                let is_complete = code.peek().len() == CODE_LENGTH;
                if !is_complete {
                    let problem = format!("Enter the {CODE_LENGTH} digits from the email");
                    code_error.set(Some(problem));
                    return;
                }
                let typed = code.peek().clone();
                checking_code.set(Some(typed));
            }
        };
        let resend_code = {
            let code = code.clone();
            let code_error = code_error.clone();
            move |_| {
                code.set(String::new());
                code_error.set(None);
                is_resent.set(true);
                countdown.set(RESEND_SECONDS);
            }
        };
        let switch_email = {
            let has_moved = has_moved.clone();
            let step = step.clone();
            move |_| {
                step.set(Step::Email);
                has_moved.set(true);
            }
        };
        let sign_out = {
            let code = code.clone();
            move |_| {
                code.set(String::new());
                step.set(Step::Email);
                has_moved.set(true);
            }
        };
        let shown_step = Drawing::new({
            let current_step = current_step.clone();
            move || match current_step {
                Step::Email => Roots::new()
                    .child(
                        CardHead::new()
                            .mark(
                                MarkTile::new()
                                    .child(MailIcon::new().look(Look::new().size_5()))
                                    .into_any_element(),
                            )
                            .title(format!("Sign in to {PRODUCT_NAME}"))
                            .child("We email you a 6-digit code to sign in on this device."),
                    )
                    .child(control::form(
                        submit_email.clone(),
                        div()
                            .look(Look::new().flex().flex_col().gap_5())
                            .child(
                                Field::new()
                                    .look(Look::new().gap_0())
                                    .invalid(has_email_error)
                                    .child(
                                        FieldLabel::new()
                                            .look(Look::new().mb_1p5())
                                            .child("Work email"),
                                    )
                                    .child(
                                        Input::new()
                                            .r#type("email")
                                            .placeholder(EMAIL_PLACEHOLDER)
                                            .readonly(is_sending())
                                            .value(email())
                                            .on_value_change(change_email.clone())
                                            .on_mounted(mount_email.clone()),
                                    )
                                    .child(
                                        ErrorPresence::new()
                                            .when_some(email_error(), |parent, error| {
                                                parent.error(error)
                                            }),
                                    ),
                            )
                            .child(
                                div()
                                    .look(row_look())
                                    .child(
                                        div()
                                            .look(
                                                Look::new()
                                                    .text_color(theme().muted_foreground)
                                                    .text_xs()
                                                    .line_height(rems(1.0)),
                                            )
                                            .child(format!(
                                                "Codes expire after {CODE_LIFETIME_MINUTES} minutes"
                                            )),
                                    )
                                    .child(
                                        SubmitButton::new()
                                            .label("Send code")
                                            .working_label("Sending code")
                                            .is_working(is_sending()),
                                    ),
                            ),
                    ))
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .text_color(theme().muted_foreground)
                                    .flex()
                                    .flex_wrap()
                                    .items_center()
                                    .justify_between()
                                    .gap_x_4()
                                    .gap_y_1()
                                    .text_xs()
                                    .line_height(rems(1.0)),
                            )
                            .child(
                                html::inline()
                                    .child(format!("New to {PRODUCT_NAME}? "))
                                    .child(
                                        Button::new()
                                            .look(
                                                Look::new()
                                                    .h_auto()
                                                    .px_0()
                                                    .text_xs()
                                                    .line_height(rems(1.0)),
                                            )
                                            .variant(ButtonVariant::Link)
                                            .on_click({
                                                let on_create_account = on_create_account.clone();
                                                move |_| on_create_account.call(())
                                            })
                                            .child("Create an account"),
                                    ),
                            )
                            .child(
                                Button::new()
                                    .look(
                                        Look::new()
                                            .h_auto()
                                            .px_0()
                                            .text_xs()
                                            .line_height(rems(1.0)),
                                    )
                                    .variant(ButtonVariant::Link)
                                    .on_click({
                                        let on_forgot_password = on_forgot_password.clone();
                                        move |_| on_forgot_password.call(())
                                    })
                                    .child("Forgot your password"),
                            ),
                    )
                    .into_any_element(),
                Step::Code => Roots::new()
                    .child(
                        CardHead::new()
                            .mark(
                                MarkTile::new()
                                    .child(ShieldCheckIcon::new().look(Look::new().size_5()))
                                    .into_any_element(),
                            )
                            .title("Check your email")
                            .child("Enter the code sent to ")
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .text_color(theme().foreground)
                                            .font_weight(FontWeight::MEDIUM),
                                    )
                                    .child(trimmed_email.clone()),
                            )
                            .child(". ")
                            .child(
                                Button::new()
                                    .look(Look::new().h_auto().px_0().text_size(px(13.0)))
                                    .variant(ButtonVariant::Link)
                                    .on_click(switch_email.clone())
                                    .child("Use another email"),
                            ),
                    )
                    .child(control::form(
                        submit_code.clone(),
                        html::tag()
                            .look(Look::new().flex().flex_col().gap_5())
                            .child(
                                Field::new()
                                    .look(Look::new().gap_0())
                                    .invalid(has_code_error)
                                    .child(
                                        FieldLabel::new()
                                            .look(Look::new().mb_1p5())
                                            .child(format!("{CODE_LENGTH}-digit code")),
                                    )
                                    .child(
                                        OtpField::new()
                                            .look(Look::new().gap_1p5().sm(|look| look.gap_2()))
                                            .length(CODE_LENGTH)
                                            .value(code())
                                            .autocomplete("one-time-code")
                                            .read_only(is_checking)
                                            .on_value_change(change_code.clone())
                                            .on_value_complete(complete_code.clone())
                                            .children((0..CODE_LENGTH).flat_map(|index| {
                                                Roots::new()
                                                    .child(
                                                        OtpFieldInput::new()
                                                            .key(index)
                                                            .look(
                                                                Look::new()
                                                                    .sm(|look| look.size_11()),
                                                            )
                                                            .aria_label(slot_label_of(index))
                                                            .when(index == 0, |slot| {
                                                                slot.on_mounted(focus_node)
                                                            }),
                                                    )
                                                    .when(index == SEPARATOR_AFTER, |parent| {
                                                        parent.child(OtpFieldSeparator::new())
                                                    })
                                            })),
                                    )
                                    .child(
                                        ErrorPresence::new()
                                            .when_some(code_error(), |parent, error| {
                                                parent.error(error)
                                            }),
                                    ),
                            )
                            .child(
                                html::inline()
                                    .look(
                                        Look::new()
                                            .bg(theme().foreground.opacity(0.03))
                                            .text_color(theme().muted_foreground)
                                            .rounded(theme().radius_lg)
                                            .px_3()
                                            .py_2()
                                            .text_xs()
                                            .line_height(rems(1.0)),
                                    )
                                    .child("This preview sends no email. The code it accepts is ")
                                    .child(
                                        div()
                                            .look(
                                                Look::new()
                                                    .text_color(theme().foreground)
                                                    .font_weight(FontWeight::MEDIUM)
                                                    .tabular(),
                                            )
                                            .child(PREVIEW_CODE_LABEL),
                                    ),
                            )
                            .child(
                                div()
                                    .look(row_look())
                                    .child(
                                        Button::new()
                                            .look(
                                                Look::new()
                                                    .text_color(theme().muted_foreground)
                                                    .self_center(),
                                            )
                                            .r#type("button")
                                            .variant(ButtonVariant::Ghost)
                                            .size(ButtonSize::Sm)
                                            .disabled(is_resend_waiting)
                                            .on_click(resend_code.clone())
                                            .child(SwapLabel::new().text(resend_label.clone())),
                                    )
                                    .child(
                                        SubmitButton::new()
                                            .label("Sign in")
                                            .working_label("Checking")
                                            .is_working(is_checking),
                                    ),
                            ),
                    ))
                    .into_any_element(),
                Step::Done => Roots::new()
                    .child(
                        CardHead::new()
                            .mark(
                                StatusOrb::new()
                                    .tone(StatusOrbTone::Success)
                                    .into_any_element(),
                            )
                            .title("Signed in")
                            .auto_focus_title(true)
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .text_color(theme().foreground)
                                            .font_weight(FontWeight::MEDIUM),
                                    )
                                    .child(trimmed_email.clone()),
                            )
                            .child(format!(" is signed in to {PRODUCT_NAME} on this device.")),
                    )
                    .child(
                        div()
                            .look(row_look())
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .text_color(theme().muted_foreground)
                                            .text_xs()
                                            .line_height(rems(1.0)),
                                    )
                                    .child("Sessions on this device last 30 days"),
                            )
                            .child(
                                Button::new()
                                    .variant(ButtonVariant::Outline)
                                    .size(ButtonSize::Lg)
                                    .on_click(sign_out.clone())
                                    .child("Sign out"),
                            ),
                    )
                    .into_any_element(),
            }
        });

        StepSwap::new()
            .step_key(key_of(current_step))
            .content(move || shown_step.clone())
            .roots(window, cx)
    }
}
