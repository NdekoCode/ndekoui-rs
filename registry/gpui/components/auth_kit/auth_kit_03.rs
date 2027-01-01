use ndekoui_gpui::control;
use ndekoui_gpui::control::prevent_default;
use ndekoui_gpui::drawing::{Drawing, Roots};
use ndekoui_gpui::icons::UserRoundPlusIcon;
use ndekoui_gpui::prelude::*;
use ndekoui_gpui::text_field::FormEvent;

use crate::components::auth_kit::parts::done_step::DoneStep;
use crate::components::auth_kit::parts::email::email_problem_of;
use crate::components::auth_kit::parts::email_field::EmailField;
use crate::components::auth_kit::parts::password_field::PasswordField;
use crate::components::auth_kit::parts::password_rules::{
    RuleList, StrengthMeter, are_met, level_of, rules_of,
};
use crate::components::auth_kit::parts::timing::use_after;
use crate::components::ui::auth_card::{AuthCard, AuthHead, AuthMark, StepSwap, SubmitButton};

const WORK_MS: u64 = 1100;

fn password_problem_of(password: &str, email: &str) -> Option<String> {
    if password.is_empty() {
        return Some("Choose a password".to_string());
    }
    let rules = rules_of(password, email);
    let is_accepted = are_met(&rules);
    if !is_accepted {
        return Some("Meet every rule below first".to_string());
    }
    None
}

fn key_of(is_done: bool) -> &'static str {
    if is_done {
        return "done";
    }
    "form"
}

pub struct AuthKit03 {
    key: Key,
}

component!(AuthKit03);
ndekoui_gpui::default_new!(AuthKit03);

#[allow(dead_code)]
impl AuthKit03 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for AuthKit03 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let is_done = use_signal(window, cx, || false);
        let is_creating = use_signal(window, cx, || false);
        let email = use_signal(window, cx, String::new);
        let email_error = use_signal(window, cx, || None::<String>);
        let password = use_signal(window, cx, String::new);
        let password_error = use_signal(window, cx, || None::<String>);

        let finish = {
            let is_creating = is_creating.clone();
            let is_done = is_done.clone();
            move || {
                is_creating.set(false);
                is_done.set(true);
            }
        };
        use_after(
            window,
            cx,
            {
                let is_creating = is_creating.clone();
                move || *is_creating.read()
            },
            WORK_MS,
            finish,
        );

        let change_email = {
            let email = email.clone();
            let email_error = email_error.clone();
            move |text: String| {
                email.set(text);
                email_error.set(None);
            }
        };
        let change_password = {
            let password = password.clone();
            let password_error = password_error.clone();
            move |text: String| {
                password.set(text);
                password_error.set(None);
            }
        };
        let submit = {
            let email = email.clone();
            let email_error = email_error.clone();
            let is_creating = is_creating.clone();
            let password = password.clone();
            let password_error = password_error.clone();
            move |_: FormEvent| {
                prevent_default();
                if *is_creating.peek() {
                    return;
                }
                let email_problem = email_problem_of(&email.peek());
                let password_problem = password_problem_of(&password.peek(), &email.peek());
                let has_email = email_problem.is_none();
                let has_password = password_problem.is_none();
                email_error.set(email_problem);
                password_error.set(password_problem);
                is_creating.set(has_email && has_password);
            }
        };
        let start_over = {
            let email = email.clone();
            let is_done = is_done.clone();
            let password = password.clone();
            move |_: ()| {
                email.set(String::new());
                password.set(String::new());
                is_done.set(false);
            }
        };

        let rules = rules_of(&password.read(), &email.read());
        let level = level_of(&password.read(), &rules);
        let shown_step = Drawing::new({
            let is_done = is_done.clone();
            move || match is_done() {
                true => DoneStep::new()
                    .title("Your account is ready")
                    .action("Create another account")
                    .on_action(start_over.clone())
                    .child("We sent a confirmation to ")
                    .child(
                        div()
                            .look(Look::new().text_color(theme().foreground))
                            .child(email.to_string()),
                    )
                    .child(". You can start before opening it.")
                    .into_any_element(),
                false => Roots::new()
                    .child(
                        AuthHead::new()
                            .mark(
                                AuthMark::new()
                                    .child(UserRoundPlusIcon::new())
                                    .into_any_element(),
                            )
                            .title("Create your Halden account")
                            .child("The rules check themselves off as you type."),
                    )
                    .child(control::form(
                        submit.clone(),
                        div()
                            .look(Look::new().flex().flex_col().gap_4())
                            .child(
                                EmailField::new()
                                    .label("Email")
                                    .value(email())
                                    .when_some(email_error(), |parent, error| parent.error(error))
                                    .read_only(is_creating())
                                    .on_value_change(change_email.clone()),
                            )
                            .child(
                                PasswordField::new()
                                    .label("Password")
                                    .value(password())
                                    .when_some(password_error(), |parent, error| {
                                        parent.error(error)
                                    })
                                    .autocomplete("new-password")
                                    .read_only(is_creating())
                                    .on_value_change(change_password.clone())
                                    .child(StrengthMeter::new().level(level)),
                            )
                            .child(RuleList::new(rules.clone()))
                            .child(
                                SubmitButton::new()
                                    .label("Create account")
                                    .working_label("Creating account")
                                    .is_working(is_creating()),
                            ),
                    ))
                    .into_any_element(),
            }
        });

        AuthCard::new().child(
            StepSwap::new()
                .step_key(key_of(is_done()))
                .content(move || shown_step.clone()),
        )
    }
}
