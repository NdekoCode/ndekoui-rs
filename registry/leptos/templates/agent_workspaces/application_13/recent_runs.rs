use leptos::ev;
use leptos::prelude::*;
use ndekoui_leptos::motion::{
    PresenceMode, PresenceMotion, PresenceRow, use_presence_list, use_row_presence,
};
use ndekoui_leptos::{cn, use_id, use_prefers_reduced_motion};

use crate::components::core::word_roll::WordRoll;
use crate::components::hooks::use_agent_run::use_now;
use crate::components::lib::agent_run::{
    Timespan, elapsed_of, format_cost, format_duration, series_color_of,
};
use crate::components::lib::demonstration::pressed_solid_of;
use crate::components::lib::motion_presets::row_presence_of;
use crate::components::ui::badge::{Badge, BadgeVariant};
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::mesh_tile::{MeshTile, MeshTileSize};

use super::data::{RunStatus, agent_of};
use super::session::{Decision, Run};

const STATUS_ORDER: [RunStatus; 5] = [
    RunStatus::Queued,
    RunStatus::Running,
    RunStatus::Waiting,
    RunStatus::Done,
    RunStatus::Failed,
];

const SECOND_MS: u64 = 1000;

fn status_word_of(status: RunStatus) -> &'static str {
    match status {
        RunStatus::Queued => "Queued",
        RunStatus::Running => "Running",
        RunStatus::Waiting => "Waiting on you",
        RunStatus::Done => "Done",
        RunStatus::Failed => "Failed",
    }
}

fn status_words() -> Vec<String> {
    let words = STATUS_ORDER
        .iter()
        .map(|status| status_word_of(*status).to_string());
    words.collect()
}

fn dot_tone_of(status: RunStatus) -> &'static str {
    match status {
        RunStatus::Queued => "bg-muted-foreground/45",
        RunStatus::Running => "bg-info",
        RunStatus::Waiting => "bg-warning",
        RunStatus::Done => "bg-success",
        RunStatus::Failed => "bg-destructive",
    }
}

fn word_tone_of(status: RunStatus) -> &'static str {
    match status {
        RunStatus::Queued => "text-muted-foreground",
        RunStatus::Running => "text-foreground",
        RunStatus::Waiting => "text-warning-foreground",
        RunStatus::Done => "text-muted-foreground",
        RunStatus::Failed => "text-destructive-ink",
    }
}

/// Only a run that is really running breathes.
fn pulse_of(status: RunStatus) -> &'static str {
    if status == RunStatus::Running {
        return "animate-pulse";
    }
    ""
}

fn timespan_of(run: &Run) -> Timespan {
    Timespan {
        started_at: Some(run.started_at),
        ended_at: run.ended_at,
    }
}

/// A run that waits shows its request and its two answers. Any other run
/// shows the trace it kept, if it has one.
fn trace_of(run: &Run) -> Option<String> {
    if run.status == RunStatus::Waiting {
        return None;
    }
    run.note.clone()
}

fn live_run_of(runs: &[Run], id: &str) -> Option<Run> {
    let found = runs.iter().find(|run| run.id == id);
    found.cloned()
}

fn run_id_of(run: &Run) -> String {
    run.id.clone()
}

/// A run on the start screen has been going for minutes: its clock ticks
/// once a second, and only this text draws again.
#[component]
fn RunningClock(run: Signal<Run>) -> impl IntoView {
    let now = use_now(SECOND_MS, true);
    let elapsed = move || {
        let timespan = run.with(timespan_of);
        let shown = elapsed_of(timespan, now.get());
        format_duration(shown)
    };
    view! { <span class="w-14 tabular-nums">{elapsed}</span> }
}

/// How long a run has taken: nothing while it is queued, a ticking clock
/// while it runs, its whole length once it has ended.
#[component]
fn RunClock(run: Signal<Run>) -> impl IntoView {
    let status = Memo::new(move |_| run.with(|run| run.status));
    let clock = move || match status.get() {
        RunStatus::Queued => ().into_any(),
        RunStatus::Running => view! { <RunningClock run=run /> }.into_any(),
        _ => {
            let elapsed = move || {
                let timespan = run.with(timespan_of);
                let end = timespan.ended_at.or(timespan.started_at);
                let shown = elapsed_of(timespan, end.unwrap_or_default());
                format_duration(shown)
            };
            view! { <span class="tabular-nums">{elapsed}</span> }.into_any()
        }
    };
    view! { {clock} }
}

/// One run: its agent, its title and cost, its status and clock, the
/// request it waits on with its two answers, or the trace it kept.
#[component]
fn RunRow(
    run: Signal<Run>,
    #[prop(into)] is_allow_pressed: Signal<bool>,
    on_decide: Callback<(String, Decision)>,
) -> impl IntoView {
    // A run keeps its agent.
    let agent = run.with_untracked(|run| agent_of(run.agent_id));
    let status = Memo::new(move |_| run.with(|run| run.status));
    let cost = Memo::new(move |_| run.with(|run| run.cost_usd));
    let request = Memo::new(move |_| run.with(|run| run.request.clone().unwrap_or_default()));
    let trace = Memo::new(move |_| run.with(trace_of));
    let run_id = move || run.with(|run| run.id.clone());
    let title = move || run.with(|run| run.title.clone());
    let is_waiting = move || status.get() == RunStatus::Waiting;
    let has_cost = move || cost.get() > 0.0;
    let word_class = move || {
        let tone = word_tone_of(status.get());
        cn(&[
            "flex items-center gap-1.5 transition-colors duration-200",
            tone,
        ])
    };
    let dot_class = move || {
        let shown = status.get();
        cn(&[
            "size-1.5 shrink-0 rounded-full transition-colors duration-200",
            dot_tone_of(shown),
            pulse_of(shown),
        ])
    };
    let status_word = Signal::derive(move || status_word_of(status.get()).to_string());
    let allow_label = move || format!("Allow: {}", request.get());
    let deny_label = move || format!("Deny: {}", request.get());
    let allow_class = Signal::derive(move || {
        let is_pressed = is_allow_pressed.get();
        pressed_solid_of(is_pressed).to_string()
    });
    let allow = move |_: ev::MouseEvent| {
        let id = run.with_untracked(|run| run.id.clone());
        on_decide.run((id, Decision::Approved));
    };
    let deny = move |_: ev::MouseEvent| {
        let id = run.with_untracked(|run| run.id.clone());
        on_decide.run((id, Decision::Denied));
    };
    let shown_trace = move || {
        trace.get().map(|text| {
            view! {
                <p class="text-muted-foreground text-xs transition-opacity duration-300 starting:opacity-0">
                    {text}
                </p>
            }
        })
    };
    view! {
        <div data-run=run_id tabindex="-1" class="flex items-start gap-3 px-3 py-2.5 outline-none">
            <MeshTile seed=agent.name color=series_color_of(agent.series) size=MeshTileSize::Lg />
            <div class="flex min-w-0 flex-1 flex-col gap-0.5">
                <p class="flex items-baseline gap-3">
                    <span class="min-w-0 flex-1 truncate text-[13px] font-medium">{title}</span>
                    <Show when=has_cost>
                        <span class="text-muted-foreground shrink-0 text-xs tabular-nums">
                            {move || format_cost(cost.get())}
                        </span>
                    </Show>
                </p>
                <p class="text-muted-foreground flex flex-wrap items-center gap-x-2 gap-y-0.5 text-xs">
                    <span>{agent.name}</span>
                    <span class=word_class>
                        <span aria-hidden="true" class=dot_class></span>
                        <WordRoll text=status_word labels=status_words() />
                    </span>
                    <RunClock run=run />
                </p>
                <Show when=is_waiting>
                    <div class="flex flex-wrap items-center gap-2 pt-1.5">
                        <span class="text-foreground/85 min-w-0 flex-1 text-xs">
                            {move || request.get()}
                        </span>
                        <Button
                            r#type="button"
                            size=ButtonSize::Sm
                            attr:aria-label=allow_label
                            on_click=allow
                            class=allow_class
                        >
                            "Allow"
                        </Button>
                        <Button
                            r#type="button"
                            size=ButtonSize::Sm
                            variant=ButtonVariant::Outline
                            attr:aria-label=deny_label
                            on_click=deny
                        >
                            "Deny"
                        </Button>
                    </div>
                </Show>
                {shown_trace}
            </div>
        </div>
    }
}

/// One run, arriving at the top with its height or leaving at the bottom.
/// It follows the live list while its id is in it.
#[component]
fn RunItem(
    item: Run,
    runs: Signal<Vec<Run>>,
    presence: PresenceRow,
    motion: Signal<PresenceMotion>,
    is_allow_pressed: Signal<bool>,
    on_decide: Callback<(String, Decision)>,
) -> impl IntoView {
    let presence = use_row_presence(presence, motion);
    let id = StoredValue::new(item.id.clone());
    let fallback = StoredValue::new(item);
    let run = Memo::new(move |_| {
        let live = id.with_value(|id| runs.with(|runs| live_run_of(runs, id)));
        live.unwrap_or_else(|| fallback.get_value())
    });
    view! {
        <li class="overflow-hidden" style=move || presence.style() node_ref=presence.node()>
            <RunRow run=run.into() is_allow_pressed=is_allow_pressed on_decide=on_decide />
        </li>
    }
}

/// A new run arrives at the top with its height and the oldest one leaves,
/// so the list keeps its length.
#[component]
pub fn RecentRuns(
    #[prop(into)] runs: Signal<Vec<Run>>,
    #[prop(into)] pressed: Signal<Option<&'static str>>,
    on_decide: Callback<(String, Decision)>,
) -> impl IntoView {
    let title_id = use_id();
    let labelled_by = title_id.clone();
    let should_reduce_motion = use_prefers_reduced_motion();
    let motion = Signal::derive(move || row_presence_of(should_reduce_motion.get()));
    let is_allow_pressed = Signal::derive(move || pressed.get() == Some("allow"));
    let rows = use_presence_list(runs, run_id_of, PresenceMode::Sync);
    view! {
        <section aria-labelledby=labelled_by class="flex flex-col gap-2">
            <div class="flex items-center gap-2 px-1">
                <h2 id=title_id class="text-[13px] font-medium">
                    "Recent runs"
                </h2>
                <Badge variant=BadgeVariant::Secondary>"Illustrative"</Badge>
            </div>
            <ul
                data-solid="true"
                class="bg-card hairline-ring ring-border dark:bg-foreground/[0.04] flex flex-col rounded-xl shadow-[0_1px_2px_rgb(0_0_0/0.04)]"
            >
                <For each=move || rows.rows() key=|row| row.key.clone() let:row>
                    <RunItem
                        item=row.item
                        runs=runs
                        presence=row.presence
                        motion=motion
                        is_allow_pressed=is_allow_pressed
                        on_decide=on_decide
                    />
                </For>
            </ul>
        </section>
    }
}
