use ndekoui_gpui::control::prevent_default;
use ndekoui_gpui::drawing::{Drawing, Roots};
use ndekoui_gpui::icons::MailIcon;
use ndekoui_gpui::prelude::*;
use ndekoui_gpui::text_field::FormEvent;
use ndekoui_gpui::toast::ToastOptions;
use ndekoui_gpui::{control, toast};

use crate::components::auth_kit::parts::code_check::{CodeCheckField, use_code_check};
use crate::components::auth_kit::parts::done_step::DoneStep;
use crate::components::auth_kit::parts::email::email_problem_of;
use crate::components::auth_kit::parts::email_field::EmailField;
use crate::components::auth_kit::parts::preview_note::PreviewNote;
use crate::components::auth_kit::parts::resend_action::ResendAction;
use crate::components::auth_kit::parts::step_action::StepAction;
use crate::components::ui::auth_card::{AuthCard, AuthHead, AuthMark, StepSwap, SubmitButton};

const PREVIEW_CODE: &str = "482913";

#[derive(Clone, Copy, PartialEq, Eq)]
enum Step {
    Code,
    Email,
    Done,
}

fn key_of(step: Step) -> &'static str {
    match step {
        Step::Code => "code",
        Step::Email => "email",
        Step::Done => "done",
    }
}

pub struct AuthKit04 {
    key: Key,
}

component!(AuthKit04);
ndekoui_gpui::default_new!(AuthKit04);

#[allow(dead_code)]
impl AuthKit04 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for AuthKit04 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let step = use_signal(window, cx, || Step::Code);
        let has_moved = use_signal(window, cx, || false);
        let email = use_signal(window, cx, || "ravi.osei@halden.example".to_string());
        let draft = use_signal(window, cx, String::new);
        let draft_error = use_signal(window, cx, || None::<String>);
        let check = use_code_check(window, cx, PREVIEW_CODE, {
            let step = step.clone();
            move || step.set(Step::Done)
        });

        let open_code = {
            let check = check.clone();
            let has_moved = has_moved.clone();
            let step = step.clone();
            move |_: ()| {
                check.reset();
                has_moved.set(true);
                step.set(Step::Code);
            }
        };
        let submit_code = {
            let check = check.clone();
            move |_: FormEvent| {
                prevent_default();
                check.submit();
            }
        };
        let resend = {
            let check = check.clone();
            move |_: ()| {
                check.reset();
                toast::success("A new code would be on its way", ToastOptions::new());
            }
        };
        let open_email = {
            let draft = draft.clone();
            let draft_error = draft_error.clone();
            let email = email.clone();
            let step = step.clone();
            move |_: ()| {
                draft.set(email.peek().clone());
                draft_error.set(None);
                step.set(Step::Email);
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
            let check = check.clone();
            let draft = draft.clone();
            let draft_error = draft_error.clone();
            let email = email.clone();
            let has_moved = has_moved.clone();
            let step = step.clone();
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
                check.reset();
                has_moved.set(true);
                step.set(Step::Code);
            }
        };

        let current = step();
        let shown_step = Drawing::new({
            let current = current.clone();
            move || match current {
                Step::Code => Roots::new()
                    .child(
                        AuthHead::new()
                            .mark(AuthMark::new().child(MailIcon::new()).into_any_element())
                            .title("Check your email")
                            .child("We sent a six digit code to ")
                            .child(
                                div()
                                    .look(Look::new().text_color(theme().foreground))
                                    .child(email.to_string()),
                            ),
                    )
                    .child(control::form(
                        submit_code.clone(),
                        div()
                            .look(Look::new().flex().flex_col().gap_4())
                            .child(
                                CodeCheckField::new(check)
                                    .label("Code")
                                    .auto_focus(*has_moved.peek()),
                            )
                            .child(
                                SubmitButton::new()
                                    .label("Confirm code")
                                    .working_label("Checking")
                                    .is_working(check.is_checking()),
                            ),
                    ))
                    .child(
                        div()
                            .look(Look::new().flex().flex_col().gap_2())
                            .child(
                                ResendAction::new()
                                    .label("Send a new code")
                                    .on_resend(resend.clone()),
                            )
                            .child(
                                StepAction::new()
                                    .is_quiet(true)
                                    .on_action(open_email.clone())
                                    .child("Use another email"),
                            ),
                    )
                    .child(
                        PreviewNote::new()
                            .text("This preview sends no email. The code it accepts is")
                            .secret(PREVIEW_CODE),
                    )
                    .into_any_element(),
                Step::Email => Roots::new()
                    .child(
                        AuthHead::new()
                            .title("Where should the code go")
                            .child("The code we already sent stops working."),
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
                                    .label("Send code")
                                    .working_label("Sending code")
                                    .is_working(false),
                            )
                            .child(
                                StepAction::new()
                                    .is_quiet(true)
                                    .on_action(open_code.clone())
                                    .child("Back to the code"),
                            ),
                    ))
                    .into_any_element(),
                Step::Done => DoneStep::new()
                    .title("Email confirmed")
                    .action("Start again")
                    .on_action(open_code.clone())
                    .child(div().look(Look::new()).child(email.to_string()))
                    .child(" now belongs to your account.")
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
