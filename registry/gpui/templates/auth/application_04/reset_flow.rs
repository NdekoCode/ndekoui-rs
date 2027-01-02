use gpui::FocusHandle;
use ndekoui_gpui::control;
use ndekoui_gpui::control::prevent_default;
use ndekoui_gpui::drawing::{Drawing, RenderRoots, Roots, roots};
use ndekoui_gpui::effect::{on_cleanup, start_timeout, use_cleanup_effect};
use ndekoui_gpui::icons::{LockIcon, MailIcon};
use ndekoui_gpui::prelude::*;
use ndekoui_gpui::text_field::FormEvent;

use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::field::{Field, FieldLabel};
use crate::components::ui::input::Input;
use crate::components::ui::status_orb::{StatusOrb, StatusOrbTone};

use super::auth_kit::{
    CardHead, ErrorPresence, MarkTile, StepSwap, SubmitButton, SwapLabel, clock_of, use_countdown,
};
use super::data::{
    CHANGE_DELAY_MS, EMAIL_PLACEHOLDER, LINK_LIFETIME_MINUTES, RESEND_SECONDS, RESENT_NOTICE_MS,
    SEND_DELAY_MS,
};
use super::email_check::email_problem_of;
use super::password_parts::{
    PasswordField, PasswordRule, PasswordRules, are_rules_met, personal_words_of, rules_of,
};

fn row_look() -> Look {
    Look::new()
        .flex()
        .flex_col_reverse()
        .gap_3()
        .sm(|look| look.flex_row().items_center().justify_between())
}

const WEAK_PASSWORD: &str = "Meet every rule below to continue";

const MISMATCH: &str = "Type the same password in both fields";

#[derive(Clone, Copy, PartialEq, Eq)]
enum Step {
    Request,
    Sent,
    Choose,
    Done,
}

fn key_of(step: Step) -> &'static str {
    match step {
        Step::Request => "request",
        Step::Sent => "sent",
        Step::Choose => "choose",
        Step::Done => "done",
    }
}

fn resend_label_of(seconds: u32, is_resent: bool) -> String {
    if is_resent {
        return "Link sent again".to_string();
    }
    if seconds > 0 {
        let clock = clock_of(seconds);
        return format!("Send it again in {clock}");
    }
    "Send it again".to_string()
}

fn match_rule_of(password: &str, confirmation: &str) -> PasswordRule {
    let has_confirmation = !confirmation.is_empty();
    let is_same = password == confirmation;
    let is_match = has_confirmation && is_same;
    PasswordRule {
        id: "match",
        label: "Both fields match".to_string(),
        is_met: is_match,
    }
}

fn focus_node(node: FocusHandle) {
    spawn(async move {
        control::focus(&node);
    });
}

fn focus_kept(kept: Signal<Option<FocusHandle>>) {
    let node = kept.peek().clone();
    let Some(node) = node else {
        return;
    };
    focus_node(node);
}

pub struct ResetFlow {
    key: Key,
    starts_focused: bool,
    on_sign_in: EventHandler<()>,
}

roots!(ResetFlow);
ndekoui_gpui::default_new!(ResetFlow);

#[allow(dead_code)]
impl ResetFlow {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            starts_focused: false,
            on_sign_in: Callback::new(|_| {}),
        }
    }

    pub fn starts_focused(mut self, starts_focused: bool) -> Self {
        self.starts_focused = starts_focused;
        self
    }

    pub fn on_sign_in(mut self, on_sign_in: impl Fn(()) + 'static) -> Self {
        self.on_sign_in = Callback::new(on_sign_in);
        self
    }
}

impl RenderRoots for ResetFlow {
    fn render_roots(self, window: &mut Window, cx: &mut App) -> Roots {
        let Self {
            starts_focused,
            on_sign_in,
            ..
        } = self;

        let step = use_signal(window, cx, || Step::Request);
        let has_moved = use_signal(window, cx, || starts_focused);
        let email = use_signal(window, cx, String::new);
        let email_error = use_signal(window, cx, || None::<String>);
        let is_sending = use_signal(window, cx, || false);
        let is_resent = use_signal(window, cx, || false);
        let password = use_signal(window, cx, String::new);
        let confirmation = use_signal(window, cx, String::new);
        let password_error = use_signal(window, cx, || None::<String>);
        let confirmation_error = use_signal(window, cx, || None::<String>);
        let is_changing = use_signal(window, cx, || false);
        let countdown = use_countdown(window, cx);
        let email_node = use_signal(window, cx, || None::<FocusHandle>);
        let password_node = use_signal(window, cx, || None::<FocusHandle>);
        let confirmation_node = use_signal(window, cx, || None::<FocusHandle>);
        let current_step = step();
        let typed_email = email();
        let typed_password = password();
        let typed_confirmation = confirmation();
        let trimmed_email = typed_email.trim().to_string();
        let has_email_error = email_error.read().is_some();
        let sending = is_sending();
        let changing = is_changing();
        let resend_seconds = countdown();
        let is_resend_waiting = resend_seconds > 0;
        let was_resent = is_resent();
        let resend_label = resend_label_of(resend_seconds, was_resent);
        let personal_words = personal_words_of("", &typed_email);
        let password_rules = rules_of(&typed_password, &personal_words);
        let match_rule = match_rule_of(&typed_password, &typed_confirmation);
        let is_match = match_rule.is_met;
        let is_password_ready = are_rules_met(&password_rules);
        let mut rules = password_rules;
        rules.push(match_rule);

        use_cleanup_effect(window, cx, {
            let countdown = countdown.clone();
            let has_moved = has_moved.clone();
            let is_sending = is_sending.clone();
            let step = step.clone();
            move || {
                if !is_sending() {
                    return;
                }
                let send = {
                    let countdown = countdown.clone();
                    let has_moved = has_moved.clone();
                    let is_sending = is_sending.clone();
                    let step = step.clone();
                    move || {
                        is_sending.set(false);
                        step.set(Step::Sent);
                        has_moved.set(true);
                        countdown.set(RESEND_SECONDS);
                    }
                };
                let timer = start_timeout(send, SEND_DELAY_MS);
                on_cleanup(move || timer.clear());
            }
        });

        use_cleanup_effect(window, cx, {
            let confirmation = confirmation.clone();
            let is_changing = is_changing.clone();
            let password = password.clone();
            let step = step.clone();
            move || {
                if !is_changing() {
                    return;
                }
                let change = {
                    let confirmation = confirmation.clone();
                    let is_changing = is_changing.clone();
                    let password = password.clone();
                    let step = step.clone();
                    move || {
                        is_changing.set(false);
                        password.set(String::new());
                        confirmation.set(String::new());
                        step.set(Step::Done);
                    }
                };
                let timer = start_timeout(change, CHANGE_DELAY_MS);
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
        let request_link = {
            let email_error = email_error.clone();
            move |_: FormEvent| {
                prevent_default();
                if *is_sending.peek() {
                    return;
                }
                let problem = email_problem_of(&email.peek(), "Enter the email you sign in with");
                let has_problem = problem.is_some();
                email_error.set(problem);
                if has_problem {
                    focus_kept(email_node);
                    return;
                }
                is_sending.set(true);
            }
        };
        let resend_link = move |_| {
            is_resent.set(true);
            countdown.set(RESEND_SECONDS);
        };
        let switch_email = {
            let has_moved = has_moved.clone();
            let step = step.clone();
            move |_| {
                step.set(Step::Request);
                has_moved.set(true);
            }
        };
        let open_link = {
            let confirmation_error = confirmation_error.clone();
            let password_error = password_error.clone();
            move |_| {
                password_error.set(None);
                confirmation_error.set(None);
                step.set(Step::Choose);
                has_moved.set(true);
            }
        };
        let change_password = {
            let password_error = password_error.clone();
            move |value: String| {
                password.set(value);
                password_error.set(None);
            }
        };
        let change_confirmation = {
            let confirmation_error = confirmation_error.clone();
            move |value: String| {
                confirmation.set(value);
                confirmation_error.set(None);
            }
        };
        let change_password_now = {
            let confirmation_error = confirmation_error.clone();
            let confirmation_node = confirmation_node.clone();
            let password_error = password_error.clone();
            let password_node = password_node.clone();
            move |_: FormEvent| {
                prevent_default();
                if *is_changing.peek() {
                    return;
                }
                if !is_password_ready {
                    let problem = WEAK_PASSWORD.to_string();
                    password_error.set(Some(problem));
                    focus_kept(password_node);
                    return;
                }
                if !is_match {
                    let problem = MISMATCH.to_string();
                    confirmation_error.set(Some(problem));
                    focus_kept(confirmation_node);
                    return;
                }
                is_changing.set(true);
            }
        };

        let shown_step = Drawing::new({
            let current_step = current_step.clone();
            move || {
                match current_step {
                Step::Request => {
                    Roots::new()
                        .child(
                            CardHead::new()
                                .mark(
                                    MarkTile::new()
                                        .child(LockIcon::new().look(Look::new().size_5()))
                                        .into_any_element(),
                                )
                                .title("Reset your password")
                                .child(
                                    "Enter the email you sign in with and we send a link to choose a new password.",
                                ),
                        )
                        .child(
                            control::form(
                                request_link.clone(),
                                div()
                                    .look(Look::new().flex().flex_col().gap_5())
                                    .child(
                                        Field::new()
                                            .look(Look::new().gap_0())
                                            .invalid(has_email_error)
                                            .child(
                                                FieldLabel::new().look(Look::new().mb_1p5()).child("Email"),
                                            )
                                            .child(
                                                Input::new()
                                                    .r#type("email")
                                                    .placeholder(EMAIL_PLACEHOLDER)
                                                    .readonly(sending)
                                                    .value(typed_email.clone())
                                                    .on_value_change(change_email.clone())
                                                    .on_mounted(mount_email.clone()),
                                            )
                                            .child(
                                                ErrorPresence::new()
                                                    .when_some(
                                                        email_error(),
                                                        |parent, error| parent.error(error),
                                                    ),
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
                                                    .child(
                                                        format!(
                                                            "The link works for {LINK_LIFETIME_MINUTES} minutes"
                                                        ),
                                                    ),
                                            )
                                            .child(
                                                SubmitButton::new()
                                                    .label("Send reset link")
                                                    .working_label("Sending link")
                                                    .is_working(sending),
                                            ),
                                    ),
                            ),
                        )
                        .child(
                            Button::new()
                                .look(
                                    Look::new()
                                        .h_auto()
                                        .self_start()
                                        .px_0()
                                        .text_xs()
                                        .line_height(rems(1.0)),
                                )
                                .variant(ButtonVariant::Link)
                                .on_click({
                                    let on_sign_in = on_sign_in.clone();
                                    move |_| on_sign_in.call(())
                                })
                                .child("Back to sign in"),
                        )
                        .into_any_element()
                }
                Step::Sent => {
                    Roots::new()
                        .child(
                            CardHead::new()
                                .mark(
                                    MarkTile::new()
                                        .child(MailIcon::new().look(Look::new().size_5()))
                                        .into_any_element(),
                                )
                                .title("Check your email")
                                .auto_focus_title(true)
                                .child("If an account uses ")
                                .child(
                                    div()
                                        .look(
                                            Look::new()
                                                .text_color(theme().foreground)
                                                .font_weight(FontWeight::MEDIUM),
                                        )
                                        .child(trimmed_email.clone()),
                                )
                                .child(
                                    format!(
                                        ", a reset link is on its way. It works for {LINK_LIFETIME_MINUTES} minutes."
                                    ),
                                ),
                        )
                        .child(
                            div()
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
                                .child(
                                    "This preview sends no email. Open the link from here instead.",
                                ),
                        )
                        .child(
                            div()
                                .look(Look::new().flex().flex_col().gap_3())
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
                                                .variant(ButtonVariant::Ghost)
                                                .size(ButtonSize::Sm)
                                                .disabled(is_resend_waiting)
                                                .on_click(resend_link.clone())
                                                .child(SwapLabel::new().text(resend_label.clone())),
                                        )
                                        .child(
                                            Button::new()
                                                .look(Look::new().w_full().sm(|look| look.w_auto()))
                                                .size(ButtonSize::Lg)
                                                .on_click(open_link.clone())
                                                .child("Open the reset link"),
                                        ),
                                )
                                .child(
                                    Button::new()
                                        .look(
                                            Look::new()
                                                .h_auto()
                                                .self_center()
                                                .px_0()
                                                .text_xs()
                                                .line_height(rems(1.0))
                                                .sm(|look| look.self_start()),
                                        )
                                        .variant(ButtonVariant::Link)
                                        .on_click(switch_email.clone())
                                        .child("Use another email"),
                                ),
                        )
                        .into_any_element()
                }
                Step::Choose => {
                    Roots::new()
                        .child(
                            CardHead::new()
                                .mark(
                                    MarkTile::new()
                                        .child(LockIcon::new().look(Look::new().size_5()))
                                        .into_any_element(),
                                )
                                .title("Choose a new password")
                                .child("For ")
                                .child(
                                    div()
                                        .look(
                                            Look::new()
                                                .text_color(theme().foreground)
                                                .font_weight(FontWeight::MEDIUM),
                                        )
                                        .child(trimmed_email.clone()),
                                )
                                .child(". Other devices sign out once it changes."),
                        )
                        .child(
                            control::form(
                                change_password_now.clone(),
                                div()
                                    .look(Look::new().flex().flex_col().gap_5())
                                    .child(
                                        PasswordField::new(password_node)
                                            .label("New password")
                                            .value(typed_password.clone())
                                            .auto_complete("new-password")
                                            .when_some(
                                                password_error(),
                                                |parent, error| parent.error(error),
                                            )
                                            .auto_focus(true)
                                            .read_only(changing)
                                            .on_value_change(change_password.clone())
                                            .child(PasswordRules::new(rules.clone())),
                                    )
                                    .child(
                                        PasswordField::new(confirmation_node)
                                            .label("Type it again")
                                            .value(typed_confirmation.clone())
                                            .auto_complete("new-password")
                                            .when_some(
                                                confirmation_error(),
                                                |parent, error| parent.error(error),
                                            )
                                            .read_only(changing)
                                            .on_value_change(change_confirmation.clone()),
                                    )
                                    .child(
                                        SubmitButton::new()
                                            .label("Change password")
                                            .working_label("Changing password")
                                            .is_working(changing),
                                    ),
                            ),
                        )
                        .into_any_element()
                }
                Step::Done => {
                    Roots::new()
                        .child(
                            CardHead::new()
                                .mark(
                                    StatusOrb::new()
                                        .tone(StatusOrbTone::Success)
                                        .into_any_element(),
                                )
                                .title("Password changed")
                                .auto_focus_title(true)
                                .child(
                                    "Your other devices are signed out. Sign in again with the new password.",
                                ),
                        )
                        .child(
                            div()
                                .look(Look::new().flex().justify_end())
                                .child(
                                    Button::new()
                                        .variant(ButtonVariant::Outline)
                                        .size(ButtonSize::Lg)
                                        .on_click({
                                            let on_sign_in = on_sign_in.clone();
                                            move |_| on_sign_in.call(())
                                        })
                                        .child("Sign in"),
                                ),
                        )
                        .into_any_element()
                }
            }
            }
        });

        StepSwap::new()
            .step_key(key_of(current_step))
            .content(move || shown_step.clone())
            .roots(window, cx)
    }
}
