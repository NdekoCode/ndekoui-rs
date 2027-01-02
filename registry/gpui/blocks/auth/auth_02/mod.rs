pub mod auth_kit;
pub mod data;
pub mod password_parts;

use gpui::FocusHandle;
use ndekoui_gpui::control;
use ndekoui_gpui::control::prevent_default;
use ndekoui_gpui::drawing::{Drawing, Roots};
use ndekoui_gpui::effect::{on_cleanup, start_timeout, use_cleanup_effect};
use ndekoui_gpui::icons::{MailIcon, UserRoundPlusIcon};
use ndekoui_gpui::prelude::*;
use ndekoui_gpui::text_field::FormEvent;

use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::field::{Field, FieldLabel};
use crate::components::ui::input::Input;

use self::auth_kit::{AuthFrame, CardHead, ErrorPresence, MarkTile, StepSwap, SubmitButton};
use self::data::{CREATE_DELAY_MS, EMAIL_PLACEHOLDER, LINK_LIFETIME_HOURS};
use self::password_parts::{
    PasswordField, PasswordRules, are_rules_met, personal_words_of, rules_of,
};

#[derive(Clone, Copy, PartialEq, Eq)]
enum Step {
    Form,
    Confirm,
}

fn key_of(step: Step) -> &'static str {
    match step {
        Step::Form => "form",
        Step::Confirm => "confirm",
    }
}

fn has_inner_dot(domain: &str) -> bool {
    let characters: Vec<char> = domain.chars().collect();
    let count = characters.len();
    if count < 3 {
        return false;
    }
    let inner = &characters[1..count - 1];
    inner.contains(&'.')
}

fn is_email_like(text: &str) -> bool {
    let has_space = text.chars().any(char::is_whitespace);
    if has_space {
        return false;
    }
    let Some((local, domain)) = text.split_once('@') else {
        return false;
    };
    let has_no_local = local.is_empty();
    let has_second_at = domain.contains('@');
    if has_no_local || has_second_at {
        return false;
    }
    has_inner_dot(domain)
}

fn email_problem_of(email: &str) -> Option<String> {
    let trimmed = email.trim();
    if trimmed.is_empty() {
        return Some("Enter your work email".to_string());
    }
    let is_valid = is_email_like(trimmed);
    if !is_valid {
        return Some("Enter an email like name@company.com".to_string());
    }
    None
}

fn name_problem_of(name: &str) -> Option<String> {
    let trimmed = name.trim();
    if trimmed.is_empty() {
        return Some("Enter your name as teammates will see it".to_string());
    }
    None
}

fn password_problem_of(is_password_ready: bool) -> Option<String> {
    if is_password_ready {
        return None;
    }
    Some("Meet every rule below to continue".to_string())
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

pub struct Auth02 {
    key: Key,
}

component!(Auth02);
ndekoui_gpui::default_new!(Auth02);

#[allow(dead_code)]
impl Auth02 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Auth02 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let step = use_signal(window, cx, || Step::Form);
        let has_moved = use_signal(window, cx, || false);
        let name = use_signal(window, cx, String::new);
        let email = use_signal(window, cx, String::new);
        let password = use_signal(window, cx, String::new);
        let name_error = use_signal(window, cx, || None::<String>);
        let email_error = use_signal(window, cx, || None::<String>);
        let password_error = use_signal(window, cx, || None::<String>);
        let is_creating = use_signal(window, cx, || false);
        let name_node = use_signal(window, cx, || None::<FocusHandle>);
        let email_node = use_signal(window, cx, || None::<FocusHandle>);
        let password_node = use_signal(window, cx, || None::<FocusHandle>);
        let current_step = step();
        let typed_name = name();
        let typed_email = email();
        let typed_password = password();
        let personal_words = personal_words_of(&typed_name, &typed_email);
        let rules = rules_of(&typed_password, &personal_words);
        let is_password_ready = are_rules_met(&rules);
        let trimmed_email = typed_email.trim().to_string();
        let has_name_error = name_error.read().is_some();
        let has_email_error = email_error.read().is_some();
        let creating = is_creating();

        use_cleanup_effect(window, cx, {
            let has_moved = has_moved.clone();
            let is_creating = is_creating.clone();
            let password = password.clone();
            let step = step.clone();
            move || {
                if !is_creating() {
                    return;
                }
                let create = {
                    let has_moved = has_moved.clone();
                    let is_creating = is_creating.clone();
                    let password = password.clone();
                    let step = step.clone();
                    move || {
                        is_creating.set(false);
                        password.set(String::new());
                        step.set(Step::Confirm);
                        has_moved.set(true);
                    }
                };
                let timer = start_timeout(create, CREATE_DELAY_MS);
                on_cleanup(move || timer.clear());
            }
        });

        let change_name = {
            let name = name.clone();
            let name_error = name_error.clone();
            move |value: String| {
                name.set(value);
                name_error.set(None);
            }
        };
        let change_email = {
            let email = email.clone();
            let email_error = email_error.clone();
            move |value: String| {
                email.set(value);
                email_error.set(None);
            }
        };
        let change_password = {
            let password_error = password_error.clone();
            move |value: String| {
                password.set(value);
                password_error.set(None);
            }
        };
        let mount_name = {
            let has_moved = has_moved.clone();
            let name_node = name_node.clone();
            move |event: FocusHandle| {
                let node = event;
                name_node.set(Some(node.clone()));
                if *has_moved.peek() {
                    focus_node(node);
                }
            }
        };
        let mount_email = {
            let email_node = email_node.clone();
            move |event: FocusHandle| email_node.set(Some(event))
        };
        let submit = {
            let email_error = email_error.clone();
            let name_error = name_error.clone();
            let password_error = password_error.clone();
            let password_node = password_node.clone();
            move |_: FormEvent| {
                prevent_default();
                if *is_creating.peek() {
                    return;
                }
                let name_problem = name_problem_of(&name.peek());
                let email_problem = email_problem_of(&email.peek());
                let password_problem = password_problem_of(is_password_ready);
                let has_name_problem = name_problem.is_some();
                let has_email_problem = email_problem.is_some();
                let has_password_problem = password_problem.is_some();
                name_error.set(name_problem);
                email_error.set(email_problem);
                password_error.set(password_problem);
                if has_name_problem {
                    focus_kept(name_node);
                    return;
                }
                if has_email_problem {
                    focus_kept(email_node);
                    return;
                }
                if has_password_problem {
                    focus_kept(password_node);
                    return;
                }
                is_creating.set(true);
            }
        };
        let switch_email = move |_| {
            step.set(Step::Form);
            has_moved.set(true);
        };

        let shown_step = Drawing::new({
            let current_step = current_step.clone();
            move || {
                match current_step {
                Step::Form => {
                    Roots::new()
                        .child(
                            CardHead::new()
                                .mark(
                                    MarkTile::new()
                                        .child(UserRoundPlusIcon::new().look(Look::new().size_5()))
                                        .into_any_element(),
                                )
                                .title("Create your Tidewell account")
                                .child(
                                    "Start a workspace for your team. You can invite people once it is ready.",
                                ),
                        )
                        .child(
                            control::form(
                                submit.clone(),
                                div()
                                    .look(Look::new().flex().flex_col().gap_5())
                                    .child(
                                        Field::new()
                                            .look(Look::new().gap_0())
                                            .invalid(has_name_error)
                                            .child(
                                                FieldLabel::new()
                                                    .look(Look::new().mb_1p5())
                                                    .child("Full name"),
                                            )
                                            .child(
                                                Input::new()
                                                    .placeholder("Amara Okafor")
                                                    .readonly(creating)
                                                    .value(typed_name.clone())
                                                    .on_value_change(change_name.clone())
                                                    .on_mounted(mount_name.clone()),
                                            )
                                            .child(
                                                ErrorPresence::new()
                                                    .when_some(
                                                        name_error(),
                                                        |parent, error| parent.error(error),
                                                    ),
                                            ),
                                    )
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
                                                    .readonly(creating)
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
                                        PasswordField::new(password_node)
                                            .label("Password")
                                            .value(typed_password.clone())
                                            .auto_complete("new-password")
                                            .when_some(
                                                password_error(),
                                                |parent, error| parent.error(error),
                                            )
                                            .read_only(creating)
                                            .on_value_change(change_password.clone())
                                            .child(PasswordRules::new(rules.clone())),
                                    )
                                    .child(
                                        SubmitButton::new()
                                            .label("Create account")
                                            .working_label("Creating account")
                                            .is_working(creating),
                                    ),
                            ),
                        )
                        .into_any_element()
                }
                Step::Confirm => {
                    Roots::new()
                        .child(
                            CardHead::new()
                                .mark(
                                    MarkTile::new()
                                        .child(MailIcon::new().look(Look::new().size_5()))
                                        .into_any_element(),
                                )
                                .title("Confirm your email")
                                .auto_focus_title(true)
                                .child("We sent a link to ")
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
                                        ". Open it within {LINK_LIFETIME_HOURS} hours to finish creating your account."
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
                                .child("This preview sends no email and keeps no password"),
                        )
                        .child(
                            div()
                                .look(Look::new().flex().justify_end())
                                .child(
                                    Button::new()
                                        .variant(ButtonVariant::Outline)
                                        .size(ButtonSize::Lg)
                                        .on_click(switch_email.clone())
                                        .child("Use another email"),
                                ),
                        )
                        .into_any_element()
                }
            }
            }
        });

        AuthFrame::new()
            .footer("By creating an account you accept the terms of service and the privacy notice")
            .children(
                StepSwap::new()
                    .step_key(key_of(current_step))
                    .content(move || shown_step.clone())
                    .roots(window, cx),
            )
    }
}
