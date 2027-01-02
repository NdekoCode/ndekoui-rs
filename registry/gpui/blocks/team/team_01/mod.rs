pub mod data;
pub mod estimate_field;
pub mod invitation_row;
pub mod invite_popover;
pub mod member_card;
pub mod member_parts;

use gpui::Role;
use ndekoui_gpui::icons::{SearchIcon, XIcon};
use ndekoui_gpui::motion::{
    Length, PresenceMode, PresenceMotion, PresenceRow, Target, Transition, use_presence_list,
    use_row_presence,
};
use ndekoui_gpui::prelude::*;

use crate::components::lib::motion_presets::EASE_OUT_STRONG;
use crate::components::ui::button::{Button, ButtonVariant};
use crate::components::ui::input::Input;

use self::data::{
    ActivityEntry, Invitation, Member, MemberTask, OPEN_TASKS, Presence, RoleName, StatusId,
    TEAM_NAME, first_invitations, first_members,
};
use self::invitation_row::InvitationRow;
use self::invite_popover::InvitePopover;
use self::member_card::{MemberActions, MemberCard};
use self::member_parts::member_grid_look;

#[derive(Clone, Debug, PartialEq, Eq)]
enum Entry {
    Member(Member),
    Invitation(Invitation),
}

#[derive(Clone)]
struct ColumnLabel {
    label: &'static str,
    is_figure: bool,
}

const PRESENCE_IN: Transition = Transition::tween(0.2, EASE_OUT_STRONG);

const PRESENCE_OUT: Transition = Transition::tween(0.12, EASE_OUT_STRONG);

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

fn column_look() -> Look {
    Look::new()
        .border_color(theme().border)
        .flex()
        .items_center()
        .px_4()
}

fn empty_search_look() -> Look {
    Look::new()
        .hairline_border()
        .border_color(theme().foreground.opacity(0.2))
        .flex()
        .flex_col()
        .items_center()
        .gap_3()
        .rounded(theme().radius_xl)
        .border_dashed()
        .px_4()
        .py_12()
        .text_center()
}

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

fn divider_of(index: usize) -> Look {
    let is_first = index == 0;
    if is_first {
        return Look::new();
    }
    Look::new().hairline_l()
}

fn alignment_of(is_figure: bool) -> Look {
    if is_figure {
        return Look::new().justify_center();
    }
    Look::new()
}

fn tracking_count_of(members: &[Member]) -> usize {
    let tracking = members
        .iter()
        .filter(|member| member.presence == Presence::Tracking);
    tracking.count()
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

fn emails_of(invitations: &[Invitation]) -> Vec<String> {
    let emails = invitations
        .iter()
        .map(|invitation| invitation.email.clone());
    emails.collect()
}

fn column_look_of(index: usize, column: &ColumnLabel) -> Look {
    let divider = divider_of(index);
    let alignment = alignment_of(column.is_figure);
    cn([column_look(), divider, alignment])
}

struct ColumnLabels {
    key: Key,
}

component!(ColumnLabels);

impl ColumnLabels {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for ColumnLabels {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let looks = cn([
            member_grid_look(),
            Look::new()
                .text_color(theme().muted_foreground)
                .hidden()
                .h_9()
                .text_xs()
                .line_height(rems(1.0))
                .font_weight(FontWeight::MEDIUM)
                .xl(|look| look.grid()),
        ]);
        div()
            .look(looks)
            .data("aria-hidden", true)
            .children(COLUMN_LABELS.iter().enumerate().map(|(index, column)| {
                div()
                    .id(column.label)
                    .look(column_look_of(index, column))
                    .child(column.label)
            }))
            .child(div().look(Look::new().hairline_l().border_color(theme().border)))
    }
}

struct EntryRow {
    key: Key,
    entry: Entry,
    presence: PresenceRow,
    motion: PresenceMotion,
    open_tasks: Vec<MemberTask>,
    actions: MemberActions,
    on_resend: EventHandler<String>,
    on_revoke: EventHandler<String>,
}

component!(EntryRow);

impl EntryRow {
    #[track_caller]
    pub fn new(
        entry: Entry,
        presence: PresenceRow,
        motion: PresenceMotion,
        open_tasks: Vec<MemberTask>,
        actions: MemberActions,
    ) -> Self {
        Self {
            key: Key::here(),
            entry,
            presence,
            motion,
            open_tasks,
            actions,
            on_resend: Callback::new(|_| {}),
            on_revoke: Callback::new(|_| {}),
        }
    }

    pub fn on_resend(mut self, on_resend: impl Fn(String) + 'static) -> Self {
        self.on_resend = Callback::new(on_resend);
        self
    }

    pub fn on_revoke(mut self, on_revoke: impl Fn(String) + 'static) -> Self {
        self.on_revoke = Callback::new(on_revoke);
        self
    }
}

impl RenderOnce for EntryRow {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            entry,
            presence,
            motion,
            open_tasks,
            actions,
            on_resend,
            on_revoke,
            ..
        } = self;

        let presence = use_row_presence(window, cx, presence, motion);
        let body = match entry {
            Entry::Member(member) => {
                MemberCard::new(member, open_tasks, actions).into_any_element()
            }
            Entry::Invitation(invitation) => InvitationRow::new(invitation)
                .on_resend(move |event| on_resend.call(event))
                .on_revoke(move |event| on_revoke.call(event))
                .into_any_element(),
        };
        div()
            .look(presence.look())
            .child(div().look(Look::new().pb_2()).child(body))
            .carried(presence)
    }
}

pub struct Team01 {
    key: Key,
}

component!(Team01);
ndekoui_gpui::default_new!(Team01);

#[allow(dead_code)]
impl Team01 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Team01 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let members = use_signal(window, cx, first_members);
        let invitations = use_signal(window, cx, first_invitations);
        let open_tasks = use_signal(window, cx, || OPEN_TASKS.to_vec());
        let query = use_signal(window, cx, String::new);
        let should_reduce_motion = use_prefers_reduced_motion(window, cx);
        let item_variants = item_variants_of(should_reduce_motion());
        let normalized_query = normalize_query(&query());
        let all_members = members();
        let all_invitations = invitations();
        let visible_entries = visible_entries_of(&all_members, &all_invitations, &normalized_query);
        let has_query = !normalized_query.is_empty();
        let has_no_match = visible_entries.is_empty();
        let is_empty_search = has_query && has_no_match;
        let member_count = all_members.len();
        let tracking_count = tracking_count_of(&all_members);
        let member_text = count_label(member_count, "member", "members");
        let tracking_text = count_label(
            tracking_count,
            "person tracking time",
            "people tracking time",
        );
        let counts_text = format!("{member_text} · {tracking_text}");
        let taken_emails = emails_of(&all_invitations);
        let typed = query();
        let trimmed_query = typed.trim();
        let no_match_text = format!("No member or invitation matches “{trimmed_query}”");
        let current_open_tasks = open_tasks();
        let rows = use_presence_list(window, cx, &visible_entries, key_of, PresenceMode::Sync);
        let entry_rows = rows.rows();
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
        let remove_member = use_callback(window, cx, move |member_id: &'static str| {
            let task = task_of_member(&members.peek(), member_id);
            return_task(task);
            members.with_mut(|list| list.retain(|candidate| candidate.id != member_id));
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
        let invite = {
            let invitations = invitations.clone();
            move |(email, role): (String, RoleName)| {
                let invitation = Invitation {
                    id: format!("invite-{email}"),
                    email,
                    role,
                    sent_label: "Sent just now",
                };
                invitations.with_mut(|list| list.push(invitation));
            }
        };
        let resend = {
            let invitations = invitations.clone();
            move |invitation_id: String| {
                invitations.with_mut(|list| mark_resent(list, &invitation_id));
            }
        };
        let revoke = move |invitation_id: String| {
            invitations.with_mut(|list| list.retain(|invitation| invitation.id != invitation_id));
        };
        div()
            .look(
                Look::new()
                    .bg(theme().background)
                    .text_color(theme().foreground)
                    .flex()
                    .min_h(vh(100.0))
                    .w_full()
                    .flex_col(),
            )
            .child(
                div()
                    .look(
                        Look::new()
                            .hairline_b()
                            .border_color(theme().border)
                            .flex()
                            .flex_wrap()
                            .items_center()
                            .gap_x_3()
                            .gap_y_2()
                            .px_4()
                            .py_3()
                            .md(|look| look.px_6()),
                    )
                    .child(
                        div()
                            .look(Look::new().flex().min_w_0().items_baseline().gap_2())
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .truncate()
                                            .text_lg()
                                            .line_height(rems(1.75))
                                            .font_weight(FontWeight::SEMIBOLD),
                                    )
                                    .child(format!("{TEAM_NAME} team")),
                            )
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .text_color(theme().muted_foreground)
                                            .text_xs()
                                            .line_height(rems(1.0))
                                            .tabular(),
                                    )
                                    .child(counts_text),
                            ),
                    )
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .flex()
                                    .w_full()
                                    .items_center()
                                    .gap_2()
                                    .sm(|look| look.ml_auto().w_auto()),
                            )
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .relative()
                                            .min_w_0()
                                            .flex_1()
                                            .sm(|look| look.w_56().flex_none()),
                                    )
                                    .child(
                                        SearchIcon::new()
                                            .look(
                                                Look::new()
                                                    .text_color(theme().muted_foreground)
                                                    .pointer_events_none()
                                                    .absolute()
                                                    .top_1_2()
                                                    .left_2p5()
                                                    .size_4()
                                                    .translate_y(relative(-0.5)),
                                            ),
                                    )
                                    .child(
                                        Input::new()
                                            .look(Look::new().pl_8())
                                            .r#type("search")
                                            .value(typed.clone())
                                            .placeholder("Search people")
                                            .aria_label("Search members and invitations")
                                            .on_value_change({
                                                let query = query.clone();
                                                move |text: String| query.set(text)
                                            }),
                                    ),
                            )
                            .child(
                                InvitePopover::new(taken_emails)
                                    .team_name(TEAM_NAME)
                                    .on_invite(invite),
                            ),
                    ),
            )
            .child(
                div()
                    .look(
                        Look::new()
                            .flex()
                            .flex_col()
                            .gap_3()
                            .px_4()
                            .pt_3()
                            .pb_6()
                            .md(|look| look.px_6()),
                    )
                    .child(ColumnLabels::new())
                    .when(
                        is_empty_search,
                        |parent| {
                            parent
                                .child(
                                    div()
                                        .look(empty_search_look())
                                        .child(
                                            div()
                                                .look(Look::new().flex().flex_col().gap_1())
                                                .child(
                                                    div()
                                                        .look(
                                                            Look::new()
                                                                .text_sm()
                                                                .line_height(rems(1.25))
                                                                .font_weight(FontWeight::MEDIUM),
                                                        )
                                                        .child(no_match_text),
                                                )
                                                .child(
                                                    div()
                                                        .look(
                                                            Look::new()
                                                                .text_color(theme().muted_foreground)
                                                                .text_size(px(13.0)),
                                                        )
                                                        .child("Search by first name, last name or e-mail address"),
                                                ),
                                        )
                                        .child(
                                            Button::new()
                                                .variant(ButtonVariant::Outline)
                                                .on_click(move |_| query.set(String::new()))
                                                .child(XIcon::new())
                                                .child("Clear search"),
                                        ),
                                )
                        },
                    )
                    .child(
                        div()
                            .look(Look::new().flex().flex_col())
                            .role(Role::List)
                            .children(
                                entry_rows
                                    .into_iter()
                                    .map(|row| {
                                        EntryRow::new(
                                                row.item,
                                                row.presence,
                                                item_variants,
                                                current_open_tasks.clone(),
                                                actions.clone(),
                                            )
                                            .key(row.key.clone())
                                            .on_resend(resend)
                                            .on_revoke(revoke)
                                    }),
                            ),
                    ),
            )
    }
}
