pub mod data;
pub mod estimate_field;
pub mod invitation_row;
pub mod invite_popover;
pub mod member_parts;
pub mod member_row;

use std::cmp::Ordering;

use dioxus::prelude::*;
use ndekoui_dioxus::cn;
use ndekoui_dioxus::icons::{ChevronDownIcon, ChevronsUpDownIcon, SearchIcon, XIcon};
use ndekoui_dioxus::motion::{
    CubicBezier, PresenceMode, PresenceRow, Transition, use_layout_slide, use_presence_list,
};
use ndekoui_dioxus::use_prefers_reduced_motion;

use crate::components::ui::button::{Button, ButtonVariant};
use crate::components::ui::input::Input;

use self::data::{
    ActivityEntry, Invitation, Member, MemberTask, OPEN_TASKS, Presence, Role, StatusId, TEAM_NAME,
    first_invitations, first_members,
};
use self::invitation_row::InvitationRow;
use self::invite_popover::InvitePopover;
use self::member_parts::{TABLE_GRID, total_today_of, worked_today_of};
use self::member_row::{MemberActions, MemberRow};

/// A row of the table: a member or an invitation still waiting.
#[derive(Clone, Debug, PartialEq, Eq)]
enum Entry {
    Member(Member),
    Invitation(Invitation),
}

/// What the members are ordered by: the team's own order, or a column.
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

/// A column of the table's header.
struct Column {
    label: &'static str,
    sort_key: Option<SortKey>,
    class: &'static str,
}

const DEFAULT_SORT: Sort = Sort {
    key: SortKey::Team,
    direction: SortDirection::Ascending,
};

const COLUMNS: &[Column] = &[
    Column {
        label: "Member",
        sort_key: Some(SortKey::Name),
        class: "justify-start",
    },
    Column {
        label: "Current task",
        sort_key: None,
        class: "hairline-l hidden md:flex justify-start",
    },
    Column {
        label: "Worked today",
        sort_key: Some(SortKey::Worked),
        class: "hairline-l hidden xl:flex justify-center",
    },
    Column {
        label: "Estimate",
        sort_key: Some(SortKey::Estimate),
        class: "hairline-l hidden xl:flex justify-center",
    },
    Column {
        label: "Total today",
        sort_key: Some(SortKey::Total),
        class: "md:hairline-l justify-end md:justify-center",
    },
];

const COLUMN: &str = "border-border flex items-center px-4";

const SORT_BUTTON: &str = "group/sort hover:text-foreground focus-visible:ring-ring/25 -mx-1 inline-flex cursor-pointer items-center gap-1 rounded-sm px-1 outline-none focus-visible:ring-[3px]";

const IDLE_SORT_GLYPH: &str =
    "size-3 opacity-0 transition-opacity duration-150 group-hover/sort:opacity-100";

const TABLE: &str = "bg-card hairline-ring ring-border overflow-hidden rounded-xl shadow-[0_1px_2px_rgb(0_0_0/0.04)]";

const SORT_GLYPH_TRANSITION: Transition =
    Transition::tween(0.15, CubicBezier::new(0.2, 0.0, 0.0, 1.0));

/// How a member row slides to its new place when the order changes, as its
/// `layout='position'` with a spring.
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

/// The two members in the column's own order, before the direction.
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

/// The members in the order `sort` asks; equal ones keep the team's order.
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

fn direction_name_of(direction: SortDirection) -> &'static str {
    match direction {
        SortDirection::Ascending => "ascending",
        SortDirection::Descending => "descending",
    }
}

fn aria_sort_of(sort: Sort, key: Option<SortKey>) -> Option<&'static str> {
    let key = key?;
    if sort.key == key {
        let name = direction_name_of(sort.direction);
        return Some(name);
    }
    Some("none")
}

/// The chevron of the sorted column points down, and turns up for an
/// ascending order.
fn glyph_transform_of(direction: SortDirection) -> &'static str {
    match direction {
        SortDirection::Ascending => "rotate(180deg)",
        SortDirection::Descending => "none",
    }
}

fn sort_glyph_transition_of(should_reduce_motion: bool) -> Transition {
    if should_reduce_motion {
        return Transition::Instant;
    }
    SORT_GLYPH_TRANSITION
}

/// The chevron's turn, eased as motion animates the changed variant.
fn glyph_style_of(direction: SortDirection, transition: Transition) -> String {
    let transform = glyph_transform_of(direction);
    let timing = transition.css_timing();
    let turning = timing.transition("transform");
    format!("transform:{transform};transition:{turning}")
}

fn column_class_of(column: &Column) -> String {
    cn(&[COLUMN, column.class])
}

fn key_of(entry: &Entry) -> String {
    match entry {
        Entry::Member(member) => member.id.to_string(),
        Entry::Invitation(invitation) => invitation.id.clone(),
    }
}

/// The order of the rows, which the slide follows.
fn layout_of(entries: &[Entry]) -> String {
    let mut keys = Vec::new();
    for entry in entries {
        keys.push(key_of(entry));
    }
    keys.join(",")
}

/// The members whose name holds the query, in the order `sort` asks, then
/// the invitations whose address holds it.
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

/// The chevron of a sortable column: hidden until hovered, then pointing
/// the way the sorted column runs.
#[component]
fn SortGlyph(sort: Sort, column_key: SortKey) -> Element {
    let should_reduce_motion = use_prefers_reduced_motion();
    let is_sorted = sort.key == column_key;
    if !is_sorted {
        return rsx! {
            ChevronsUpDownIcon { class: IDLE_SORT_GLYPH }
        };
    }
    let transition = sort_glyph_transition_of(should_reduce_motion());
    let glyph_style = glyph_style_of(sort.direction, transition);
    rsx! {
        span { class: "flex", style: glyph_style,
            ChevronDownIcon { class: "text-foreground size-3" }
        }
    }
}

/// The labels of the columns; a sortable one orders the members when
/// pressed, and again the other way.
#[component]
fn HeaderRow(sort: Sort, on_sort: EventHandler<SortKey>) -> Element {
    let classes = cn(&[
        TABLE_GRID,
        "hairline-b border-border text-muted-foreground h-9 text-xs font-medium",
    ]);
    rsx! {
        div { role: "row", class: classes,
            for column in COLUMNS {
                div {
                    key: "{column.label}",
                    role: "columnheader",
                    "aria-sort": aria_sort_of(sort, column.sort_key),
                    class: column_class_of(column),
                    if let Some(key) = column.sort_key {
                        button {
                            r#type: "button",
                            onclick: move |_| on_sort.call(key),
                            class: SORT_BUTTON,
                            "{column.label}"
                            SortGlyph { sort, column_key: key }
                        }
                    } else {
                        "{column.label}"
                    }
                }
            }
            div {
                role: "columnheader",
                class: "md:hairline-l border-border flex items-center justify-center",
                span { class: "sr-only", "Actions" }
            }
        }
    }
}

/// One row of the table, opening as it joins and closing as it leaves.
#[component]
fn EntryRow(
    entry: Entry,
    presence: PresenceRow,
    open_tasks: Vec<MemberTask>,
    actions: MemberActions,
    on_resend: EventHandler<String>,
    on_revoke: EventHandler<String>,
) -> Element {
    match entry {
        Entry::Member(member) => rsx! {
            MemberRow {
                member,
                presence,
                open_tasks,
                actions,
            }
        },
        Entry::Invitation(invitation) => rsx! {
            InvitationRow {
                invitation,
                presence,
                on_resend,
                on_revoke,
            }
        },
    }
}

/// A team's day as one table: each member's task with its status and
/// estimate, the time tracked today and an activity panel, the invitations
/// still waiting below them, columns that sort the members, a search across
/// both, and a popover that invites several people at once.
#[component]
pub fn Team02() -> Element {
    let mut members = use_signal(first_members);
    let mut invitations = use_signal(first_invitations);
    let mut open_tasks = use_signal(|| OPEN_TASKS.to_vec());
    let mut query = use_signal(String::new);
    let mut sort = use_signal(|| DEFAULT_SORT);
    let should_reduce_motion = use_prefers_reduced_motion();
    let slide = use_layout_slide();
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
    // While rendering, before the page shows the new order.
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
    let rows = use_presence_list(&visible_entries, key_of, PresenceMode::Sync);
    let entry_rows = rows.rows();
    let mut return_task = move |task: Option<MemberTask>| {
        let Some(task) = task else {
            return;
        };
        open_tasks.with_mut(|tasks| tasks.insert(0, task));
    };
    let assign_task = use_callback(move |(member_id, task): (&'static str, MemberTask)| {
        open_tasks.with_mut(|tasks| tasks.retain(|candidate| candidate.id != task.id));
        let assign = |member: &mut Member| set_task(member, Some(task));
        members.with_mut(|list| update_member(list, member_id, assign));
    });
    let unassign_task = use_callback(move |member_id: &'static str| {
        let task = task_of_member(&members.peek(), member_id);
        return_task(task);
        let unassign = |member: &mut Member| set_task(member, None);
        members.with_mut(|list| update_member(list, member_id, unassign));
    });
    let change_status = use_callback(move |(member_id, status): (&'static str, StatusId)| {
        let change = |member: &mut Member| set_status(member, status);
        members.with_mut(|list| update_member(list, member_id, change));
    });
    let change_estimate = use_callback(move |(member_id, minutes): (&'static str, u32)| {
        let change = |member: &mut Member| member.estimate_minutes = minutes;
        members.with_mut(|list| update_member(list, member_id, change));
    });
    let add_time = use_callback(move |(member_id, minutes): (&'static str, u32)| {
        let add = |member: &mut Member| add_time_to(member, minutes);
        members.with_mut(|list| update_member(list, member_id, add));
    });
    let change_role = use_callback(move |(member_id, role): (&'static str, Role)| {
        let change = |member: &mut Member| member.role = role;
        members.with_mut(|list| update_member(list, member_id, change));
    });
    let remove_member = use_callback(move |member_id: &'static str| {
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
    let sort_by = move |key: SortKey| {
        let current = *sort.peek();
        let next = next_sort(current, key);
        sort.set(next);
    };
    let invite = move |(email, role): (String, Role)| {
        let invitation = Invitation {
            id: format!("invite-{email}"),
            email,
            role,
            sent_label: "Sent just now",
        };
        invitations.with_mut(|list| list.push(invitation));
    };
    let resend = move |invitation_id: String| {
        invitations.with_mut(|list| mark_resent(list, &invitation_id));
    };
    let revoke = move |invitation_id: String| {
        invitations.with_mut(|list| list.retain(|invitation| invitation.id != invitation_id));
    };
    rsx! {
        div { class: "bg-background text-foreground flex min-h-dvh w-full flex-col",
            div { class: "hairline-b border-border flex flex-wrap items-center gap-x-3 gap-y-2 px-4 py-3 md:px-6",
                div { class: "flex min-w-0 items-baseline gap-2",
                    h1 { class: "truncate text-lg font-semibold", "{TEAM_NAME} team" }
                    span { class: "text-muted-foreground text-xs tabular-nums", "{counts_text}" }
                }
                div { class: "flex w-full items-center gap-2 sm:ml-auto sm:w-auto",
                    if is_sorted {
                        Button {
                            variant: ButtonVariant::Ghost,
                            onclick: move |_| sort.set(DEFAULT_SORT),
                            class: "hidden sm:inline-flex",
                            "Team order"
                        }
                    }
                    div { class: "relative min-w-0 flex-1 sm:w-56 sm:flex-none",
                        SearchIcon { class: "text-muted-foreground pointer-events-none absolute top-1/2 left-2.5 size-4 -translate-y-1/2" }
                        Input {
                            r#type: "search",
                            value: typed.clone(),
                            placeholder: "Search people",
                            aria_label: "Search members and invitations",
                            on_value_change: move |text: String| query.set(text),
                            class: "pl-8",
                        }
                    }
                    InvitePopover {
                        team_name: TEAM_NAME,
                        taken_emails,
                        on_invite: invite,
                    }
                }
            }
            div { class: "px-4 pt-3 pb-6 md:px-6",
                div {
                    role: "table",
                    aria_label: "Members of the {TEAM_NAME} team",
                    class: TABLE,
                    div { role: "rowgroup",
                        HeaderRow { sort: current_sort, on_sort: sort_by }
                    }
                    div {
                        role: "rowgroup",
                        class: "hairline-divide-y divide-border",
                        "data-ndekoui-slide": slide.mark(),
                        onmounted: move |event| slide.on_mounted(event),
                        for row in entry_rows {
                            EntryRow {
                                key: "{row.key}",
                                entry: row.item,
                                presence: row.presence,
                                open_tasks: current_open_tasks.clone(),
                                actions,
                                on_resend: resend,
                                on_revoke: revoke,
                            }
                        }
                    }
                    if is_empty_search {
                        div { class: "flex flex-col items-center gap-3 px-4 py-12 text-center",
                            div { class: "flex flex-col gap-1",
                                p { class: "text-sm font-medium", "{no_match_text}" }
                                p { class: "text-muted-foreground text-[13px]",
                                    "Search by first name, last name or e-mail address"
                                }
                            }
                            Button {
                                variant: ButtonVariant::Outline,
                                onclick: move |_| query.set(String::new()),
                                XIcon {}
                                "Clear search"
                            }
                        }
                    }
                }
            }
        }
    }
}
