pub mod data;
pub mod estimate_field;
pub mod invitation_row;
pub mod invite_popover;
pub mod member_card;
pub mod member_parts;

use leptos::ev;
use leptos::prelude::*;
use ndekoui_leptos::cn;
use ndekoui_leptos::icons::{SearchIcon, XIcon};
use ndekoui_leptos::motion::{
    Length, PresenceMode, PresenceMotion, PresenceRow, Target, Transition, use_presence_list,
    use_row_presence,
};
use ndekoui_leptos::use_prefers_reduced_motion;

use crate::components::lib::motion_presets::EASE_OUT_STRONG;
use crate::components::ui::button::{Button, ButtonVariant};
use crate::components::ui::input::Input;

use self::data::{
    ActivityEntry, Invitation, Member, MemberTask, OPEN_TASKS, Presence, Role, StatusId, TEAM_NAME,
    first_invitations, first_members,
};
use self::invitation_row::InvitationRow;
use self::invite_popover::InvitePopover;
use self::member_card::{MemberActions, MemberCard};
use self::member_parts::MEMBER_GRID;

/// A row of the list: a member or an invitation still waiting.
#[derive(Clone, Debug, PartialEq, Eq)]
enum Entry {
    Member(Member),
    Invitation(Invitation),
}

/// A column label above the cards, from xl.
struct ColumnLabel {
    label: &'static str,
    is_figure: bool,
}

const PRESENCE_IN: Transition = Transition::tween(0.2, EASE_OUT_STRONG);

const PRESENCE_OUT: Transition = Transition::tween(0.12, EASE_OUT_STRONG);

/// The spring `AnimatedSize` resizes with. It starts from rest, so the fade
/// leads and the freed space closes after it at the pace the list follows,
/// instead of snapping shut.
const SIZE_SPRING: Transition = Transition::spring(0.32, 0.0);

const ITEM_HIDDEN: Target = Target {
    height: Some(Length::Px(0.0)),
    opacity: Some(0.0),
    opacity_transition: Some(PRESENCE_OUT),
    css: &[("overflow", "hidden")],
    ..Target::NONE
};

const ITEM_PRESENCE: PresenceMotion = PresenceMotion {
    initial: ITEM_HIDDEN,
    animate: Target {
        height: Some(Length::Auto),
        opacity: Some(1.0),
        opacity_transition: Some(PRESENCE_IN),
        rest_css: &[("overflow", "visible")],
        ..Target::NONE
    },
    exit: ITEM_HIDDEN,
    transition: SIZE_SPRING,
    delay: 0.0,
    exit_transition: SIZE_SPRING,
    exit_delay: 0.0,
};

const ITEM_FADE: PresenceMotion = PresenceMotion {
    initial: Target {
        opacity: Some(0.0),
        ..Target::NONE
    },
    animate: Target {
        opacity: Some(1.0),
        ..Target::NONE
    },
    exit: Target {
        opacity: Some(0.0),
        ..Target::NONE
    },
    transition: PRESENCE_IN,
    delay: 0.0,
    exit_transition: PRESENCE_OUT,
    exit_delay: 0.0,
};

const COLUMN_LABELS: &[ColumnLabel] = &[
    ColumnLabel {
        label: "Member",
        is_figure: false,
    },
    ColumnLabel {
        label: "Current task",
        is_figure: false,
    },
    ColumnLabel {
        label: "Worked today",
        is_figure: true,
    },
    ColumnLabel {
        label: "Estimate",
        is_figure: true,
    },
    ColumnLabel {
        label: "Total today",
        is_figure: true,
    },
];

const COLUMN: &str = "border-border flex items-center px-4";

const EMPTY_SEARCH: &str = "hairline-border border-foreground/20 flex flex-col items-center gap-3 rounded-xl border-dashed px-4 py-12 text-center";

fn item_variants_of(should_reduce_motion: bool) -> PresenceMotion {
    if should_reduce_motion {
        return ITEM_FADE;
    }
    ITEM_PRESENCE
}

fn count_label(count: usize, singular: &str, plural: &str) -> String {
    if count == 1 {
        return format!("1 {singular}");
    }
    format!("{count} {plural}")
}

fn matches_query(text: &str, query: &str) -> bool {
    let lowered = text.to_lowercase();
    lowered.contains(query)
}

fn normalize_query(query: &str) -> String {
    let trimmed = query.trim();
    trimmed.to_lowercase()
}

fn key_of(entry: &Entry) -> String {
    match entry {
        Entry::Member(member) => member.id.to_string(),
        Entry::Invitation(invitation) => invitation.id.clone(),
    }
}

/// The members, then the invitations, whose name or address holds the
/// query.
fn visible_entries_of(members: &[Member], invitations: &[Invitation], query: &str) -> Vec<Entry> {
    let mut entries = Vec::new();
    for member in members {
        if matches_query(member.name, query) {
            entries.push(Entry::Member(member.clone()));
        }
    }
    for invitation in invitations {
        if matches_query(&invitation.email, query) {
            entries.push(Entry::Invitation(invitation.clone()));
        }
    }
    entries
}

fn divider_of(index: usize) -> &'static str {
    let is_first = index == 0;
    if is_first {
        return "";
    }
    "hairline-l"
}

fn alignment_of(is_figure: bool) -> &'static str {
    if is_figure {
        return "justify-center";
    }
    ""
}

fn column_of((index, column): (usize, &ColumnLabel)) -> impl IntoView + use<> {
    let divider = divider_of(index);
    let alignment = alignment_of(column.is_figure);
    let class = cn(&[COLUMN, divider, alignment]);
    let label = column.label;
    view! { <span class=class>{label}</span> }
}

fn tracking_count_of(members: &[Member]) -> usize {
    let tracking = members
        .iter()
        .filter(|member| member.presence == Presence::Tracking);
    tracking.count()
}

fn emails_of(invitations: &[Invitation]) -> Vec<String> {
    let emails = invitations
        .iter()
        .map(|invitation| invitation.email.clone());
    emails.collect()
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

/// The member of the row as they are now, or as they last were once the
/// row leaves.
fn current_member_of(members: &[Member], member_id: &str, fallback: Member) -> Member {
    let found = members.iter().find(|member| member.id == member_id);
    let Some(found) = found else {
        return fallback;
    };
    found.clone()
}

/// The invitation of the row as it is now, or as it last was once the row
/// leaves.
fn current_invitation_of(
    invitations: &[Invitation],
    invitation_id: &str,
    fallback: Invitation,
) -> Invitation {
    let found = invitations
        .iter()
        .find(|invitation| invitation.id == invitation_id);
    let Some(found) = found else {
        return fallback;
    };
    found.clone()
}

/// The labels of the columns, lined up with the cards' dividers.
#[component]
fn ColumnLabels() -> impl IntoView {
    let labelled = COLUMN_LABELS.iter().enumerate();
    let columns = labelled.map(column_of);
    let columns = columns.collect_view();
    let classes = cn(&[
        MEMBER_GRID,
        "text-muted-foreground hidden h-9 text-xs font-medium xl:grid",
    ]);
    view! {
        <div aria-hidden="true" class=classes>
            {columns}
            <span class="hairline-l border-border"></span>
        </div>
    }
}

/// A member's card in the list, following the member as they change.
#[component]
fn MemberItem(
    first: Member,
    members: RwSignal<Vec<Member>>,
    open_tasks: RwSignal<Vec<MemberTask>>,
    actions: MemberActions,
) -> impl IntoView {
    let member_id = first.id;
    let member = Memo::new(move |previous: Option<&Member>| {
        let kept = previous.cloned();
        let fallback = kept.unwrap_or_else(|| first.clone());
        members.with(|list| current_member_of(list, member_id, fallback))
    });
    view! { <MemberCard member=member open_tasks=open_tasks actions=actions /> }
}

/// An invitation's row in the list, following its sent label.
#[component]
fn InvitationItem(
    first: Invitation,
    invitations: RwSignal<Vec<Invitation>>,
    on_resend: Callback<String>,
    on_revoke: Callback<String>,
) -> impl IntoView {
    let invitation_id = first.id.clone();
    let invitation = Memo::new(move |previous: Option<&Invitation>| {
        let kept = previous.cloned();
        let fallback = kept.unwrap_or_else(|| first.clone());
        invitations.with(|list| current_invitation_of(list, &invitation_id, fallback))
    });
    view! { <InvitationRow invitation=invitation on_resend=on_resend on_revoke=on_revoke /> }
}

/// One row of the list, folding open as it joins and closing as it leaves.
#[component]
fn EntryRow(
    first: Entry,
    presence: PresenceRow,
    motion: Signal<PresenceMotion>,
    members: RwSignal<Vec<Member>>,
    invitations: RwSignal<Vec<Invitation>>,
    open_tasks: RwSignal<Vec<MemberTask>>,
    actions: MemberActions,
    on_resend: Callback<String>,
    on_revoke: Callback<String>,
) -> impl IntoView {
    let presence = use_row_presence(presence, motion);
    let body = move || match first.clone() {
        Entry::Member(member) => view! {
            <MemberItem first=member members=members open_tasks=open_tasks actions=actions />
        }
        .into_any(),
        Entry::Invitation(invitation) => view! {
            <InvitationItem
                first=invitation
                invitations=invitations
                on_resend=on_resend
                on_revoke=on_revoke
            />
        }
        .into_any(),
    };
    view! {
        <li style=move || presence.style() node_ref=presence.node()>
            <div class="pb-2">{body}</div>
        </li>
    }
}

/// A team's day on one page: each member's card with the task they hold,
/// its status and estimate, the time tracked today and an activity panel,
/// the invitations still waiting below them, a search across both, and a
/// popover that invites several people at once.
#[component]
pub fn Team01() -> impl IntoView {
    let members = RwSignal::new(first_members());
    let invitations = RwSignal::new(first_invitations());
    let open_tasks = RwSignal::new(OPEN_TASKS.to_vec());
    let query = RwSignal::new(String::new());
    let should_reduce_motion = use_prefers_reduced_motion();
    let item_variants = Signal::derive(move || item_variants_of(should_reduce_motion.get()));
    let normalized_query = Memo::new(move |_| query.with(|text| normalize_query(text)));
    let visible_entries = Memo::new(move |_| {
        let query = normalized_query.get();
        let all_members = members.get();
        invitations.with(|pending| visible_entries_of(&all_members, pending, &query))
    });
    let is_empty_search = move || {
        let has_query = normalized_query.with(|text| !text.is_empty());
        let has_no_match = visible_entries.with(Vec::is_empty);
        has_query && has_no_match
    };
    let counts_text = move || {
        let member_count = members.with(Vec::len);
        let tracking_count = members.with(|list| tracking_count_of(list));
        let member_text = count_label(member_count, "member", "members");
        let tracking_text = count_label(
            tracking_count,
            "person tracking time",
            "people tracking time",
        );
        format!("{member_text} · {tracking_text}")
    };
    let taken_emails = Signal::derive(move || invitations.with(|list| emails_of(list)));
    let no_match_text = move || {
        let typed = query.get();
        let trimmed = typed.trim();
        format!("No member or invitation matches “{trimmed}”")
    };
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
    let change_query = Callback::new(move |text: String| query.set(text));
    let clear_query = move |_: ev::MouseEvent| query.set(String::new());
    let invite = Callback::new(move |(email, role): (String, Role)| {
        let invitation = Invitation {
            id: format!("invite-{email}"),
            email,
            role,
            sent_label: "Sent just now",
        };
        invitations.update(|list| list.push(invitation));
    });
    let resend = Callback::new(move |invitation_id: String| {
        invitations.update(|list| mark_resent(list, &invitation_id));
    });
    let revoke = Callback::new(move |invitation_id: String| {
        invitations.update(|list| list.retain(|invitation| invitation.id != invitation_id));
    });
    let rows = use_presence_list(visible_entries, key_of, PresenceMode::Sync);
    let title = format!("{TEAM_NAME} team");
    view! {
        <div class="bg-background text-foreground flex min-h-dvh w-full flex-col">
            <div class="hairline-b border-border flex flex-wrap items-center gap-x-3 gap-y-2 px-4 py-3 md:px-6">
                <div class="flex min-w-0 items-baseline gap-2">
                    <h1 class="truncate text-lg font-semibold">{title}</h1>
                    <span class="text-muted-foreground text-xs tabular-nums">{counts_text}</span>
                </div>
                <div class="flex w-full items-center gap-2 sm:ml-auto sm:w-auto">
                    <div class="relative min-w-0 flex-1 sm:w-56 sm:flex-none">
                        <SearchIcon class="text-muted-foreground pointer-events-none absolute top-1/2 left-2.5 size-4 -translate-y-1/2" />
                        <Input
                            attr:r#type="search"
                            value=query
                            attr:placeholder="Search people"
                            attr:aria-label="Search members and invitations"
                            on_value_change=change_query
                            class="pl-8"
                        />
                    </div>
                    <InvitePopover team_name=TEAM_NAME taken_emails=taken_emails on_invite=invite />
                </div>
            </div>
            <div class="flex flex-col gap-3 px-4 pt-3 pb-6 md:px-6">
                <ColumnLabels />
                <Show when=is_empty_search>
                    <div class=EMPTY_SEARCH>
                        <div class="flex flex-col gap-1">
                            <p class="text-sm font-medium">{no_match_text}</p>
                            <p class="text-muted-foreground text-[13px]">
                                "Search by first name, last name or e-mail address"
                            </p>
                        </div>
                        <Button variant=ButtonVariant::Outline on_click=clear_query>
                            <XIcon />
                            "Clear search"
                        </Button>
                    </div>
                </Show>
                <ul class="flex flex-col">
                    <For each=move || rows.rows() key=|row| row.key.clone() let:row>
                        <EntryRow
                            first=row.item
                            presence=row.presence
                            motion=item_variants
                            members=members
                            invitations=invitations
                            open_tasks=open_tasks
                            actions=actions
                            on_resend=resend
                            on_revoke=revoke
                        />
                    </For>
                </ul>
            </div>
        </div>
    }
}
