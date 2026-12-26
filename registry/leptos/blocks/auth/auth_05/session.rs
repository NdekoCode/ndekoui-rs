use leptos::prelude::*;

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
    pub step: RwSignal<Step>,
    pub has_moved: RwSignal<bool>,
    pub email: RwSignal<String>,
    pub email_error: RwSignal<Option<String>>,
    pub password: RwSignal<String>,
    pub password_error: RwSignal<Option<String>>,
    pub is_remembered: RwSignal<bool>,
    pub provider: RwSignal<Option<&'static str>>,
    pub is_checking: RwSignal<bool>,
}

impl Session {
    pub fn go_to(self, step: Step) {
        self.has_moved.set(true);
        self.step.set(step);
    }

    pub fn submit(self) {
        if self.is_checking.get_untracked() {
            return;
        }
        let email_problem = self.email.with_untracked(|text| email_problem_of(text));
        let password_problem = self
            .password
            .with_untracked(|text| required_problem_of(text, "Enter your password"));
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

    pub fn open_provider(self, name: &'static str) {
        self.provider.set(Some(name));
        self.is_checking.set(true);
    }

    pub fn send_reset(self) {
        let problem = self.email.with_untracked(|text| email_problem_of(text));
        let has_problem = problem.is_some();
        self.email_error.set(problem);
        if has_problem {
            focus_problem();
            return;
        }
        self.go_to(Step::ResetSent);
    }

    pub fn sign_out(self) {
        self.password.set(String::new());
        self.provider.set(None);
        self.go_to(Step::Form);
    }

    fn finish(self) {
        self.is_checking.set(false);
        let used_provider = self.provider.get_untracked().is_some();
        let is_right = self
            .password
            .with_untracked(|password| password == PREVIEW_PASSWORD);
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
        step: RwSignal::new(Step::Form),
        has_moved: RwSignal::new(false),
        email: RwSignal::new(String::new()),
        email_error: RwSignal::new(None),
        password: RwSignal::new(String::new()),
        password_error: RwSignal::new(None),
        is_remembered: RwSignal::new(true),
        provider: RwSignal::new(None),
        is_checking: RwSignal::new(false),
    };
    use_delay(session.is_checking, CHECK_MS, move || session.finish());
    session
}
