pub mod data;
pub mod estimate_field;
pub mod invitation_row;
pub mod invite_popover;
pub mod member_parts;
pub mod member_row;

use std::cmp::Ordering;

use leptos::ev;
use leptos::prelude::*;
use ndekoui_leptos::cn;
use ndekoui_leptos::icons::{ChevronDownIcon, ChevronsUpDownIcon, SearchIcon, XIcon};
use ndekoui_leptos::motion::{
    CubicBezier, PresenceMode, PresenceRow, Transition, use_layout_slide, use_presence_list,
};
use ndekoui_leptos::use_prefers_reduced_motion;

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

/// The chevron of a sortable column: hidden until hovered, then pointing
/// the way the sorted column runs.
#[component]
fn SortGlyph(sort: Signal<Sort>, column_key: SortKey) -> impl IntoView {
    let should_reduce_motion = use_prefers_reduced_motion();
    let is_sorted = move || sort.get().key == column_key;
    let glyph_style = move || {
        let direction = sort.get().direction;
        let transition = sort_glyph_transition_of(should_reduce_motion.get());
        glyph_style_of(direction, transition)
    };
    let idle = || view! { <ChevronsUpDownIcon class=IDLE_SORT_GLYPH /> };
    view! {
        <Show when=is_sorted fallback=idle>
            <span class="flex" style=glyph_style>
                <ChevronDownIcon class="text-foreground size-3" />
            </span>
        </Show>
    }
}

fn column_header_of(
    column: &'static Column,
    sort: Signal<Sort>,
    on_sort: Callback<SortKey>,
) -> AnyView {
    let sort_key = column.sort_key;
    let aria_sort = move || aria_sort_of(sort.get(), sort_key);
    let classes = cn(&[COLUMN, column.class]);
    let label = column.label;
    let Some(key) = sort_key else {
        return view! {
            <div role="columnheader" aria-sort=aria_sort class=classes>
                {label}
            </div>
        }
        .into_any();
    };
    let sort_by_column = move |_: ev::MouseEvent| on_sort.run(key);
    view! {
        <div role="columnheader" aria-sort=aria_sort class=classes>
            <button type="button" on:click=sort_by_column class=SORT_BUTTON>
                {label}
                <SortGlyph sort=sort column_key=key />
            </button>
        </div>
    }
    .into_any()
}

/// The labels of the columns; a sortable one orders the members when
/// pressed, and again the other way.
#[component]
fn HeaderRow(#[prop(into)] sort: Signal<Sort>, on_sort: Callback<SortKey>) -> impl IntoView {
    let listed = COLUMNS.iter();
    let columns = listed.map(move |column| column_header_of(column, sort, on_sort));
    let columns = columns.collect_view();
    let classes = cn(&[
        TABLE_GRID,
        "hairline-b border-border text-muted-foreground h-9 text-xs font-medium",
    ]);
    view! {
        <div role="row" class=classes>
            {columns}
            <div
                role="columnheader"
                class="md:hairline-l border-border flex items-center justify-center"
            >
                <span class="sr-only">"Actions"</span>
            </div>
        </div>
    }
}

/// A member's row in the table, following the member as they change.
#[component]
fn MemberItem(
    first: Member,
    presence: PresenceRow,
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
    view! {
        <MemberRow member=member presence=presence open_tasks=open_tasks actions=actions />
    }
}

/// An invitation's row in the table, following its sent label.
#[component]
fn InvitationItem(
    first: Invitation,
    presence: PresenceRow,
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
    view! {
        <InvitationRow
            invitation=invitation
            presence=presence
            on_resend=on_resend
            on_revoke=on_revoke
        />
    }
}

/// One row of the table, opening as it joins and closing as it leaves.
#[component]
fn EntryRow(
    first: Entry,
    presence: PresenceRow,
    members: RwSignal<Vec<Member>>,
    invitations: RwSignal<Vec<Invitation>>,
    open_tasks: RwSignal<Vec<MemberTask>>,
    actions: MemberActions,
    on_resend: Callback<String>,
    on_revoke: Callback<String>,
) -> impl IntoView {
    match first {
        Entry::Member(member) => view! {
            <MemberItem
                first=member
                presence=presence
                members=members
                open_tasks=open_tasks
                actions=actions
            />
        }
        .into_any(),
        Entry::Invitation(invitation) => view! {
            <InvitationItem
                first=invitation
                presence=presence
                invitations=invitations
                on_resend=on_resend
                on_revoke=on_revoke
            />
        }
        .into_any(),
    }
}

/// A team's day as one table: each member's task with its status and
/// estimate, the time tracked today and an activity panel, the invitations
/// still waiting below them, columns that sort the members, a search across
/// both, and a popover that invites several people at once.
#[component]
pub fn Team02() -> impl IntoView {
    let members = RwSignal::new(first_members());
    let invitations = RwSignal::new(first_invitations());
    let open_tasks = RwSignal::new(OPEN_TASKS.to_vec());
    let query = RwSignal::new(String::new());
    let sort = RwSignal::new(DEFAULT_SORT);
    let should_reduce_motion = use_prefers_reduced_motion();
    let slide = use_layout_slide();
    let normalized_query = Memo::new(move |_| query.with(|text| normalize_query(text)));
    let visible_entries = Memo::new(move |_| {
        let query = normalized_query.get();
        let current_sort = sort.get();
        let all_members = members.get();
        invitations.with(|pending| visible_entries_of(&all_members, pending, &query, current_sort))
    });
    let drawn = RwSignal::new(visible_entries.get_untracked());
    // Effects run after mount, and never on the server. The rows are
    // measured before the page shows the new order, then slide there.
    Effect::new(move |_| {
        let next = visible_entries.get();
        let is_drawn = drawn.with_untracked(|shown| *shown == next);
        if is_drawn {
            return;
        }
        let next_layout = layout_of(&next);
        let drawn_layout = drawn.with_untracked(|shown| layout_of(shown));
        let has_moved = next_layout != drawn_layout;
        if has_moved {
            let reduce = should_reduce_motion.get_untracked();
            slide.slide_on_change(ROW_LAYOUT, reduce);
        }
        drawn.set(next);
    });
    let is_empty_search = move || {
        let has_query = normalized_query.with(|text| !text.is_empty());
        let has_no_match = visible_entries.with(Vec::is_empty);
        has_query && has_no_match
    };
    let is_sorted = move || sort.get().key != SortKey::Team;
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
    let sort_by = Callback::new(move |key: SortKey| {
        let current = sort.get_untracked();
        let next = next_sort(current, key);
        sort.set(next);
    });
    let reset_sort = move |_: ev::MouseEvent| sort.set(DEFAULT_SORT);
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
    let rows = use_presence_list(drawn, key_of, PresenceMode::Sync);
    let title = format!("{TEAM_NAME} team");
    let table_label = format!("Members of the {TEAM_NAME} team");
    view! {
        <div class="bg-background text-foreground flex min-h-dvh w-full flex-col">
            <div class="hairline-b border-border flex flex-wrap items-center gap-x-3 gap-y-2 px-4 py-3 md:px-6">
                <div class="flex min-w-0 items-baseline gap-2">
                    <h1 class="truncate text-lg font-semibold">{title}</h1>
                    <span class="text-muted-foreground text-xs tabular-nums">{counts_text}</span>
                </div>
                <div class="flex w-full items-center gap-2 sm:ml-auto sm:w-auto">
                    <Show when=is_sorted>
                        <Button
                            variant=ButtonVariant::Ghost
                            on_click=reset_sort
                            class="hidden sm:inline-flex"
                        >
                            "Team order"
                        </Button>
                    </Show>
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
            <div class="px-4 pt-3 pb-6 md:px-6">
                <div role="table" aria-label=table_label class=TABLE>
                    <div role="rowgroup">
                        <HeaderRow sort=sort on_sort=sort_by />
                    </div>
                    <div role="rowgroup" class="hairline-divide-y divide-border" node_ref=slide.node()>
                        <For each=move || rows.rows() key=|row| row.key.clone() let:row>
                            <EntryRow
                                first=row.item
                                presence=row.presence
                                members=members
                                invitations=invitations
                                open_tasks=open_tasks
                                actions=actions
                                on_resend=resend
                                on_revoke=revoke
                            />
                        </For>
                    </div>
                    <Show when=is_empty_search>
                        <div class="flex flex-col items-center gap-3 px-4 py-12 text-center">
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
                </div>
            </div>
        </div>
    }
}
