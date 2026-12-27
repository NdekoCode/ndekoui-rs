use leptos::prelude::*;

use super::choices::COLORS;
use super::data::{
    CHECK_MS, INVITE_CODE, INVITE_LIMIT, Invite, ORGANISATION, PLANS, SIZES, Step, TASK_MS, Way,
    first_invites, tasks_of,
};
use super::parts::{focus_problem, focus_title, use_delay};
use super::rules::{email_problem_of, required_problem_of, slug_of};

#[derive(Clone, Copy, PartialEq)]
pub struct Session {
    pub step: RwSignal<Step>,
    pub way: RwSignal<Way>,
    pub has_moved: RwSignal<bool>,
    pub is_checking: RwSignal<bool>,
    pub name: RwSignal<String>,
    pub name_error: RwSignal<Option<String>>,
    pub size: RwSignal<String>,
    pub color: RwSignal<String>,
    pub invites: RwSignal<Vec<Invite>>,
    pub next_invite: RwSignal<usize>,
    pub plan: RwSignal<String>,
    pub is_yearly: RwSignal<bool>,
    pub code: RwSignal<String>,
    pub code_error: RwSignal<Option<String>>,
    pub done_tasks: RwSignal<usize>,
    pub is_preparing: RwSignal<bool>,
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
        let problem = self
            .name
            .with_untracked(|text| required_problem_of(text, "Name your organisation"));
        let has_problem = problem.is_some();
        self.name_error.set(problem);
        if has_problem {
            focus_problem();
            return;
        }
        self.go_to(Step::Invite);
    }

    pub fn add_invite(self) {
        let id = self.next_invite.get_untracked();
        self.next_invite.set(id + 1);
        let mut invites = self.invites.get_untracked();
        let is_full = invites.len() == INVITE_LIMIT;
        if is_full {
            return;
        }
        invites.push(Invite::blank(id));
        self.invites.set(invites);
    }

    pub fn remove_invite(self, id: usize) {
        self.invites
            .update(|list| list.retain(|invite| invite.id != id));
        focus_title();
    }

    pub fn change_invite(self, id: usize, change: impl FnOnce(&mut Invite)) {
        let mut invites = self.invites.get_untracked();
        let found = invites.iter_mut().find(|invite| invite.id == id);
        if let Some(invite) = found {
            change(invite);
        }
        self.invites.set(invites);
    }

    pub fn save_invites(self) {
        let checked = self.invites.with_untracked(|text| checked_invites(text));
        let has_problem = checked.iter().any(|invite| invite.error.is_some());
        self.invites.set(checked);
        if has_problem {
            focus_problem();
            return;
        }
        self.go_to(Step::Plan);
    }

    pub fn check_invitation(self) {
        let is_busy = self.is_checking.get_untracked();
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
        let way = self.way.get_untracked();
        if way == Way::Join {
            return ORGANISATION.name.to_string();
        }
        let name = self.name.get_untracked();
        name.trim().to_string()
    }

    pub fn organisation_slug(self) -> String {
        slug_of(&self.organisation_name())
    }

    fn finish_check(self) {
        self.is_checking.set(false);
        let problem = self.code.with_untracked(|text| code_problem_of(text));
        let has_problem = problem.is_some();
        self.code_error.set(problem);
        if has_problem {
            focus_problem();
            return;
        }
        self.go_to(Step::Organisation);
    }

    fn finish_task(self) {
        let done = self.done_tasks.get_untracked() + 1;
        let way = self.way.get_untracked();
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

pub fn use_onboarding() -> Session {
    let session = Session {
        step: RwSignal::new(Step::Choice),
        way: RwSignal::new(Way::Create),
        has_moved: RwSignal::new(false),
        is_checking: RwSignal::new(false),
        name: RwSignal::new(String::new()),
        name_error: RwSignal::new(None),
        size: RwSignal::new(SIZES[1].to_string()),
        color: RwSignal::new(COLORS[0].1.to_string()),
        invites: RwSignal::new(first_invites()),
        next_invite: RwSignal::new(2),
        plan: RwSignal::new(PLANS[1].id.to_string()),
        is_yearly: RwSignal::new(true),
        code: RwSignal::new(String::new()),
        code_error: RwSignal::new(None),
        done_tasks: RwSignal::new(0),
        is_preparing: RwSignal::new(false),
    };
    use_delay(session.is_checking, CHECK_MS, move || {
        session.finish_check()
    });
    use_delay(session.is_preparing, TASK_MS, move || session.finish_task());
    session
}
