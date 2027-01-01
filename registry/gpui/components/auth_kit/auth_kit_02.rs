use gpui::ClickEvent;
use ndekoui_gpui::control::prevent_default;
use ndekoui_gpui::drawing::{Drawing, Roots};
use ndekoui_gpui::icons::{BoxIcon, MailIcon};
use ndekoui_gpui::prelude::*;
use ndekoui_gpui::text_field::FormEvent;
use ndekoui_gpui::toast::ToastOptions;
use ndekoui_gpui::{control, toast};

use crate::components::auth_kit::parts::account_chip::AccountChip;
use crate::components::auth_kit::parts::done_step::DoneStep;
use crate::components::auth_kit::parts::email::email_problem_of;
use crate::components::auth_kit::parts::email_field::EmailField;
use crate::components::auth_kit::parts::password_field::PasswordField;
use crate::components::auth_kit::parts::preview_note::PreviewNote;
use crate::components::auth_kit::parts::timing::use_after;
use crate::components::ui::auth_card::{AuthCard, AuthHead, AuthMark, StepSwap, SubmitButton};
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::chat_motion::Fold;

const WORK_MS: u64 = 1000;

const KNOWN_EMAIL: &str = "zola.mbeki@halden.example";

const PREVIEW_PASSWORD: &str = "Harbour-lane-42";

const WRONG: &str = "That password is not right";

#[derive(Clone, Copy, PartialEq, Eq)]
enum Step {
    Password,
    Email,
    Done,
}

fn key_of(step: Step) -> &'static str {
    match step {
        Step::Password => "password",
        Step::Email => "email",
        Step::Done => "done",
    }
}

fn name_of(email: &str) -> String {
    if email == KNOWN_EMAIL {
        return "Zola Mbeki".to_string();
    }
    "Halden account".to_string()
}

fn password_problem_of(password: &str) -> Option<String> {
    if password.is_empty() {
        return Some("Enter your password".to_string());
    }
    None
}

pub struct AuthKit02 {
    key: Key,
}

component!(AuthKit02);
ndekoui_gpui::default_new!(AuthKit02);

#[allow(dead_code)]
impl AuthKit02 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for AuthKit02 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let step = use_signal(window, cx, || Step::Password);
        let has_moved = use_signal(window, cx, || false);
        let email = use_signal(window, cx, || KNOWN_EMAIL.to_string());
        let draft = use_signal(window, cx, String::new);
        let draft_error = use_signal(window, cx, || None::<String>);
        let password = use_signal(window, cx, String::new);
        let password_error = use_signal(window, cx, || None::<String>);
        let has_failed = use_signal(window, cx, || false);
        let is_checking = use_signal(window, cx, || false);

        let check = {
            let has_failed = has_failed.clone();
            let is_checking = is_checking.clone();
            let password = password.clone();
            let password_error = password_error.clone();
            let step = step.clone();
            move || {
                is_checking.set(false);
                let is_right = password.peek().as_str() == PREVIEW_PASSWORD;
                if is_right {
                    step.set(Step::Done);
                    return;
                }
                has_failed.set(true);
                password_error.set(Some(WRONG.to_string()));
            }
        };
        use_after(
            window,
            cx,
            {
                let is_checking = is_checking.clone();
                move || *is_checking.read()
            },
            WORK_MS,
            check,
        );

        let open_password = {
            let has_failed = has_failed.clone();
            let has_moved = has_moved.clone();
            let password = password.clone();
            let password_error = password_error.clone();
            let step = step.clone();
            move || {
                password.set(String::new());
                password_error.set(None);
                has_failed.set(false);
                has_moved.set(true);
                step.set(Step::Password);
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
        let submit_password = {
            let is_checking = is_checking.clone();
            let password = password.clone();
            let password_error = password_error.clone();
            move |_: FormEvent| {
                prevent_default();
                if *is_checking.peek() {
                    return;
                }
                let problem = password_problem_of(&password.peek());
                let is_ready = problem.is_none();
                password_error.set(problem);
                is_checking.set(is_ready);
            }
        };
        let change_draft = {
            let draft = draft.clone();
            let draft_error = draft_error.clone();
            move |text: String| {
                draft.set(text);
                draft_error.set(None);
            }
        };
        let submit_draft = {
            let draft = draft.clone();
            let draft_error = draft_error.clone();
            let email = email.clone();
            let open_password = open_password.clone();
            move |_: FormEvent| {
                prevent_default();
                let problem = email_problem_of(&draft.peek());
                let is_ready = problem.is_none();
                draft_error.set(problem);
                if !is_ready {
                    return;
                }
                let next = draft.peek().trim().to_string();
                email.set(next);
                open_password();
            }
        };
        let switch_email = {
            let draft = draft.clone();
            let draft_error = draft_error.clone();
            let step = step.clone();
            move |_: ClickEvent| {
                draft.set(String::new());
                draft_error.set(None);
                step.set(Step::Email);
            }
        };
        let send_link = move |_: ClickEvent| {
            toast::success("A sign in link would be on its way", ToastOptions::new());
        };
        let forgot = move |_: ClickEvent| {
            toast::message("The reset screen would open here", ToastOptions::new());
        };

        let current = step();
        let shown_step = Drawing::new({
            let current = current.clone();
            move || match current {
                Step::Password => Roots::new()
                    .child(
                        AuthHead::new()
                            .mark(AuthMark::new().child(BoxIcon::new()).into_any_element())
                            .title("Welcome back")
                            .child("One step left to open your workspace."),
                    )
                    .child(
                        AccountChip::new()
                            .name(name_of(&email.read()))
                            .email(email())
                            .child(
                                Button::new()
                                    .look(Look::new().text_color(theme().primary_ink).px_2p5())
                                    .r#type("button")
                                    .variant(ButtonVariant::Ghost)
                                    .disabled(is_checking())
                                    .on_click(switch_email.clone())
                                    .child("Change"),
                            ),
                    )
                    .child(control::form(
                        submit_password.clone(),
                        div()
                            .look(Look::new().flex().flex_col())
                            .child(
                                PasswordField::new()
                                    .label("Password")
                                    .value(password())
                                    .when_some(password_error(), |parent, error| {
                                        parent.error(error)
                                    })
                                    .autocomplete("current-password")
                                    .read_only(is_checking())
                                    .auto_focus(*has_moved.peek())
                                    .aside(
                                        Button::new()
                                            .look(
                                                Look::new()
                                                    .h_auto()
                                                    .px_0()
                                                    .text_xs()
                                                    .line_height(rems(1.0)),
                                            )
                                            .r#type("button")
                                            .variant(ButtonVariant::Link)
                                            .on_click(forgot.clone())
                                            .child("Forgot password")
                                            .into_any_element(),
                                    )
                                    .on_value_change(change_password.clone()),
                            )
                            .child(
                                SubmitButton::new()
                                    .look(Look::new().mt_4())
                                    .label("Sign in")
                                    .working_label("Checking")
                                    .is_working(is_checking()),
                            )
                            .child(
                                Fold::new().open(has_failed()).child(
                                    div().look(Look::new().pt_4()).child(
                                        Button::new()
                                            .look(Look::new().w_full())
                                            .r#type("button")
                                            .variant(ButtonVariant::Outline)
                                            .size(ButtonSize::Lg)
                                            .on_click(send_link.clone())
                                            .child(MailIcon::new())
                                            .child("Email me a sign in link"),
                                    ),
                                ),
                            ),
                    ))
                    .child(
                        PreviewNote::new()
                            .text("The password this preview accepts is")
                            .secret(PREVIEW_PASSWORD),
                    )
                    .into_any_element(),
                Step::Email => Roots::new()
                    .child(
                        AuthHead::new()
                            .title("Use another email")
                            .child("We look up the account, then ask for its password."),
                    )
                    .child(control::form(
                        submit_draft.clone(),
                        div()
                            .look(Look::new().flex().flex_col().gap_4())
                            .child(
                                EmailField::new()
                                    .label("Email")
                                    .value(draft())
                                    .when_some(draft_error(), |parent, error| parent.error(error))
                                    .auto_focus(true)
                                    .on_value_change(change_draft.clone()),
                            )
                            .child(
                                SubmitButton::new()
                                    .label("Continue")
                                    .working_label("Continue")
                                    .is_working(false),
                            )
                            .child(
                                Button::new()
                                    .r#type("button")
                                    .variant(ButtonVariant::Ghost)
                                    .size(ButtonSize::Lg)
                                    .on_click({
                                        let open_password = open_password.clone();
                                        move |_| open_password()
                                    })
                                    .child(
                                        div()
                                            .look(Look::new().min_w_0().truncate())
                                            .child(format!("Back to {email}")),
                                    ),
                            ),
                    ))
                    .into_any_element(),
                Step::Done => DoneStep::new()
                    .title("You are signed in")
                    .action("Sign out")
                    .on_action({
                        let open_password = open_password.clone();
                        move |_| open_password()
                    })
                    .child(div().look(Look::new()).child(email.to_string()))
                    .child(" is active on this device.")
                    .into_any_element(),
            }
        });

        AuthCard::new().child(
            StepSwap::new()
                .step_key(key_of(current))
                .content(move || shown_step.clone()),
        )
    }
}
