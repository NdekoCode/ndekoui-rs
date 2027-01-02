use ndekoui_gpui::prelude::*;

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
    pub fn go_to(self, step: Step) {
        self.step.set(step);
        self.has_moved.set(true);
    }

    pub fn submit(self) {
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

    pub fn open_provider(self, name: &'static str) {
        self.provider.set(Some(name));
        self.is_checking.set(true);
    }

    pub fn send_reset(self) {
        let problem = email_problem_of(&self.email.peek());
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

#[track_caller]
pub fn use_auth_session(window: &mut Window, cx: &mut App) -> Session {
    let session = Session {
        step: use_signal(window, cx, || Step::Form),
        has_moved: use_signal(window, cx, || false),
        email: use_signal(window, cx, String::new),
        email_error: use_signal(window, cx, || None),
        password: use_signal(window, cx, String::new),
        password_error: use_signal(window, cx, || None),
        is_remembered: use_signal(window, cx, || true),
        provider: use_signal(window, cx, || None),
        is_checking: use_signal(window, cx, || false),
    };
    use_delay(window, cx, session.is_checking, CHECK_MS, {
        let session = session.clone();
        move || session.finish()
    });
    session
}
