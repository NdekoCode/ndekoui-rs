use leptos::prelude::*;

use crate::components::ui::auth_card::use_countdown;

use super::code_field::code_problem_of;
use super::data::{FALLBACK_NAME, PREVIEW_CODE, PREVIEW_PASSWORD, RESEND_SECONDS, Step, WORK_MS};
use super::parts::{focus_problem, use_delay};
use super::rules::{email_problem_of, password_problem_of, required_problem_of};

const MISMATCH: &str = "That password does not match. Try again or reset it";

#[derive(Clone, Copy, PartialEq)]
pub struct Session {
    pub step: RwSignal<Step>,
    pub has_moved: RwSignal<bool>,
    pub is_working: RwSignal<bool>,
    pub notice: RwSignal<Option<&'static str>>,
    pub name: RwSignal<String>,
    pub name_error: RwSignal<Option<String>>,
    pub email: RwSignal<String>,
    pub email_error: RwSignal<Option<String>>,
    pub password: RwSignal<String>,
    pub password_error: RwSignal<Option<String>>,
    pub code: RwSignal<String>,
    pub code_error: RwSignal<Option<String>>,
    pub seconds: RwSignal<u32>,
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
        let is_busy = self.is_working.get_untracked();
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
        let step = self.step.get_untracked();
        let needs_name = step == Step::SignUp;
        let needs_email = matches!(step, Step::SignIn | Step::SignUp | Step::Forgot);
        let needs_known_password = step == Step::SignIn;
        let needs_new_password = matches!(step, Step::SignUp | Step::NewPassword);

        let mut has_problem = false;
        if needs_name {
            let problem = self
                .name
                .with_untracked(|text| required_problem_of(text, "Enter your name"));
            has_problem |= problem.is_some();
            self.name_error.set(problem);
        }
        if needs_email {
            let problem = self.email.with_untracked(|text| email_problem_of(text));
            has_problem |= problem.is_some();
            self.email_error.set(problem);
        }
        if needs_known_password {
            let problem = self
                .password
                .with_untracked(|text| required_problem_of(text, "Enter your password"));
            has_problem |= problem.is_some();
            self.password_error.set(problem);
        }
        if needs_new_password {
            let problem = self
                .password
                .with_untracked(|text| password_problem_of(text));
            has_problem |= problem.is_some();
            self.password_error.set(problem);
        }
        has_problem
    }

    fn check_code(self) {
        let problem = self
            .code
            .with_untracked(|text| code_problem_of(text, PREVIEW_CODE));
        let is_right = problem.is_none();
        if is_right {
            self.go_to(Step::Home);
            return;
        }
        self.code_error.set(problem);
    }

    fn check_password(self) {
        let is_right = self
            .password
            .with_untracked(|text| text == PREVIEW_PASSWORD);
        if is_right {
            self.go_to(Step::TwoFactor);
            return;
        }
        self.password_error.set(Some(MISMATCH.to_string()));
        focus_problem();
    }

    fn finish(self) {
        self.is_working.set(false);
        let step = self.step.get_untracked();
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

pub fn use_auth_session() -> Session {
    let session = Session {
        step: RwSignal::new(Step::SignIn),
        has_moved: RwSignal::new(false),
        is_working: RwSignal::new(false),
        notice: RwSignal::new(None),
        name: RwSignal::new(FALLBACK_NAME.to_string()),
        name_error: RwSignal::new(None),
        email: RwSignal::new(String::new()),
        email_error: RwSignal::new(None),
        password: RwSignal::new(String::new()),
        password_error: RwSignal::new(None),
        code: RwSignal::new(String::new()),
        code_error: RwSignal::new(None),
        seconds: use_countdown(),
    };
    use_delay(session.is_working, WORK_MS, move || session.finish());
    session
}
