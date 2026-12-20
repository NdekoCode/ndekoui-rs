//! The team of the Team page, kept by the shell so a visit to another page
//! leaves it as it was.

use leptos::prelude::*;

use super::data::{
    ActivityEntry, Invitation, Member, MemberTask, OPEN_TASKS, Role, StatusId, first_invitations,
    first_members,
};
use super::member_card::MemberActions;

/// The team's members, invitations and unheld tasks, with what changes
/// them: React's `TeamState`.
#[derive(Clone, Copy)]
pub struct TeamState {
    pub members: RwSignal<Vec<Member>>,
    pub invitations: RwSignal<Vec<Invitation>>,
    pub open_tasks: RwSignal<Vec<MemberTask>>,
    pub actions: MemberActions,
    pub invite: Callback<String>,
    pub resend_invitation: Callback<String>,
    pub revoke_invitation: Callback<String>,
}

fn update_member(members: &mut [Member], member_id: &str, change: impl FnOnce(&mut Member)) {
    let found = members.iter_mut().find(|member| member.id == member_id);
    if let Some(member) = found {
        change(member);
    }
}

fn task_of_member(members: &[Member], member_id: &str) -> Option<MemberTask> {
    let member = members.iter().find(|member| member.id == member_id)?;
    member.task
}

/// Adds `minutes` to the member's entry for the task they hold, or starts
/// one.
fn add_time_to(member: &mut Member, minutes: u32) {
    let Some(task) = member.task else {
        return;
    };
    let entry = member
        .activity
        .iter_mut()
        .find(|entry| entry.task_id == task.id);
    let Some(entry) = entry else {
        let added = ActivityEntry {
            task_id: task.id,
            number: task.number,
            title: task.title,
            minutes,
        };
        member.activity.insert(0, added);
        return;
    };
    entry.minutes += minutes;
}

fn set_task(member: &mut Member, task: Option<MemberTask>) {
    member.task = task;
    member.estimate_minutes = 0;
}

fn set_status(member: &mut Member, status: StatusId) {
    if let Some(task) = member.task.as_mut() {
        task.status = status;
    }
}

fn mark_resent(invitations: &mut [Invitation], invitation_id: &str) {
    for invitation in invitations.iter_mut() {
        if invitation.id == invitation_id {
            invitation.sent_label = "Sent again just now";
        }
    }
}

fn invitation_of(email: String) -> Invitation {
    Invitation {
        id: format!("invite-{email}"),
        email,
        role: Role::Member,
        sent_label: "Sent just now",
    }
}

/// The team of the Team page, made once by the shell.
pub fn use_team() -> TeamState {
    let members = RwSignal::new(first_members());
    let invitations = RwSignal::new(first_invitations());
    let open_tasks = RwSignal::new(OPEN_TASKS.to_vec());
    let return_task = move |task: Option<MemberTask>| {
        let Some(task) = task else {
            return;
        };
        open_tasks.update(|tasks| tasks.insert(0, task));
    };
    let actions = MemberActions {
        assign_task: Callback::new(move |(member_id, task): (&'static str, MemberTask)| {
            open_tasks.update(|tasks| tasks.retain(|candidate| candidate.id != task.id));
            let assign = |member: &mut Member| set_task(member, Some(task));
            members.update(|list| update_member(list, member_id, assign));
        }),
        unassign_task: Callback::new(move |member_id: &'static str| {
            let task = members.with_untracked(|list| task_of_member(list, member_id));
            return_task(task);
            let unassign = |member: &mut Member| set_task(member, None);
            members.update(|list| update_member(list, member_id, unassign));
        }),
        change_status: Callback::new(move |(member_id, status): (&'static str, StatusId)| {
            let change = |member: &mut Member| set_status(member, status);
            members.update(|list| update_member(list, member_id, change));
        }),
        change_estimate: Callback::new(move |(member_id, minutes): (&'static str, u32)| {
            let change = |member: &mut Member| member.estimate_minutes = minutes;
            members.update(|list| update_member(list, member_id, change));
        }),
        add_time: Callback::new(move |(member_id, minutes): (&'static str, u32)| {
            let add = |member: &mut Member| add_time_to(member, minutes);
            members.update(|list| update_member(list, member_id, add));
        }),
        change_role: Callback::new(move |(member_id, role): (&'static str, Role)| {
            let change = |member: &mut Member| member.role = role;
            members.update(|list| update_member(list, member_id, change));
        }),
        remove_member: Callback::new(move |member_id: &'static str| {
            let task = members.with_untracked(|list| task_of_member(list, member_id));
            return_task(task);
            members.update(|list| list.retain(|candidate| candidate.id != member_id));
        }),
    };
    let invite = Callback::new(move |email: String| {
        let invitation = invitation_of(email);
        invitations.update(|list| list.push(invitation));
    });
    let resend_invitation = Callback::new(move |invitation_id: String| {
        invitations.update(|list| mark_resent(list, &invitation_id));
    });
    let revoke_invitation = Callback::new(move |invitation_id: String| {
        invitations.update(|list| list.retain(|invitation| invitation.id != invitation_id));
    });
    TeamState {
        members,
        invitations,
        open_tasks,
        actions,
        invite,
        resend_invitation,
        revoke_invitation,
    }
}
