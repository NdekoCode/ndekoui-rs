//! The Team page: each member's card with the task they hold, its status
//! and estimate, the time tracked today and an activity panel, the
//! invitations still waiting below them, a search across both, and a
//! popover that invites someone.

use dioxus::prelude::*;
use ndekoui_dioxus::cn;
use ndekoui_dioxus::icons::{SearchIcon, XIcon};
use ndekoui_dioxus::motion::{
    Length, PresenceMode, PresenceMotion, PresenceRow, Target, Transition, use_presence_list,
    use_row_presence,
};
use ndekoui_dioxus::use_prefers_reduced_motion;

use crate::components::lib::motion_presets::EASE_OUT_STRONG;
use crate::components::ui::button::{Button, ButtonVariant};
use crate::components::ui::input::Input;

use super::data::{Invitation, Member, MemberTask, Presence, TEAM_NAME};
use super::invitation_row::InvitationRow;
use super::invite_popover::InvitePopover;
use super::member_card::{MemberActions, MemberCard};
use super::member_parts::MEMBER_GRID;
use super::use_team::TeamState;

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

const PRESENCE_OUT: Transition = Transition::tween(0.14, EASE_OUT_STRONG);

const ITEM_HIDDEN: Target = Target {
    height: Some(Length::Px(0.0)),
    opacity: Some(0.0),
    css: &[("overflow", "hidden")],
    ..Target::NONE
};

const ITEM_PRESENCE: PresenceMotion = PresenceMotion {
    initial: ITEM_HIDDEN,
    animate: Target {
        height: Some(Length::Auto),
        opacity: Some(1.0),
        rest_css: &[("overflow", "visible")],
        ..Target::NONE
    },
    exit: ITEM_HIDDEN,
    transition: PRESENCE_IN,
    delay: 0.0,
    exit_transition: PRESENCE_OUT,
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

fn entry_key_of(entry: &Entry) -> String {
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

fn column_class_of(index: usize, column: &ColumnLabel) -> String {
    let divider = divider_of(index);
    let alignment = alignment_of(column.is_figure);
    cn(&[COLUMN, divider, alignment])
}

/// The labels of the columns, lined up with the cards' dividers.
#[component]
fn ColumnLabels() -> Element {
    let classes = cn(&[
        MEMBER_GRID,
        "text-muted-foreground hidden h-9 text-xs font-medium xl:grid",
    ]);
    rsx! {
        div { aria_hidden: "true", class: classes,
            for (index, column) in COLUMN_LABELS.iter().enumerate() {
                span {
                    key: "{column.label}",
                    class: column_class_of(index, column),
                    "{column.label}"
                }
            }
            span { class: "hairline-l border-border" }
        }
    }
}

/// One row of the list, folding open as it joins and closing as it leaves.
#[component]
fn EntryRow(
    entry: Entry,
    presence: PresenceRow,
    motion: PresenceMotion,
    open_tasks: Vec<MemberTask>,
    actions: MemberActions,
    on_resend: EventHandler<String>,
    on_revoke: EventHandler<String>,
) -> Element {
    let presence = use_row_presence(presence, motion);
    let body = match entry {
        Entry::Member(member) => rsx! {
            MemberCard { member, open_tasks, actions }
        },
        Entry::Invitation(invitation) => rsx! {
            InvitationRow { invitation, on_resend, on_revoke }
        },
    };
    rsx! {
        li {
            style: presence.style(),
            "data-ndekoui-presence": presence.mark(),
            onmounted: move |event| presence.on_mounted(event),
            div { class: "pb-2", {body} }
        }
    }
}

/// The Team page: each member's card with the task they hold, its status
/// and estimate, the time tracked today and an activity panel, the
/// invitations still waiting below them, a search across both, and a
/// popover that invites someone.
#[component]
pub fn TeamPage(team: TeamState) -> Element {
    let mut query = use_signal(String::new);
    let should_reduce_motion = use_prefers_reduced_motion();
    let item_variants = item_variants_of(should_reduce_motion());
    let normalized_query = normalize_query(&query());
    let all_members = (team.members)();
    let all_invitations = (team.invitations)();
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
    let current_open_tasks = (team.open_tasks)();
    let rows = use_presence_list(&visible_entries, entry_key_of, PresenceMode::Sync);
    let entry_rows = rows.rows();
    rsx! {
        div { class: "flex min-h-0 w-full flex-1 flex-col overflow-y-auto",
            div { class: "hairline-b border-border flex flex-wrap items-center gap-x-3 gap-y-2 px-4 py-3 md:px-6",
                div { class: "flex min-w-0 items-baseline gap-2",
                    h1 { class: "truncate text-lg font-semibold", "{TEAM_NAME} team" }
                    span { class: "text-muted-foreground text-xs tabular-nums", "{counts_text}" }
                }
                div { class: "flex w-full items-center gap-2 sm:ml-auto sm:w-auto",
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
                        on_invite: team.invite,
                    }
                }
            }
            div { class: "flex flex-col gap-3 px-4 pt-3 pb-6 md:px-6",
                ColumnLabels {}
                if is_empty_search {
                    div { class: EMPTY_SEARCH,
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
                ul { class: "flex flex-col",
                    for row in entry_rows {
                        EntryRow {
                            key: "{row.key}",
                            entry: row.item,
                            presence: row.presence,
                            motion: item_variants,
                            open_tasks: current_open_tasks.clone(),
                            actions: team.actions,
                            on_resend: team.resend_invitation,
                            on_revoke: team.revoke_invitation,
                        }
                    }
                }
            }
        }
    }
}
