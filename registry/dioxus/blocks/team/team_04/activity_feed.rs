//! What the team did lately, the newest first, folded after a few rows.

use dioxus::prelude::*;
use ndekoui_dioxus::cn;
use ndekoui_dioxus::icons::ChevronDownIcon;
use ndekoui_dioxus::motion::{
    PresenceMode, PresenceMotion, PresenceRow, use_presence_list, use_row_presence,
};
use ndekoui_dioxus::use_prefers_reduced_motion;

use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};

use super::data::{Activity, ActivityKind, MEMBERS, Member};
use super::parts::{IssueTypeGem, MemberAvatar, row_collapse_of};

const COLLAPSED_LIMIT: usize = 4;

const CHEVRON: &str = "transition-transform duration-200 ease-(--ease-out-strong)";

fn verb_of(kind: ActivityKind) -> &'static str {
    match kind {
        ActivityKind::Closed => "closed",
        ActivityKind::Commented => "commented on",
        ActivityKind::Moved => "moved",
        ActivityKind::Created => "created",
    }
}

fn member_of(member_id: &str) -> Member {
    let found = MEMBERS.iter().find(|member| member.id == member_id);
    let Some(found) = found else {
        return MEMBERS[0];
    };
    *found
}

fn more_label_of(hidden_count: usize, is_expanded: bool) -> String {
    if is_expanded {
        return "Show less".to_string();
    }
    if hidden_count == 1 {
        return "Show 1 more".to_string();
    }
    format!("Show {hidden_count} more")
}

fn visible_activity_of(activity: &[Activity], is_expanded: bool) -> Vec<Activity> {
    if is_expanded {
        return activity.to_vec();
    }
    let shown = activity.len().min(COLLAPSED_LIMIT);
    activity[..shown].to_vec()
}

/// The words of a comment, quoted under its line.
fn quote_of(activity: &Activity) -> Option<&'static str> {
    let is_comment = activity.kind == ActivityKind::Commented;
    if !is_comment {
        return None;
    }
    activity.detail
}

/// Where a move took the issue, after its title.
fn suffix_of(activity: &Activity) -> String {
    let is_move = activity.kind == ActivityKind::Moved;
    if !is_move {
        return String::new();
    }
    let Some(detail) = activity.detail else {
        return String::new();
    };
    format!(" {detail}")
}

fn chevron_class_of(is_expanded: bool) -> String {
    if is_expanded {
        return cn(&[CHEVRON, "rotate-180"]);
    }
    cn(&[CHEVRON])
}

/// One thing a member did, folding open as it joins the list.
#[component]
fn ActivityRow(activity: Activity, presence: PresenceRow, motion: PresenceMotion) -> Element {
    let presence = use_row_presence(presence, motion);
    let member = member_of(activity.member_id);
    let verb = verb_of(activity.kind);
    let title = activity.task.title;
    let suffix = suffix_of(&activity);
    let quote = quote_of(&activity);
    rsx! {
        li {
            class: "overflow-hidden",
            style: presence.style(),
            "data-ndekoui-presence": presence.mark(),
            onmounted: move |event| presence.on_mounted(event),
            div { class: "flex items-start gap-3 pb-4",
                MemberAvatar { member }
                div { class: "flex min-w-0 flex-1 flex-col gap-1.5",
                    p { class: "text-muted-foreground text-[13px] leading-5",
                        span { class: "text-foreground font-medium", "{member.name}" }
                        " {verb} "
                        span { class: "text-foreground inline-flex items-baseline gap-1",
                            span { class: "self-center",
                                IssueTypeGem { issue_type: activity.task.issue_type }
                            }
                            span { class: "tabular-nums", "{activity.task.key}" }
                        }
                        " {title}{suffix}"
                    }
                    if let Some(detail) = quote {
                        p { class: "bg-foreground/[0.025] hairline-ring ring-border rounded-lg px-3 py-2 text-[13px] leading-5",
                            "{detail}"
                        }
                    }
                }
                span { class: "text-muted-foreground shrink-0 text-xs tabular-nums",
                    "{activity.age}"
                }
            }
        }
    }
}

/// The recent activity: four rows, and a button that unfolds the rest.
#[component]
pub fn ActivityFeed(activity: Vec<Activity>) -> Element {
    let should_reduce_motion = use_prefers_reduced_motion();
    let mut is_expanded = use_signal(|| false);
    let expanded = is_expanded();
    let visible = visible_activity_of(&activity, expanded);
    let total = activity.len();
    let hidden_count = total - visible.len();
    let has_more = total > COLLAPSED_LIMIT;
    let more_label = more_label_of(hidden_count, expanded);
    let chevron_class = chevron_class_of(expanded);
    let motion = row_collapse_of(should_reduce_motion());
    let rows = use_presence_list(&visible, |item: &Activity| item.id, PresenceMode::Sync);
    let activity_rows = rows.rows();
    rsx! {
        div { class: "flex flex-col",
            ul { aria_label: "Activity", class: "flex flex-col",
                for row in activity_rows {
                    ActivityRow {
                        key: "{row.key}",
                        activity: row.item,
                        presence: row.presence,
                        motion,
                    }
                }
            }
            if has_more {
                div {
                    Button {
                        variant: ButtonVariant::Ghost,
                        size: ButtonSize::Sm,
                        aria_expanded: "{expanded}",
                        onclick: move |_| is_expanded.toggle(),
                        class: "text-muted-foreground -ms-2",
                        ChevronDownIcon { class: chevron_class }
                        "{more_label}"
                    }
                }
            }
        }
    }
}
