use leptos::prelude::*;
use ndekoui_leptos::motion::{
    PresenceItem, PresenceMode, PresenceRow, use_presence_list, use_row_presence,
};
use ndekoui_leptos::use_prefers_reduced_motion;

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

fn latest_of(rows: Vec<PresenceItem<&'static str, Entry>>, key: &str, fallback: Entry) -> Entry {
    let row = rows.into_iter().find(|row| row.key == key);
    let Some(row) = row else {
        return fallback;
    };
    row.item
}

/// The agent's tile, in its series colour.
#[component]
pub fn CoderTile() -> impl IntoView {
    let color = series_color_of(CODER.series);

    view! { <MeshTile seed=CODER.name.to_string() color=color class="size-6 rounded-md" /> }
}

#[component]
fn ActorMark(actor: Actor) -> impl IntoView {
    if actor == Actor::Coder {
        return view! { <CoderTile /> }.into_any();
    }
    view! { <Avatar class="size-6" seed=REVIEWER_NAME /> }.into_any()
}

fn actor_name_of(actor: Actor) -> &'static str {
    if actor == Actor::Coder {
        return CODER.name;
    }
    REVIEWER_NAME
}

fn plan_step_view(index: usize, step: &'static str) -> impl IntoView {
    let number = index + 1;
    view! {
        <li class="flex gap-2.5">
            <span class="text-muted-foreground w-3 shrink-0 tabular-nums">{number}</span>
            {step}
        </li>
    }
}

#[component]
fn PlanBody(
    plan: Signal<PlanStatus>,
    pressed: Signal<Option<&'static str>>,
    on_decide: Callback<PlanDecision>,
) -> impl IntoView {
    let is_pending = Signal::derive(move || plan.get() == PlanStatus::Pending);
    let approve_class = Signal::derive(move || {
        let is_pressed = pressed.get() == Some("approve");
        pressed_solid_of(is_pressed).to_string()
    });
    let steps = move || {
        PLAN_STEPS
            .iter()
            .enumerate()
            .map(|(index, step)| plan_step_view(index, step))
            .collect_view()
    };

    view! {
        <div class="bg-foreground/[0.04] mt-2 flex flex-col gap-1 rounded-lg p-3">
            <ol class="flex flex-col gap-1.5 text-[13px]">{steps}</ol>
            <Fold open=is_pending>
                <div class="flex flex-wrap items-center gap-2 pt-2">
                    <Button
                        r#type="button"
                        size=ButtonSize::Sm
                        on_click=move |_| on_decide.run(PlanDecision::Approved)
                        class=approve_class
                    >
                        "Approve the plan"
                    </Button>
                    <Button
                        r#type="button"
                        size=ButtonSize::Sm
                        variant=ButtonVariant::Outline
                        on_click=move |_| on_decide.run(PlanDecision::Changes)
                    >
                        "Ask for changes"
                    </Button>
                    <span class="text-muted-foreground text-xs">
                        "Nothing is written before you approve"
                    </span>
                </div>
            </Fold>
        </div>
    }
}

fn added_style() -> String {
    let total = DIFF_STATS.additions + DIFF_STATS.deletions;
    let added_share = f64::from(DIFF_STATS.additions) / f64::from(total);
    format!("transform:scaleX({added_share})")
}

#[component]
fn DiffBar() -> impl IntoView {
    view! {
        <span
            aria-hidden="true"
            class="bg-destructive/50 relative h-1.5 w-16 overflow-hidden rounded-full"
        >
            <span style=added_style() class="bg-success absolute inset-0 origin-left" />
        </span>
    }
}

#[component]
fn PullRequestBody() -> impl IntoView {
    let additions = format!("+{}", DIFF_STATS.additions);
    let deletions = format!("-{}", DIFF_STATS.deletions);
    let files = format!("{} files", DIFF_STATS.files);

    view! {
        <div class="bg-foreground/[0.04] mt-2 flex flex-wrap items-center gap-x-3 gap-y-2 rounded-lg p-3">
            <BrandTile brand=BrandSlug::GitHub size=BrandTileSize::Lg title="GitHub" />
            <span class="min-w-40 flex-1 text-[13px] font-medium">{ISSUE.pull_request}</span>
            <span class="flex items-center gap-2 text-xs tabular-nums">
                <span class="text-success-foreground">{additions}</span>
                <span class="text-destructive-ink">{deletions}</span>
                <DiffBar />
                <span class="text-muted-foreground">{files}</span>
            </span>
        </div>
    }
}

#[component]
fn EntryText(activity: &'static Activity) -> impl IntoView {
    let name = actor_name_of(activity.actor);
    let Some(hash) = activity.hash else {
        return view! {
            <p class="text-[13px] leading-6">
                <span class="font-medium">{name}</span>
                " "
                <span class="text-muted-foreground">{activity.text}</span>
            </p>
        }
        .into_any();
    };
    view! {
        <p class="text-[13px] leading-6">
            <span class="font-medium">{name}</span>
            " "
            <span class="text-muted-foreground">"pushed"</span>
            " "
            <code class="bg-foreground/[0.05] rounded-sm px-1 py-0.5 font-mono text-xs">
                {hash}
            </code>
            " "
            {activity.text}
        </p>
    }
    .into_any()
}

#[component]
fn TimelineRow(
    entry: Signal<Entry>,
    presence: PresenceRow,
    pressed: Signal<Option<&'static str>>,
    on_decide: Callback<PlanDecision>,
) -> impl IntoView {
    let should_reduce_motion = use_prefers_reduced_motion();
    let motion = Signal::derive(move || row_presence_of(should_reduce_motion.get()));
    let presence = use_row_presence(presence, motion);
    let id = entry.with_untracked(|entry| entry.id);
    let activity = activity_of(id);
    let is_last = move || entry.with(|entry| entry.is_last);
    let plan = Signal::derive(move || entry.with(|entry| entry.plan));
    let is_plan = activity.kind == ActivityKind::Plan;
    let is_pull_request = activity.kind == ActivityKind::PullRequest;
    let plan_body = is_plan.then(|| {
        view! { <PlanBody plan=plan pressed=pressed on_decide=on_decide /> }
    });
    let pull_request_body = is_pull_request.then(|| view! { <PullRequestBody /> });

    view! {
        <li class="overflow-hidden" style=move || presence.style() node_ref=presence.node()>
            <div class="relative flex gap-3 pb-4">
                <Show when=move || !is_last()>
                    <span
                        aria-hidden="true"
                        class="bg-border absolute top-7 bottom-1 left-3 w-px"
                    />
                </Show>
                <ActorMark actor=activity.actor />
                <div class="min-w-0 flex-1">
                    <EntryText activity=activity />
                    {plan_body}
                    {pull_request_body}
                </div>
            </div>
        </li>
    }
}

/// The task's activity, oldest first: each entry slides in as it lands, the
/// plan carries its approval, and the pull request its diff.
#[component]
pub fn Timeline(
    #[prop(into)] events: Signal<Vec<&'static str>>,
    #[prop(into)] plan: Signal<PlanStatus>,
    #[prop(into)] pressed: Signal<Option<&'static str>>,
    on_decide: Callback<PlanDecision>,
) -> impl IntoView {
    let entries = Memo::new(move |_| {
        let plan = plan.get();
        events.with(|events| entries_of(events, plan))
    });
    let list = use_presence_list(entries, |entry: &Entry| entry.id, PresenceMode::Sync);
    let row = move |row: PresenceItem<&'static str, Entry>| {
        let key = row.key;
        let first = row.item;
        let entry = Signal::derive(move || latest_of(list.rows(), key, first.clone()));
        view! {
            <TimelineRow
                entry=entry
                presence=row.presence
                pressed=pressed
                on_decide=on_decide
            />
        }
    };

    view! {
        <ol aria-label="Activity" class="flex flex-col">
            <For each=move || list.rows() key=|row| row.key children=row />
        </ol>
    }
}
