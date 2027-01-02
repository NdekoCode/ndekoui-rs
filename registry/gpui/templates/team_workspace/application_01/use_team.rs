use ndekoui_gpui::prelude::*;

use super::data::{
    ActivityEntry, Invitation, Member, MemberTask, OPEN_TASKS, RoleName, StatusId,
    first_invitations, first_members,
};
use super::member_card::MemberActions;

#[derive(Clone, PartialEq)]
pub struct TeamState {
    pub members: Signal<Vec<Member>>,
    pub invitations: Signal<Vec<Invitation>>,
    pub open_tasks: Signal<Vec<MemberTask>>,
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
        role: RoleName::Member,
        sent_label: "Sent just now",
    }
}

#[track_caller]
pub fn use_team(window: &mut Window, cx: &mut App) -> TeamState {
    let members = use_signal(window, cx, first_members);
    let invitations = use_signal(window, cx, first_invitations);
    let open_tasks = use_signal(window, cx, || OPEN_TASKS.to_vec());
    let return_task = {
        let open_tasks = open_tasks.clone();
        move |task: Option<MemberTask>| {
            let Some(task) = task else {
                return;
            };
            open_tasks.with_mut(|tasks| tasks.insert(0, task));
        }
    };
    let assign_task = use_callback(window, cx, {
        let members = members.clone();
        let open_tasks = open_tasks.clone();
        move |(member_id, task): (&'static str, MemberTask)| {
            open_tasks.with_mut(|tasks| tasks.retain(|candidate| candidate.id != task.id));
            let assign = |member: &mut Member| set_task(member, Some(task));
            members.with_mut(|list| update_member(list, member_id, assign));
        }
    });
    let unassign_task = use_callback(window, cx, {
        let members = members.clone();
        let return_task = return_task.clone();
        move |member_id: &'static str| {
            let task = task_of_member(&members.peek(), member_id);
            return_task(task);
            let unassign = |member: &mut Member| set_task(member, None);
            members.with_mut(|list| update_member(list, member_id, unassign));
        }
    });
    let change_status = use_callback(window, cx, {
        let members = members.clone();
        move |(member_id, status): (&'static str, StatusId)| {
            let change = |member: &mut Member| set_status(member, status);
            members.with_mut(|list| update_member(list, member_id, change));
        }
    });
    let change_estimate = use_callback(window, cx, {
        let members = members.clone();
        move |(member_id, minutes): (&'static str, u32)| {
            let change = |member: &mut Member| member.estimate_minutes = minutes;
            members.with_mut(|list| update_member(list, member_id, change));
        }
    });
    let add_time = use_callback(window, cx, {
        let members = members.clone();
        move |(member_id, minutes): (&'static str, u32)| {
            let add = |member: &mut Member| add_time_to(member, minutes);
            members.with_mut(|list| update_member(list, member_id, add));
        }
    });
    let change_role = use_callback(window, cx, {
        let members = members.clone();
        move |(member_id, role): (&'static str, RoleName)| {
            let change = |member: &mut Member| member.role = role;
            members.with_mut(|list| update_member(list, member_id, change));
        }
    });
    let remove_member = use_callback(window, cx, {
        let members = members.clone();
        move |member_id: &'static str| {
            let task = task_of_member(&members.peek(), member_id);
            return_task(task);
            members.with_mut(|list| list.retain(|candidate| candidate.id != member_id));
        }
    });
    let actions = MemberActions {
        assign_task,
        unassign_task,
        change_status,
        change_estimate,
        add_time,
        change_role,
        remove_member,
    };
    let invite = use_callback(window, cx, {
        let invitations = invitations.clone();
        move |email: String| {
            let invitation = invitation_of(email);
            invitations.with_mut(|list| list.push(invitation));
        }
    });
    let resend_invitation = use_callback(window, cx, {
        let invitations = invitations.clone();
        move |invitation_id: String| {
            invitations.with_mut(|list| mark_resent(list, &invitation_id));
        }
    });
    let revoke_invitation = use_callback(window, cx, {
        let invitations = invitations.clone();
        move |invitation_id: String| {
            invitations.with_mut(|list| list.retain(|invitation| invitation.id != invitation_id));
        }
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
