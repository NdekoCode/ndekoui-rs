use dioxus::prelude::*;

use super::data::{CHECK_MS, PREVIEW_PASSWORD};
use super::parts::{focus_problem, use_delay};
use super::rules::{email_problem_of, required_problem_of};

const MISMATCH: &str = "That password does not match. Try again or reset it";

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Step {
    Form,
    ResetSent,
    SignedIn,
}

#[derive(Clone, Copy, PartialEq)]
pub struct Session {
    pub step: Signal<Step>,
    pub has_moved: Signal<bool>,
    pub email: Signal<String>,
    pub email_error: Signal<Option<String>>,
    pub password: Signal<String>,
    pub password_error: Signal<Option<String>>,
    pub is_remembered: Signal<bool>,
    pub provider: Signal<Option<&'static str>>,
    pub is_checking: Signal<bool>,
}

impl Session {
    pub fn go_to(mut self, step: Step) {
        self.step.set(step);
        self.has_moved.set(true);
    }

    pub fn submit(mut self) {
        if self.is_checking.cloned() {
            return;
        }
        let email_problem = email_problem_of(&self.email.peek());
        let password_problem = required_problem_of(&self.password.peek(), "Enter your password");
        let has_email_problem = email_problem.is_some();
        let has_password_problem = password_problem.is_some();
        self.email_error.set(email_problem);
        self.password_error.set(password_problem);
        if has_email_problem || has_password_problem {
            focus_problem();
            return;
        }
        self.is_checking.set(true);
    }

    pub fn open_provider(mut self, name: &'static str) {
        self.provider.set(Some(name));
        self.is_checking.set(true);
    }

    pub fn send_reset(mut self) {
        let problem = email_problem_of(&self.email.peek());
        let has_problem = problem.is_some();
        self.email_error.set(problem);
        if has_problem {
            focus_problem();
            return;
        }
        self.go_to(Step::ResetSent);
    }

    pub fn sign_out(mut self) {
        self.password.set(String::new());
        self.provider.set(None);
        self.go_to(Step::Form);
    }

    fn finish(mut self) {
        self.is_checking.set(false);
        let used_provider = self.provider.peek().is_some();
        let is_right = *self.password.peek() == PREVIEW_PASSWORD;
        if used_provider || is_right {
            self.go_to(Step::SignedIn);
            return;
        }
        self.password_error.set(Some(MISMATCH.to_string()));
        focus_problem();
    }
}

pub fn use_auth_session() -> Session {
    let session = Session {
        step: use_signal(|| Step::Form),
        has_moved: use_signal(|| false),
        email: use_signal(String::new),
        email_error: use_signal(|| None),
        password: use_signal(String::new),
        password_error: use_signal(|| None),
        is_remembered: use_signal(|| true),
        provider: use_signal(|| None),
        is_checking: use_signal(|| false),
    };
    use_delay(session.is_checking, CHECK_MS, move || session.finish());
    session
}
