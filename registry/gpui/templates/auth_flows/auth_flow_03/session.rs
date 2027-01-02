use ndekoui_gpui::prelude::*;

use super::choices::COLORS;
use super::data::{
    CHECK_MS, INVITE_CODE, INVITE_LIMIT, Invite, ORGANISATION, PLANS, SIZES, Step, TASK_MS, Way,
    first_invites, tasks_of,
};
use super::parts::{focus_problem, focus_title, use_delay};
use super::rules::{email_problem_of, required_problem_of, slug_of};

#[derive(Clone, Copy, PartialEq)]
pub struct Session {
    pub step: Signal<Step>,
    pub way: Signal<Way>,
    pub has_moved: Signal<bool>,
    pub is_checking: Signal<bool>,
    pub name: Signal<String>,
    pub name_error: Signal<Option<String>>,
    pub size: Signal<String>,
    pub color: Signal<String>,
    pub invites: Signal<Vec<Invite>>,
    pub next_invite: Signal<usize>,
    pub plan: Signal<String>,
    pub is_yearly: Signal<bool>,
    pub code: Signal<String>,
    pub code_error: Signal<Option<String>>,
    pub done_tasks: Signal<usize>,
    pub is_preparing: Signal<bool>,
}

fn code_problem_of(code: &str) -> Option<String> {
    let cleaned = code.trim();
    if cleaned.is_empty() {
        return Some("Enter the code from your invitation".to_string());
    }
    let is_right = cleaned.eq_ignore_ascii_case(INVITE_CODE);
    if !is_right {
        return Some("This code does not open any organisation".to_string());
    }
    None
}

fn checked_invites(invites: &[Invite]) -> Vec<Invite> {
    let mut seen: Vec<String> = Vec::new();
    let mut checked = Vec::new();
    for invite in invites {
        let address = invite.email.trim().to_lowercase();
        let mut next = invite.clone();
        next.error = None;
        if !address.is_empty() {
            next.error = email_problem_of(&address);
        }
        let is_repeated = seen.contains(&address);
        if is_repeated {
            next.error = Some("This person is already in the list".to_string());
        }
        if !address.is_empty() {
            seen.push(address);
        }
        checked.push(next);
    }
    checked
}

impl Session {
    pub fn go_to(self, step: Step) {
        self.is_checking.set(false);
        self.has_moved.set(true);
        self.step.set(step);
    }

    pub fn start(self, way: Way) {
        self.way.set(way);
        match way {
            Way::Create => self.go_to(Step::Details),
            Way::Join => self.go_to(Step::Code),
        }
    }

    pub fn save_details(self) {
        let problem = required_problem_of(&self.name.peek(), "Name your organisation");
        let has_problem = problem.is_some();
        self.name_error.set(problem);
        if has_problem {
            focus_problem();
            return;
        }
        self.go_to(Step::Invite);
    }

    pub fn add_invite(self) {
        let id = *self.next_invite.peek();
        self.next_invite.set(id + 1);
        let mut invites = self.invites.peek().clone();
        let is_full = invites.len() == INVITE_LIMIT;
        if is_full {
            return;
        }
        invites.push(Invite::blank(id));
        self.invites.set(invites);
    }

    pub fn remove_invite(self, id: usize) {
        self.invites.write().retain(|invite| invite.id != id);
        focus_title();
    }

    pub fn change_invite(self, id: usize, change: impl FnOnce(&mut Invite)) {
        let mut invites = self.invites.peek().clone();
        let found = invites.iter_mut().find(|invite| invite.id == id);
        if let Some(invite) = found {
            change(invite);
        }
        self.invites.set(invites);
    }

    pub fn save_invites(self) {
        let checked = checked_invites(&self.invites.peek());
        let has_problem = checked.iter().any(|invite| invite.error.is_some());
        self.invites.set(checked);
        if has_problem {
            focus_problem();
            return;
        }
        self.go_to(Step::Plan);
    }

    pub fn check_invitation(self) {
        let is_busy = *self.is_checking.peek();
        if is_busy {
            return;
        }
        self.is_checking.set(true);
    }

    pub fn prepare(self) {
        self.done_tasks.set(0);
        self.go_to(Step::Preparing);
        self.is_preparing.set(true);
    }

    pub fn restart(self) {
        self.name.set(String::new());
        self.name_error.set(None);
        self.code.set(String::new());
        self.code_error.set(None);
        self.invites.set(first_invites());
        self.go_to(Step::Choice);
    }

    pub fn organisation_name(self) -> String {
        let way = *self.way.peek();
        if way == Way::Join {
            return ORGANISATION.name.to_string();
        }
        let name = self.name.peek().clone();
        name.trim().to_string()
    }

    pub fn organisation_slug(self) -> String {
        slug_of(&self.organisation_name())
    }

    fn finish_check(self) {
        self.is_checking.set(false);
        let problem = code_problem_of(&self.code.peek());
        let has_problem = problem.is_some();
        self.code_error.set(problem);
        if has_problem {
            focus_problem();
            return;
        }
        self.go_to(Step::Organisation);
    }

    fn finish_task(self) {
        let done = *self.done_tasks.peek() + 1;
        let way = *self.way.peek();
        let task_count = tasks_of(way).len();
        self.is_preparing.set(false);
        if done > task_count {
            self.go_to(Step::Done);
            return;
        }
        self.done_tasks.set(done);
        self.is_preparing.set(true);
    }
}

#[track_caller]
pub fn use_onboarding(window: &mut Window, cx: &mut App) -> Session {
    let session = Session {
        step: use_signal(window, cx, || Step::Choice),
        way: use_signal(window, cx, || Way::Create),
        has_moved: use_signal(window, cx, || false),
        is_checking: use_signal(window, cx, || false),
        name: use_signal(window, cx, String::new),
        name_error: use_signal(window, cx, || None),
        size: use_signal(window, cx, || SIZES[1].to_string()),
        color: use_signal(window, cx, || COLORS[0].1.to_string()),
        invites: use_signal(window, cx, first_invites),
        next_invite: use_signal(window, cx, || 2),
        plan: use_signal(window, cx, || PLANS[1].id.to_string()),
        is_yearly: use_signal(window, cx, || true),
        code: use_signal(window, cx, String::new),
        code_error: use_signal(window, cx, || None),
        done_tasks: use_signal(window, cx, || 0),
        is_preparing: use_signal(window, cx, || false),
    };
    use_delay(window, cx, session.is_checking, CHECK_MS, {
        let session = session.clone();
        move || session.finish_check()
    });
    use_delay(window, cx, session.is_preparing, TASK_MS, {
        let session = session.clone();
        move || session.finish_task()
    });
    session
}
