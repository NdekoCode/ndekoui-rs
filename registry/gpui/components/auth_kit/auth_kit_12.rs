use gpui::Role;
use ndekoui_gpui::control;
use ndekoui_gpui::control::prevent_default;
use ndekoui_gpui::drawing::{Drawing, Roots};
use ndekoui_gpui::icons::PasswordCheckIcon;
use ndekoui_gpui::prelude::*;
use ndekoui_gpui::text_field::FormEvent;

use crate::components::auth_kit::parts::account_chip::AccountChip;
use crate::components::auth_kit::parts::done_step::DoneStep;
use crate::components::auth_kit::parts::password_field::PasswordField;
use crate::components::auth_kit::parts::password_rules::{RuleList, are_met, rules_of};
use crate::components::auth_kit::parts::timing::use_after;
use crate::components::ui::auth_card::{AuthCard, AuthHead, AuthMark, StepSwap, SubmitButton};
use crate::components::ui::chat_motion::Fold;
use crate::components::ui::label::Label;
use crate::components::ui::selected_mark::SelectedMark;
use crate::components::ui::switch::Switch;

const WORK_MS: u64 = 1100;

const NAME: &str = "Theo Marchand";

const EMAIL: &str = "theo.marchand@halden.example";

const MISMATCH: &str = "The two passwords are different";

fn key_of(is_done: bool) -> &'static str {
    if is_done {
        return "done";
    }
    "form"
}

fn password_problem_of(password: &str) -> Option<String> {
    let rules = rules_of(password, EMAIL);
    let is_accepted = are_met(&rules);
    if is_accepted {
        return None;
    }
    Some("Meet every rule below first".to_string())
}

fn repeat_problem_of(password: &str, repeat: &str) -> Option<String> {
    if repeat.is_empty() {
        return Some("Type the password a second time".to_string());
    }
    if password != repeat {
        return Some(MISMATCH.to_string());
    }
    None
}

fn early_problem_of(password: &str, repeat: &str) -> Option<String> {
    let is_on_track = password.starts_with(repeat);
    if is_on_track {
        return None;
    }
    Some(MISMATCH.to_string())
}

fn is_matching(password: &str, repeat: &str) -> bool {
    let has_repeat = !repeat.is_empty();
    has_repeat && password == repeat
}

fn session_line_of(signs_out: bool) -> &'static str {
    if signs_out {
        return "Every other device has been signed out.";
    }
    "Your other devices stay signed in."
}

pub struct AuthKit12 {
    key: Key,
}

component!(AuthKit12);
ndekoui_gpui::default_new!(AuthKit12);

#[allow(dead_code)]
impl AuthKit12 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for AuthKit12 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let switch_id = use_id(window, cx);
        let is_done = use_signal(window, cx, || false);
        let is_saving = use_signal(window, cx, || false);
        let password = use_signal(window, cx, String::new);
        let password_error = use_signal(window, cx, || None::<String>);
        let repeat = use_signal(window, cx, String::new);
        let repeat_error = use_signal(window, cx, || None::<String>);
        let signs_out = use_signal(window, cx, || true);
        let finish = {
            let is_done = is_done.clone();
            let is_saving = is_saving.clone();
            move || {
                is_saving.set(false);
                is_done.set(true);
            }
        };
        use_after(
            window,
            cx,
            {
                let is_saving = is_saving.clone();
                move || *is_saving.read()
            },
            WORK_MS,
            finish,
        );

        let change_password = {
            let password = password.clone();
            let password_error = password_error.clone();
            let repeat = repeat.clone();
            let repeat_error = repeat_error.clone();
            move |text: String| {
                let problem = early_problem_of(&text, &repeat.peek());
                password.set(text);
                password_error.set(None);
                repeat_error.set(problem);
            }
        };
        let change_repeat = {
            let password = password.clone();
            let repeat = repeat.clone();
            let repeat_error = repeat_error.clone();
            move |text: String| {
                let problem = early_problem_of(&password.peek(), &text);
                repeat.set(text);
                repeat_error.set(problem);
            }
        };
        let submit = {
            let is_saving = is_saving.clone();
            let password = password.clone();
            let password_error = password_error.clone();
            let repeat = repeat.clone();
            let repeat_error = repeat_error.clone();
            move |_: FormEvent| {
                prevent_default();
                if *is_saving.peek() {
                    return;
                }
                let password_problem = password_problem_of(&password.peek());
                let repeat_problem = repeat_problem_of(&password.peek(), &repeat.peek());
                let has_password = password_problem.is_none();
                let has_repeat = repeat_problem.is_none();
                password_error.set(password_problem);
                repeat_error.set(repeat_problem);
                is_saving.set(has_password && has_repeat);
            }
        };
        let start_over = {
            let is_done = is_done.clone();
            let password = password.clone();
            let repeat = repeat.clone();
            move |_: ()| {
                password.set(String::new());
                repeat.set(String::new());
                is_done.set(false);
            }
        };

        let rules = rules_of(&password.read(), EMAIL);
        let matching = is_matching(&password.read(), &repeat.read());
        let shown_step = Drawing::new({
            let is_done = is_done.clone();
            move || match is_done() {
                true => DoneStep::new()
                    .title("Password changed")
                    .action("Change it again")
                    .on_action(start_over.clone())
                    .child(session_line_of(signs_out()))
                    .into_any_element(),
                false => Roots::new()
                    .child(
                        AuthHead::new()
                            .mark(
                                AuthMark::new()
                                    .child(PasswordCheckIcon::new())
                                    .into_any_element(),
                            )
                            .title("Choose a new password")
                            .child("The old one stops working as soon as you save."),
                    )
                    .child(AccountChip::new().name(NAME).email(EMAIL))
                    .child(control::form(
                        submit.clone(),
                        div()
                            .look(Look::new().flex().flex_col().gap_4())
                            .child(
                                PasswordField::new()
                                    .label("New password")
                                    .value(password())
                                    .when_some(password_error(), |parent, error| {
                                        parent.error(error)
                                    })
                                    .autocomplete("new-password")
                                    .read_only(is_saving())
                                    .on_value_change(change_password.clone())
                                    .child(RuleList::new(rules.clone()).look(Look::new().pt_3())),
                            )
                            .child(
                                PasswordField::new()
                                    .label("Repeat the password")
                                    .value(repeat())
                                    .when_some(repeat_error(), |parent, error| parent.error(error))
                                    .autocomplete("new-password")
                                    .read_only(is_saving())
                                    .on_value_change(change_repeat.clone())
                                    .child(
                                        Fold::new().open(matching).child(
                                            div()
                                                .look(
                                                    Look::new()
                                                        .text_color(theme().success_foreground)
                                                        .flex()
                                                        .items_center()
                                                        .gap_1p5()
                                                        .pt_1p5()
                                                        .text_xs()
                                                        .line_height(rems(1.0)),
                                                )
                                                .role(Role::Status)
                                                .child(SelectedMark::new())
                                                .child("Both passwords match"),
                                        ),
                                    ),
                            )
                            .child(
                                div()
                                    .look(
                                        Look::new().flex().items_center().justify_between().gap_4(),
                                    )
                                    .child(
                                        Label::new()
                                            .look(
                                                Look::new()
                                                    .text_size(px(13.0))
                                                    .font_weight(FontWeight::NORMAL),
                                            )
                                            .r#for(switch_id.clone())
                                            .child("Sign out my other devices"),
                                    )
                                    .child(
                                        Switch::new()
                                            .id(switch_id.clone())
                                            .checked(signs_out())
                                            .on_checked_change({
                                                let signs_out = signs_out.clone();
                                                move |next: bool| signs_out.set(next)
                                            }),
                                    ),
                            )
                            .child(
                                SubmitButton::new()
                                    .label("Save new password")
                                    .working_label("Saving")
                                    .is_working(is_saving()),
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
