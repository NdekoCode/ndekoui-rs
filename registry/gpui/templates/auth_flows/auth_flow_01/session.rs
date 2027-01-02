use ndekoui_gpui::prelude::*;

use crate::components::ui::auth_card::use_countdown;

use super::code_field::code_problem_of;
use super::data::{FALLBACK_NAME, PREVIEW_CODE, PREVIEW_PASSWORD, RESEND_SECONDS, Step, WORK_MS};
use super::parts::{focus_problem, use_delay};
use super::rules::{email_problem_of, password_problem_of, required_problem_of};

const MISMATCH: &str = "That password does not match. Try again or reset it";

#[derive(Clone, Copy, PartialEq)]
pub struct Session {
    pub step: Signal<Step>,
    pub has_moved: Signal<bool>,
    pub is_working: Signal<bool>,
    pub notice: Signal<Option<&'static str>>,
    pub name: Signal<String>,
    pub name_error: Signal<Option<String>>,
    pub email: Signal<String>,
    pub email_error: Signal<Option<String>>,
    pub password: Signal<String>,
    pub password_error: Signal<Option<String>>,
    pub code: Signal<String>,
    pub code_error: Signal<Option<String>>,
    pub seconds: Signal<u32>,
}

impl Session {
    pub fn go_to(self, step: Step) {
        self.is_working.set(false);
        self.notice.set(None);
        self.password.set(String::new());
        self.code.set(String::new());
        self.name_error.set(None);
        self.email_error.set(None);
        self.password_error.set(None);
        self.code_error.set(None);
        match step {
            Step::SignIn => self.name.set(FALLBACK_NAME.to_string()),
            Step::SignUp => self.name.set(String::new()),
            _ => {}
        }
        self.has_moved.set(true);
        self.step.set(step);
    }

    pub fn submit(self) {
        let is_busy = *self.is_working.peek();
        if is_busy {
            return;
        }
        let has_problem = self.find_problem();
        if has_problem {
            focus_problem();
            return;
        }
        self.is_working.set(true);
    }

    pub fn resend(self) {
        self.seconds.set(RESEND_SECONDS);
    }

    fn find_problem(self) -> bool {
        let step = *self.step.peek();
        let needs_name = step == Step::SignUp;
        let needs_email = matches!(step, Step::SignIn | Step::SignUp | Step::Forgot);
        let needs_known_password = step == Step::SignIn;
        let needs_new_password = matches!(step, Step::SignUp | Step::NewPassword);

        let mut has_problem = false;
        if needs_name {
            let problem = required_problem_of(&self.name.peek(), "Enter your name");
            has_problem |= problem.is_some();
            self.name_error.set(problem);
        }
        if needs_email {
            let problem = email_problem_of(&self.email.peek());
            has_problem |= problem.is_some();
            self.email_error.set(problem);
        }
        if needs_known_password {
            let problem = required_problem_of(&self.password.peek(), "Enter your password");
            has_problem |= problem.is_some();
            self.password_error.set(problem);
        }
        if needs_new_password {
            let problem = password_problem_of(&self.password.peek());
            has_problem |= problem.is_some();
            self.password_error.set(problem);
        }
        has_problem
    }

    fn check_code(self) {
        let problem = code_problem_of(&self.code.peek(), PREVIEW_CODE);
        let is_right = problem.is_none();
        if is_right {
            self.go_to(Step::Home);
            return;
        }
        self.code_error.set(problem);
    }

    fn check_password(self) {
        let is_right = *self.password.peek() == PREVIEW_PASSWORD;
        if is_right {
            self.go_to(Step::TwoFactor);
            return;
        }
        self.password_error.set(Some(MISMATCH.to_string()));
        focus_problem();
    }

    fn finish(self) {
        self.is_working.set(false);
        let step = *self.step.peek();
        match step {
            Step::SignIn => self.check_password(),
            Step::SignUp => {
                self.go_to(Step::Verify);
                self.resend();
            }
            Step::Verify | Step::TwoFactor => self.check_code(),
            Step::Forgot => {
                self.go_to(Step::ResetSent);
                self.resend();
            }
            Step::NewPassword => {
                self.go_to(Step::SignIn);
                self.notice
                    .set(Some("Password changed. Sign in with the new one."));
            }
            Step::ResetSent | Step::Home => {}
        }
    }
}

#[track_caller]
pub fn use_auth_session(window: &mut Window, cx: &mut App) -> Session {
    let session = Session {
        step: use_signal(window, cx, || Step::SignIn),
        has_moved: use_signal(window, cx, || false),
        is_working: use_signal(window, cx, || false),
        notice: use_signal(window, cx, || None),
        name: use_signal(window, cx, || FALLBACK_NAME.to_string()),
        name_error: use_signal(window, cx, || None),
        email: use_signal(window, cx, String::new),
        email_error: use_signal(window, cx, || None),
        password: use_signal(window, cx, String::new),
        password_error: use_signal(window, cx, || None),
        code: use_signal(window, cx, String::new),
        code_error: use_signal(window, cx, || None),
        seconds: use_countdown(window, cx),
    };
    use_delay(window, cx, session.is_working, WORK_MS, {
        let session = session.clone();
        move || session.finish()
    });
    session
}
