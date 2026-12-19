use dioxus::prelude::*;
use ndekoui_dioxus::motion::{PresenceMode, PresenceRow, use_presence_list, use_row_presence};
use ndekoui_dioxus::use_prefers_reduced_motion;

use crate::components::lib::agent_run::series_color_of;
use crate::components::lib::brand_logos::BrandSlug;
use crate::components::lib::demonstration::pressed_solid_of;
use crate::components::lib::motion_presets::row_presence_of;
use crate::components::ui::avatar::Avatar;
use crate::components::ui::brand_tile::{BrandTile, BrandTileSize};
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::chat_motion::Fold;
use crate::components::ui::mesh_tile::MeshTile;

use super::data::{
    Activity, ActivityKind, Actor, CODER, DIFF_STATS, ISSUE, PLAN_STEPS, REVIEWER_NAME, activity_of,
};
use super::session::{PlanDecision, PlanStatus};

/// An entry of the activity as its row draws it: a leaving row keeps what
/// it showed last.
#[derive(Clone, PartialEq)]
struct Entry {
    id: &'static str,
    is_last: bool,
    plan: PlanStatus,
}

fn entries_of(events: &[&'static str], plan: PlanStatus) -> Vec<Entry> {
    let last_id = events.last().copied();
    events
        .iter()
        .map(|id| entry_of(id, last_id, plan))
        .collect()
}

fn entry_of(id: &'static str, last_id: Option<&'static str>, plan: PlanStatus) -> Entry {
    let is_last = last_id == Some(id);
    Entry { id, is_last, plan }
}

/// The agent's tile, in its series colour.
#[component]
pub fn CoderTile() -> Element {
    let color = series_color_of(CODER.series);

    rsx! {
        MeshTile { seed: CODER.name, color, class: "size-6 rounded-md" }
    }
}

#[component]
fn ActorMark(actor: Actor) -> Element {
    if actor == Actor::Coder {
        return rsx! {
            CoderTile {}
        };
    }
    rsx! {
        Avatar { class: "size-6", seed: REVIEWER_NAME }
    }
}

fn actor_name_of(actor: Actor) -> &'static str {
    if actor == Actor::Coder {
        return CODER.name;
    }
    REVIEWER_NAME
}

#[component]
fn PlanBody(
    plan: PlanStatus,
    pressed: Option<&'static str>,
    on_decide: EventHandler<PlanDecision>,
) -> Element {
    let is_pending = plan == PlanStatus::Pending;
    let is_approve_pressed = pressed == Some("approve");
    let approve_class = pressed_solid_of(is_approve_pressed);

    rsx! {
        div { class: "bg-foreground/[0.04] mt-2 flex flex-col gap-1 rounded-lg p-3",
            ol { class: "flex flex-col gap-1.5 text-[13px]",
                for (index, step) in PLAN_STEPS.iter().enumerate() {
                    li { key: "{step}", class: "flex gap-2.5",
                        span { class: "text-muted-foreground w-3 shrink-0 tabular-nums",
                            {(index + 1).to_string()}
                        }
                        "{step}"
                    }
                }
            }
            Fold { open: is_pending,
                div { class: "flex flex-wrap items-center gap-2 pt-2",
                    Button {
                        r#type: "button",
                        size: ButtonSize::Sm,
                        onclick: move |_| on_decide.call(PlanDecision::Approved),
                        class: approve_class,
                        "Approve the plan"
                    }
                    Button {
                        r#type: "button",
                        size: ButtonSize::Sm,
                        variant: ButtonVariant::Outline,
                        onclick: move |_| on_decide.call(PlanDecision::Changes),
                        "Ask for changes"
                    }
                    span { class: "text-muted-foreground text-xs",
                        "Nothing is written before you approve"
                    }
                }
            }
        }
    }
}

fn added_style() -> String {
    let total = DIFF_STATS.additions + DIFF_STATS.deletions;
    let added_share = f64::from(DIFF_STATS.additions) / f64::from(total);
    format!("transform:scaleX({added_share})")
}

#[component]
fn DiffBar() -> Element {
    rsx! {
        span {
            "aria-hidden": "true",
            class: "bg-destructive/50 relative h-1.5 w-16 overflow-hidden rounded-full",
            span {
                style: added_style(),
                class: "bg-success absolute inset-0 origin-left",
            }
        }
    }
}

#[component]
fn PullRequestBody() -> Element {
    let additions = DIFF_STATS.additions;
    let deletions = DIFF_STATS.deletions;
    let files = DIFF_STATS.files;

    rsx! {
        div { class: "bg-foreground/[0.04] mt-2 flex flex-wrap items-center gap-x-3 gap-y-2 rounded-lg p-3",
            BrandTile {
                brand: BrandSlug::GitHub,
                size: BrandTileSize::Lg,
                title: "GitHub",
            }
            span { class: "min-w-40 flex-1 text-[13px] font-medium", {ISSUE.pull_request} }
            span { class: "flex items-center gap-2 text-xs tabular-nums",
                span { class: "text-success-foreground", "+{additions}" }
                span { class: "text-destructive-ink", "-{deletions}" }
                DiffBar {}
                span { class: "text-muted-foreground", "{files} files" }
            }
        }
    }
}

#[component]
fn EntryText(activity: &'static Activity) -> Element {
    let name = actor_name_of(activity.actor);
    let text = activity.text;
    let Some(hash) = activity.hash else {
        return rsx! {
            p { class: "text-[13px] leading-6",
                span { class: "font-medium", "{name}" }
                " "
                span { class: "text-muted-foreground", "{text}" }
            }
        };
    };
    rsx! {
        p { class: "text-[13px] leading-6",
            span { class: "font-medium", "{name}" }
            " "
            span { class: "text-muted-foreground", "pushed" }
            " "
            code { class: "bg-foreground/[0.05] rounded-sm px-1 py-0.5 font-mono text-xs",
                "{hash}"
            }
            " {text}"
        }
    }
}

#[component]
fn TimelineRow(
    entry: Entry,
    presence: PresenceRow,
    pressed: Option<&'static str>,
    on_decide: EventHandler<PlanDecision>,
) -> Element {
    let should_reduce_motion = use_prefers_reduced_motion();
    let motion = row_presence_of(should_reduce_motion());
    let presence = use_row_presence(presence, motion);
    let activity = activity_of(entry.id);
    let is_plan = activity.kind == ActivityKind::Plan;
    let is_pull_request = activity.kind == ActivityKind::PullRequest;

    rsx! {
        li {
            class: "overflow-hidden",
            style: presence.style(),
            "data-ndekoui-presence": presence.mark(),
            onmounted: move |event| presence.on_mounted(event),
            div { class: "relative flex gap-3 pb-4",
                if !entry.is_last {
                    span {
                        "aria-hidden": "true",
                        class: "bg-border absolute top-7 bottom-1 left-3 w-px",
                    }
                }
                ActorMark { actor: activity.actor }
                div { class: "min-w-0 flex-1",
                    EntryText { activity }
                    if is_plan {
                        PlanBody { plan: entry.plan, pressed, on_decide }
                    }
                    if is_pull_request {
                        PullRequestBody {}
                    }
                }
            }
        }
    }
}

/// The task's activity, oldest first: each entry slides in as it lands, the
/// plan carries its approval, and the pull request its diff.
#[component]
pub fn Timeline(
    events: Vec<&'static str>,
    plan: PlanStatus,
    pressed: Option<&'static str>,
    on_decide: EventHandler<PlanDecision>,
) -> Element {
    let entries = entries_of(&events, plan);
    let list = use_presence_list(&entries, |entry: &Entry| entry.id, PresenceMode::Sync);
    let rows = list.rows();

    rsx! {
        ol { "aria-label": "Activity", class: "flex flex-col",
            for row in rows {
                TimelineRow {
                    key: "{row.key}",
                    entry: row.item,
                    presence: row.presence,
                    pressed,
                    on_decide,
                }
            }
        }
    }
}
