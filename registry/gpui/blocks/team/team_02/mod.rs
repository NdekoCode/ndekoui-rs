pub mod data;
pub mod estimate_field;
pub mod invitation_row;
pub mod invite_popover;
pub mod member_parts;
pub mod member_row;

use std::cmp::Ordering;

use gpui::Role;
use ndekoui_gpui::html;
use ndekoui_gpui::icons::{ChevronDownIcon, ChevronsUpDownIcon, SearchIcon, XIcon};
use ndekoui_gpui::motion::{
    PresenceMode, PresenceRow, Transition, use_layout_slide, use_presence_list,
};
use ndekoui_gpui::prelude::*;

use crate::components::ui::button::{Button, ButtonVariant};
use crate::components::ui::input::Input;

use self::data::{
    ActivityEntry, Invitation, Member, MemberTask, OPEN_TASKS, Presence, RoleName, StatusId,
    TEAM_NAME, first_invitations, first_members,
};
use self::invitation_row::InvitationRow;
use self::invite_popover::InvitePopover;
use self::member_parts::{table_grid_look, total_today_of, worked_today_of};
use self::member_row::{MemberActions, MemberRow};

#[derive(Clone, Debug, PartialEq, Eq)]
enum Entry {
    Member(Member),
    Invitation(Invitation),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum SortKey {
    Team,
    Name,
    Worked,
    Estimate,
    Total,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum SortDirection {
    Ascending,
    Descending,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Sort {
    key: SortKey,
    direction: SortDirection,
}

#[derive(Clone)]
struct Column {
    label: &'static str,
    sort_key: Option<SortKey>,
    look: fn() -> Look,
}

const DEFAULT_SORT: Sort = Sort {
    key: SortKey::Team,
    direction: SortDirection::Ascending,
};

const COLUMNS: &[Column] = &[
    Column {
        label: "Member",
        sort_key: Some(SortKey::Name),
        look: || Look::new().justify_start(),
    },
    Column {
        label: "Current task",
        sort_key: None,
        look: || {
            Look::new()
                .hairline_l()
                .hidden()
                .justify_start()
                .md(|look| look.flex())
        },
    },
    Column {
        label: "Worked today",
        sort_key: Some(SortKey::Worked),
        look: || {
            Look::new()
                .hairline_l()
                .hidden()
                .justify_center()
                .xl(|look| look.flex())
        },
    },
    Column {
        label: "Estimate",
        sort_key: Some(SortKey::Estimate),
        look: || {
            Look::new()
                .hairline_l()
                .hidden()
                .justify_center()
                .xl(|look| look.flex())
        },
    },
    Column {
        label: "Total today",
        sort_key: Some(SortKey::Total),
        look: || {
            Look::new()
                .justify_end()
                .md(|look| look.hairline_l().justify_center())
        },
    },
];

fn column_look() -> Look {
    Look::new()
        .border_color(theme().border)
        .flex()
        .items_center()
        .px_4()
}

fn sort_button_look() -> Look {
    Look::new()
        .group("sort")
        .mx_neg_1()
        .flex()
        .cursor_pointer()
        .items_center()
        .gap_1()
        .rounded(theme().radius_sm)
        .px_1()
        .hover(|look| look.text_color(theme().foreground))
        .focus_visible(|look| look.ring(px(3.0), theme().ring.opacity(0.25)))
}

fn idle_sort_glyph_look() -> Look {
    Look::new()
        .size_3()
        .opacity(0.0)
        .transition(Moves::OPACITY, 150, Curve::Default)
        .group_hover("sort", |look| look.opacity(1.0))
}

fn table_look() -> Look {
    Look::new()
        .bg(theme().card)
        .ring(theme().hairline, theme().border)
        .overflow_hidden()
        .rounded(theme().radius_xl)
        .shadow_css(&[BoxShadow::new(px(0.0), px(1.0), black().opacity(0.04)).blur_radius(px(2.0))])
}

const ROW_LAYOUT: Transition = Transition::spring(0.3, 0.0);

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

fn figure_of(member: &Member, key: SortKey) -> u32 {
    if key == SortKey::Worked {
        return worked_today_of(member);
    }
    if key == SortKey::Estimate {
        return member.estimate_minutes;
    }
    total_today_of(member)
}

fn column_order_of(first: &Member, second: &Member, key: SortKey) -> Ordering {
    if key == SortKey::Name {
        return first.name.cmp(second.name);
    }
    let first_figure = figure_of(first, key);
    let second_figure = figure_of(second, key);
    first_figure.cmp(&second_figure)
}

fn compare_members(first: &Member, second: &Member, sort: Sort) -> Ordering {
    let order = column_order_of(first, second, sort.key);
    if sort.direction == SortDirection::Descending {
        return order.reverse();
    }
    order
}

fn sorted_members(mut members: Vec<Member>, sort: Sort) -> Vec<Member> {
    if sort.key == SortKey::Team {
        return members;
    }
    members.sort_by(|first, second| compare_members(first, second, sort));
    members
}

fn first_direction_of(key: SortKey) -> SortDirection {
    if key == SortKey::Name {
        return SortDirection::Ascending;
    }
    SortDirection::Descending
}

fn flipped(direction: SortDirection) -> SortDirection {
    if direction == SortDirection::Ascending {
        return SortDirection::Descending;
    }
    SortDirection::Ascending
}

fn next_sort(current: Sort, key: SortKey) -> Sort {
    if current.key == key {
        let direction = flipped(current.direction);
        return Sort { key, direction };
    }
    let direction = first_direction_of(key);
    Sort { key, direction }
}

fn glyph_look_of(direction: SortDirection) -> Look {
    let degrees = match direction {
        SortDirection::Ascending => 180.0,
        SortDirection::Descending => 0.0,
    };
    Look::new()
        .rotate(degrees)
        .transition(Moves::MOVE, 150, Curve::Standard)
}

fn column_look_of(column: &Column) -> Look {
    cn([column_look(), (column.look)()])
}

fn key_of(entry: &Entry) -> String {
    match entry {
        Entry::Member(member) => member.id.to_string(),
        Entry::Invitation(invitation) => invitation.id.clone(),
    }
}

fn layout_of(entries: &[Entry]) -> String {
    let mut keys = Vec::new();
    for entry in entries {
        keys.push(key_of(entry));
    }
    keys.join(",")
}

fn visible_entries_of(
    members: &[Member],
    invitations: &[Invitation],
    query: &str,
    sort: Sort,
) -> Vec<Entry> {
    let mut matching = Vec::new();
    for member in members {
        if matches_query(member.name, query) {
            matching.push(member.clone());
        }
    }
    let sorted = sorted_members(matching, sort);
    let mut entries = Vec::new();
    for member in sorted {
        entries.push(Entry::Member(member));
    }
    for invitation in invitations {
        if matches_query(&invitation.email, query) {
            entries.push(Entry::Invitation(invitation.clone()));
        }
    }
    entries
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

struct SortGlyph {
    key: Key,
    sort: Sort,
    column_key: SortKey,
}

component!(SortGlyph);

impl SortGlyph {
    #[track_caller]
    pub fn new(sort: Sort, column_key: SortKey) -> Self {
        Self {
            key: Key::here(),
            sort,
            column_key,
        }
    }
}

impl RenderOnce for SortGlyph {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self {
            sort, column_key, ..
        } = self;

        let is_sorted = sort.key == column_key;
        if !is_sorted {
            return ChevronsUpDownIcon::new()
                .look(idle_sort_glyph_look())
                .into_any_element();
        }
        let glyph_look = glyph_look_of(sort.direction);
        div()
            .look(cn([Look::new().flex(), glyph_look]))
            .child(ChevronDownIcon::new().look(Look::new().text_color(theme().foreground).size_3()))
            .into_any_element()
    }
}

struct HeaderRow {
    key: Key,
    sort: Sort,
    on_sort: EventHandler<SortKey>,
}

component!(HeaderRow);

impl HeaderRow {
    #[track_caller]
    pub fn new(sort: Sort) -> Self {
        Self {
            key: Key::here(),
            sort,
            on_sort: Callback::new(|_| {}),
        }
    }

    pub fn on_sort(mut self, on_sort: impl Fn(SortKey) + 'static) -> Self {
        self.on_sort = Callback::new(on_sort);
        self
    }
}

impl RenderOnce for HeaderRow {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { sort, on_sort, .. } = self;

        let looks = cn([
            table_grid_look(),
            Look::new()
                .hairline_b()
                .border_color(theme().border)
                .text_color(theme().muted_foreground)
                .h_9()
                .text_xs()
                .line_height(rems(1.0))
                .font_weight(FontWeight::MEDIUM),
        ]);
        div()
            .look(looks)
            .role(Role::Row)
            .children(COLUMNS.iter().map(|column| {
                div()
                    .id(column.label)
                    .look(column_look_of(column))
                    .role(Role::ColumnHeader)
                    .map(|parent| {
                        if let Some(key) = column.sort_key {
                            return parent.child(
                                html::button()
                                    .look(sort_button_look())
                                    .on_click({
                                        let key = key.clone();
                                        let on_sort = on_sort.clone();
                                        move |_| on_sort.call(key)
                                    })
                                    .child(column.label)
                                    .child(SortGlyph::new(sort, key)),
                            );
                        }
                        parent.child(column.label)
                    })
            }))
            .child(
                div()
                    .look(
                        Look::new()
                            .border_color(theme().border)
                            .flex()
                            .items_center()
                            .justify_center()
                            .md(|look| look.hairline_l()),
                    )
                    .role(Role::ColumnHeader)
                    .child(div().look(Look::new().sr_only()).child("Actions")),
            )
    }
}

struct EntryRow {
    key: Key,
    entry: Entry,
    presence: PresenceRow,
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
        open_tasks: Vec<MemberTask>,
        actions: MemberActions,
    ) -> Self {
        Self {
            key: Key::here(),
            entry,
            presence,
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
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self {
            entry,
            presence,
            open_tasks,
            actions,
            on_resend,
            on_revoke,
            ..
        } = self;

        match entry {
            Entry::Member(member) => {
                MemberRow::new(member, presence, open_tasks, actions).into_any_element()
            }
            Entry::Invitation(invitation) => InvitationRow::new(invitation, presence)
                .on_resend(move |event| on_resend.call(event))
                .on_revoke(move |event| on_revoke.call(event))
                .into_any_element(),
        }
    }
}

pub struct Team02 {
    key: Key,
}

component!(Team02);
ndekoui_gpui::default_new!(Team02);

#[allow(dead_code)]
impl Team02 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Team02 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let members = use_signal(window, cx, first_members);
        let invitations = use_signal(window, cx, first_invitations);
        let open_tasks = use_signal(window, cx, || OPEN_TASKS.to_vec());
        let query = use_signal(window, cx, String::new);
        let sort = use_signal(window, cx, || DEFAULT_SORT);
        let should_reduce_motion = use_prefers_reduced_motion(window, cx);
        let slide = use_layout_slide(window, cx);
        let normalized_query = normalize_query(&query());
        let current_sort = sort();
        let all_members = members();
        let all_invitations = invitations();
        let visible_entries = visible_entries_of(
            &all_members,
            &all_invitations,
            &normalized_query,
            current_sort,
        );
        let layout = layout_of(&visible_entries);
        slide.follow(&layout, &ROW_LAYOUT, should_reduce_motion());
        let has_query = !normalized_query.is_empty();
        let has_no_match = visible_entries.is_empty();
        let is_empty_search = has_query && has_no_match;
        let is_sorted = current_sort.key != SortKey::Team;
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
        let sort_by = {
            let sort = sort.clone();
            move |key: SortKey| {
                let current = *sort.peek();
                let next = next_sort(current, key);
                sort.set(next);
            }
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
                            .when(
                                is_sorted,
                                |parent| {
                                    parent
                                        .child(
                                            Button::new()
                                                .look(Look::new().hidden().sm(|look| look.flex()))
                                                .variant(ButtonVariant::Ghost)
                                                .on_click(move |_| sort.set(DEFAULT_SORT))
                                                .child("Team order"),
                                        )
                                },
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
                    .look(Look::new().px_4().pt_3().pb_6().md(|look| look.px_6()))
                    .child(
                        div()
                            .look(table_look())
                            .role(Role::Table)
                            .aria_label(format!("Members of the {TEAM_NAME} team"))
                            .child(
                                div()
                                    .look(Look::new())
                                    .role(Role::RowGroup)
                                    .child(HeaderRow::new(current_sort).on_sort(sort_by)),
                            )
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .children_look(|look| {
                                                look
                                                    .not_last(|look| {
                                                        look.border_b(theme().hairline).border_color(theme().border)
                                                    })
                                            }),
                                    )
                                    .role(Role::RowGroup)
                                    .children(
                                        entry_rows
                                            .into_iter()
                                            .map(|row| {
                                                EntryRow::new(
                                                        row.item,
                                                        row.presence,
                                                        current_open_tasks.clone(),
                                                        actions.clone(),
                                                    )
                                                    .key(row.key.clone())
                                                    .on_resend(resend)
                                                    .on_revoke(revoke)
                                            }),
                                    ),
                            )
                            .when(
                                is_empty_search,
                                |parent| {
                                    parent
                                        .child(
                                            div()
                                                .look(
                                                    Look::new()
                                                        .flex()
                                                        .flex_col()
                                                        .items_center()
                                                        .gap_3()
                                                        .px_4()
                                                        .py_12()
                                                        .text_center(),
                                                )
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
                            ),
                    ),
            )
    }
}
