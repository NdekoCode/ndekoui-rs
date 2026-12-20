use leptos::prelude::*;
use ndekoui_leptos::cn;

use crate::components::hooks::use_agent_run::use_now;
use crate::components::lib::agent_run::{
    CallStatus, RunSnapshot, Timespan, ToolCall, elapsed_of, format_duration, series_color_of,
};
use crate::components::lib::hatch::hatch_of;
use crate::components::lib::words::count_of;
use crate::components::ui::live_duration::LiveDuration;
use crate::components::ui::mesh_tile::MeshTileSize;

use super::agent_parts::AgentTile;
use super::data::{AGENT_ORDER, AgentId, WINDOW_MS, tool_meta_of};
use super::model::{agent_copy_of, calls_of_agent, is_run_live, run_now_of};
use super::panel::Panel;

const THIRD_MS: f64 = WINDOW_MS / 3.0;

const TICKS: [f64; 3] = [0.0, THIRD_MS, THIRD_MS * 2.0];

/// A call too short to see still shows: its bar is never thinner than this
/// share of the window.
const MIN_SHARE: f64 = 0.012;

const CLOCK_MS: u64 = 250;

/// How strong the hatch of a call that waits on a person is.
const WAIT_HATCH: f64 = 70.0;

const LABEL_WIDTH: &str = "w-36 @2xl:w-44";

const CALL_BAR: &str = "absolute top-1.5 h-4 origin-left rounded-[3px] transition-transform duration-[250ms] ease-linear";

const SPAN_BAR: &str = "absolute top-2.5 h-2 origin-left rounded-[3px] transition-transform duration-[250ms] ease-linear";

const PLAYHEAD: &str =
    "bg-primary absolute inset-y-0 left-0 w-px transition-transform duration-[250ms] ease-linear";

const CALL_ROW: &str = "flex h-7 items-center transition-opacity duration-300 starting:opacity-0";

const BANDS: &str =
    "pointer-events-none absolute top-6 right-0 bottom-0 flex [direction:ltr] left-36 @2xl:left-44";

const PLAYHEAD_FRAME: &str = "[container-type:inline-size] pointer-events-none absolute top-6 right-0 bottom-0 [direction:ltr] left-36 @2xl:left-44";

fn is_live_call(call: &ToolCall) -> bool {
    let is_running = call.status == CallStatus::Running;
    let is_waiting = call.status == CallStatus::Waiting;
    is_running || is_waiting
}

fn start_of(run: &RunSnapshot) -> f64 {
    run.started_at.unwrap_or(0.0)
}

/// Where a bar starts, as a share of the window.
fn start_share_of(run: &RunSnapshot, at: f64) -> f64 {
    let since = at - start_of(run);
    let since_start = since.max(0.0);
    let share = since_start / WINDOW_MS;
    share.min(1.0)
}

/// How much of the room left to its right a bar fills.
fn ratio_of(start_share: f64, length_ms: f64) -> f64 {
    let max_share = 1.0 - start_share;
    if max_share <= 0.0 {
        return 0.0;
    }
    let share = length_ms / WINDOW_MS;
    let wanted = share.max(MIN_SHARE);
    let ratio = wanted / max_share;
    ratio.min(1.0)
}

fn geometry_of(start_share: f64, ratio: f64) -> String {
    let left = start_share * 100.0;
    let max_share = 1.0 - start_share;
    let width = max_share * 100.0;
    format!("left:{left}%;width:{width}%;transform:scaleX({ratio})")
}

fn paint_of(color: &str, is_waiting: bool) -> String {
    if is_waiting {
        let hatch = hatch_of(color, WAIT_HATCH);
        return format!("background-color:transparent;background-image:{hatch}");
    }
    format!("background-color:{color}")
}

fn call_end_of(call: &ToolCall, call_start: f64, run_now: f64) -> f64 {
    if is_live_call(call) {
        return run_now;
    }
    call.ended_at.unwrap_or(call_start)
}

fn call_bar_style_of(run: &RunSnapshot, call: &ToolCall, run_now: f64, color: &str) -> String {
    let call_start = call.started_at.unwrap_or_else(|| start_of(run));
    let start_share = start_share_of(run, call_start);
    let end_at = call_end_of(call, call_start, run_now);
    let bar_start = call.started_at.unwrap_or(0.0);
    let ratio = ratio_of(start_share, end_at - bar_start);
    let geometry = geometry_of(start_share, ratio);
    let is_waiting = call.status == CallStatus::Waiting;
    let paint = paint_of(color, is_waiting);
    format!("{geometry};{paint}")
}

fn bar_class_of(status: CallStatus) -> String {
    let is_failed = status == CallStatus::Failed;
    if is_failed {
        return cn(&[CALL_BAR, "opacity-40"]);
    }
    CALL_BAR.to_string()
}

/// One bar from the first call of an agent to the end of its last.
fn span_bar_style_of(run: &RunSnapshot, calls: &[&ToolCall], run_now: f64, color: &str) -> String {
    let starts = calls
        .iter()
        .map(|call| call.started_at.unwrap_or_else(|| start_of(run)));
    let first = starts.fold(f64::INFINITY, f64::min);
    let ends = calls.iter().map(|call| call_end_of(call, first, run_now));
    let last = ends.fold(f64::NEG_INFINITY, f64::max);
    let start_share = start_share_of(run, first);
    let ratio = ratio_of(start_share, last - first);
    let geometry = geometry_of(start_share, ratio);
    format!("{geometry};background-color:color-mix(in oklab, {color} 22%, transparent)")
}

fn playhead_style_of(run: &RunSnapshot, now: f64) -> String {
    let Some(started_at) = run.started_at else {
        return String::new();
    };
    let run_now = run_now_of(run, now);
    let end = run.ended_at.unwrap_or(run_now);
    let since = end - started_at;
    let elapsed = since.max(0.0);
    let share = elapsed / WINDOW_MS;
    let capped = share.min(1.0);
    let offset = capped * 100.0;
    format!("transform:translateX({offset}cqw)")
}

fn tick_label_of(index: usize, tick: f64) -> String {
    if index == 0 {
        return "0s".to_string();
    }
    let seconds = tick / 1000.0;
    format!("{seconds}s")
}

fn tick_style_of(tick: f64) -> String {
    let left = tick * 100.0 / WINDOW_MS;
    format!("left:{left}%")
}

fn band_tone_of(index: usize) -> &'static str {
    if index.is_multiple_of(2) {
        return "bg-foreground/[0.03]";
    }
    ""
}

fn dim_of(is_dimmed: bool) -> &'static str {
    if is_dimmed {
        return "opacity-40";
    }
    ""
}

fn is_dimmed_by(focus: Option<&str>, id: &str) -> bool {
    let Some(focus) = focus else {
        return false;
    };
    focus != id
}

fn done_text_of(timespan: Timespan) -> String {
    let ended_at = timespan.ended_at.unwrap_or(0.0);
    let elapsed = elapsed_of(timespan, ended_at);
    format_duration(elapsed)
}

fn call_copy_of(run: &RunSnapshot, id: &str) -> ToolCall {
    let call = run.calls.iter().find(|call| call.id == id);
    call.cloned().unwrap_or_default()
}

fn call_ids_of_agent(run: &RunSnapshot, id: AgentId) -> Vec<String> {
    let calls = calls_of_agent(run, id.value());
    let ids = calls.iter().map(|call| call.id.clone());
    ids.collect()
}

fn has_live_call_of(run: &RunSnapshot, id: AgentId) -> bool {
    let calls = calls_of_agent(run, id.value());
    calls.iter().any(|call| is_live_call(call))
}

fn span_text_of(run: &RunSnapshot, id: AgentId, now: f64, color: &str) -> String {
    let calls = calls_of_agent(run, id.value());
    let run_now = run_now_of(run, now);
    span_bar_style_of(run, &calls, run_now, color)
}

fn call_clock_of(status: CallStatus, timespan: Signal<Timespan>) -> AnyView {
    if status == CallStatus::Running {
        return view! { <LiveDuration item=timespan is_running=true class="w-10 text-end" /> }
            .into_any();
    }
    if status == CallStatus::Done {
        let text = move || done_text_of(timespan.get());
        return view! { <span class="w-10 text-end tabular-nums">{text}</span> }.into_any();
    }
    view! { <span class="w-10"></span> }.into_any()
}

/// The only leaf that ticks: a bar of a live call grows with the clock, and
/// a finished one holds its width.
#[component]
fn CallBar(call: Memo<ToolCall>, run: Signal<RunSnapshot>, color: &'static str) -> impl IntoView {
    let is_live = Memo::new(move |_| call.with(is_live_call));
    let now = use_now(CLOCK_MS, is_live);
    let style = move || {
        let run_now = run.with(|run| run_now_of(run, now.get()));
        run.with(|run| call.with(|call| call_bar_style_of(run, call, run_now, color)))
    };
    let status = Memo::new(move |_| call.with(|call| call.status));
    let class = move || bar_class_of(status.get());
    view! { <span style=style class=class></span> }
}

#[component]
fn SpanBar(run: Signal<RunSnapshot>, id: AgentId, color: &'static str) -> impl IntoView {
    let has_live_call = Memo::new(move |_| run.with(|run| has_live_call_of(run, id)));
    let now = use_now(CLOCK_MS, has_live_call);
    let style = move || run.with(|run| span_text_of(run, id, now.get(), color));
    view! { <span style=style class=SPAN_BAR></span> }
}

#[component]
fn CallRow(run: Signal<RunSnapshot>, id: String, color: &'static str) -> impl IntoView {
    let call = Memo::new(move |_| run.with(|run| call_copy_of(run, &id)));
    let status = Memo::new(move |_| call.with(|call| call.status));
    let timespan = Signal::derive(move || call.with(ToolCall::timespan));
    let label = move || call.with(|call| call.label.clone());
    let tool_name = move || call.with(|call| tool_meta_of(&call.tool).name);
    let clock = move || call_clock_of(status.get(), timespan);
    let label_class = cn(&[
        "text-muted-foreground flex shrink-0 items-center gap-2 ps-6 pe-2 text-xs",
        LABEL_WIDTH,
    ]);

    view! {
        <li class=CALL_ROW>
            <span class=label_class>
                <span class="min-w-0 flex-1 truncate">
                    {label}
                    <span class="sr-only">", "{tool_name}</span>
                </span>
                {clock}
            </span>
            <span class="relative h-7 min-w-0 flex-1">
                <CallBar call=call run=run color=color />
            </span>
        </li>
    }
}

#[component]
fn AgentRows(
    run: Signal<RunSnapshot>,
    focus_agent_id: Signal<Option<String>>,
    id: AgentId,
) -> impl IntoView {
    let agent = Memo::new(move |_| run.with(|run| agent_copy_of(run, id)));
    let name = Memo::new(move |_| agent.with(|agent| agent.name.clone()));
    let series = Memo::new(move |_| agent.with(|agent| agent.series));
    let color = series_color_of(series.get_untracked());
    let call_ids = Memo::new(move |_| run.with(|run| call_ids_of_agent(run, id)));
    let has_calls = move || call_ids.with(|ids| !ids.is_empty());
    let class = move || {
        let is_dimmed = focus_agent_id.with(|focus| is_dimmed_by(focus.as_deref(), id.value()));
        cn(&[
            "flex flex-col transition-opacity duration-200",
            dim_of(is_dimmed),
        ])
    };
    let head_class = cn(&["flex shrink-0 items-center gap-2 pe-2", LABEL_WIDTH]);

    view! {
        <Show when=has_calls>
            <li class=class>
                <div class="flex h-7 items-center">
                    <span class=head_class.clone()>
                        <AgentTile name=name series=series size=MeshTileSize::Sm />
                        <span class="min-w-0 truncate text-[13px] font-medium">
                            {move || name.get()}
                        </span>
                    </span>
                    <span class="relative h-7 min-w-0 flex-1">
                        <SpanBar run=run id=id color=color />
                    </span>
                </div>
                <ul class="flex flex-col">
                    <For each=move || call_ids.get() key=|id| id.clone() let:call_id>
                        <CallRow run=run id=call_id color=color />
                    </For>
                </ul>
            </li>
        </Show>
    }
}

#[component]
fn Playhead(run: Signal<RunSnapshot>) -> impl IntoView {
    let is_live = Signal::derive(move || run.with(is_run_live));
    let now = use_now(CLOCK_MS, is_live);
    let has_started = move || run.with(|run| run.started_at.is_some());
    let style = move || run.with(|run| playhead_style_of(run, now.get()));
    view! {
        <Show when=has_started>
            <span aria-hidden="true" style=style class=PLAYHEAD></span>
        </Show>
    }
}

fn tick_of(index: usize, tick: f64) -> AnyView {
    let style = tick_style_of(tick);
    let label = tick_label_of(index, tick);
    view! {
        <span style=style class="text-muted-foreground absolute bottom-0.5 text-xs tabular-nums">
            {label}
        </span>
    }
    .into_any()
}

fn band_of(index: usize) -> AnyView {
    let class = cn(&["h-full flex-1", band_tone_of(index)]);
    view! { <span class=class></span> }.into_any()
}

fn agent_rows_of(
    run: Signal<RunSnapshot>,
    focus_agent_id: Signal<Option<String>>,
    id: AgentId,
) -> AnyView {
    view! { <AgentRows run=run focus_agent_id=focus_agent_id id=id /> }.into_any()
}

/// Every call on one time axis, grouped by agent, with a playhead at the
/// time the run has reached.
#[component]
pub fn Waterfall(
    #[prop(into)] run: Signal<RunSnapshot>,
    #[prop(into)] focus_agent_id: Signal<Option<String>>,
    class: &'static str,
) -> impl IntoView {
    let meta_text = move || run.with(|run| count_of(run.calls.len(), "call", None));
    let meta = move || {
        view! { <span class="text-muted-foreground text-xs tabular-nums">{meta_text}</span> }
    };
    let is_empty = move || run.with(|run| run.calls.is_empty());
    let end_seconds = WINDOW_MS / 1000.0;
    let end_label = format!("{end_seconds}s");
    let label_class = cn(&["shrink-0", LABEL_WIDTH]);
    let ticks = TICKS.iter().enumerate();
    let tick_views: Vec<AnyView> = ticks.map(|(index, tick)| tick_of(index, *tick)).collect();
    let band_indexes = 0..TICKS.len();
    let bands: Vec<AnyView> = band_indexes.map(band_of).collect();
    let ids = AGENT_ORDER.iter();
    let rows: Vec<AnyView> = ids
        .map(|id| agent_rows_of(run, focus_agent_id, *id))
        .collect();

    view! {
        <Panel panel="waterfall" title="Trace" class=class meta=meta>
            <div class="relative -mx-1 overflow-x-auto px-1 pb-1">
                <div class="relative min-w-[32rem]">
                    <div class="flex h-6 items-end">
                        <span class=label_class></span>
                        <div class="relative h-full min-w-0 flex-1 [direction:ltr]">
                            {tick_views}
                            <span class="text-muted-foreground absolute right-0 bottom-0.5 text-xs tabular-nums">
                                {end_label}
                            </span>
                        </div>
                    </div>
                    <div aria-hidden="true" class=BANDS>
                        {bands}
                    </div>
                    <div class=PLAYHEAD_FRAME>
                        <Playhead run=run />
                    </div>
                    <ul aria-label="Calls by agent" class="relative flex flex-col">
                        {rows}
                    </ul>
                    <Show when=is_empty>
                        <p class="text-muted-foreground relative py-6 text-center text-xs">
                            "No call yet. Each call shows here as a bar on the time axis."
                        </p>
                    </Show>
                </div>
            </div>
        </Panel>
    }
}
