use leptos::ev::MouseEvent;
use leptos::prelude::*;
use ndekoui_leptos::cn;

use crate::components::core::word_roll::WordRoll;
use crate::components::lib::agent_run::{
    AgentStatus, RunAgent, RunSnapshot, Timespan, elapsed_of, format_duration,
};
use crate::components::lib::demonstration::pressed_quiet_of;
use crate::components::lib::words::count_of;
use crate::components::ui::live_duration::LiveDuration;

use super::agent_parts::{
    AgentTile, CostFigure, StatusDot, agent_status_word_of, agent_status_words,
};
use super::data::{AGENT_ORDER, AgentId};
use super::model::agent_copy_of;
use super::panel::Panel;

/// A page lets this many dots pulse at once. Past it, a running agent is
/// told by its colour and its word.
const MAX_PULSING: usize = 3;

const ROW: &str = "focus-visible:ring-ring/25 flex w-full cursor-pointer items-center gap-3 rounded-lg px-2 py-2 text-start transition-[background-color,opacity,scale] duration-150 outline-none focus-visible:ring-[3px]";

const NOT_STARTED: &str = "Not started";

fn is_running(agent: &&RunAgent) -> bool {
    agent.status == AgentStatus::Running
}

fn is_pulsing_in(run: &RunSnapshot, id: &str) -> bool {
    let running = run.agents.iter().filter(is_running);
    let mut pulsing = running.take(MAX_PULSING);
    pulsing.any(|agent| agent.id == id)
}

fn working_count_of(run: &RunSnapshot) -> usize {
    let working = run.agents.iter().filter(is_running);
    working.count()
}

fn row_tone_of(is_picked: bool) -> &'static str {
    if is_picked {
        return "bg-foreground/[0.07]";
    }
    "hover:bg-foreground/[0.04]"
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

fn task_of(agent: &RunAgent) -> String {
    let task = agent.task.as_deref();
    task.unwrap_or(NOT_STARTED).to_string()
}

fn done_text_of(timespan: Timespan) -> String {
    let ended_at = timespan.ended_at.unwrap_or(0.0);
    let elapsed = elapsed_of(timespan, ended_at);
    format_duration(elapsed)
}

fn agent_clock_of(status: AgentStatus, timespan: Signal<Timespan>) -> AnyView {
    if status == AgentStatus::Running {
        return view! { <LiveDuration item=timespan is_running=true class="w-10 text-end" /> }
            .into_any();
    }
    if status == AgentStatus::Done {
        let text = move || done_text_of(timespan.get());
        return view! { <span class="w-10 text-end tabular-nums">{text}</span> }.into_any();
    }
    view! { <span class="w-10"></span> }.into_any()
}

fn meta_text_of(run: &RunSnapshot) -> String {
    let agents = count_of(run.agents.len(), "agent", None);
    let working = working_count_of(run);
    format!("{agents}, {working} at work")
}

#[component]
fn FleetRow(
    run: Signal<RunSnapshot>,
    focus_agent_id: Signal<Option<String>>,
    pressed: Signal<Option<&'static str>>,
    on_pick: Callback<String>,
    id: AgentId,
) -> impl IntoView {
    let press_name = format!("fleet-{}", id.value());
    let agent = Memo::new(move |_| run.with(|run| agent_copy_of(run, id)));
    let name = Memo::new(move |_| agent.with(|agent| agent.name.clone()));
    let series = Memo::new(move |_| agent.with(|agent| agent.series));
    let status = Memo::new(move |_| agent.with(|agent| agent.status));
    let task = Memo::new(move |_| agent.with(task_of));
    let timespan = Signal::derive(move || agent.with(RunAgent::timespan));
    let cost = Signal::derive(move || agent.with(|agent| agent.cost_usd.unwrap_or(0.0)));
    let role = move || agent.with(|agent| agent.role.clone());
    let word = Signal::derive(move || agent_status_word_of(status.get()).to_string());
    let is_pulsing = Signal::derive(move || run.with(|run| is_pulsing_in(run, id.value())));
    let is_picked = move || focus_agent_id.with(|focus| focus.as_deref() == Some(id.value()));
    let aria_pressed = move || is_picked().to_string();
    let class = move || {
        let is_dimmed = focus_agent_id.with(|focus| is_dimmed_by(focus.as_deref(), id.value()));
        let is_pressed = pressed.get() == Some(press_name.as_str());
        let tone = row_tone_of(is_picked());
        cn(&[ROW, tone, dim_of(is_dimmed), pressed_quiet_of(is_pressed)])
    };
    let clock = move || agent_clock_of(status.get(), timespan);
    let pick = move |_: MouseEvent| on_pick.run(id.value().to_string());
    // Keyed by the task in React: a new task fades in.
    let task_line = move || {
        let text = task.get();
        view! {
            <span class="text-muted-foreground truncate text-xs transition-opacity duration-300 starting:opacity-0">
                {text}
            </span>
        }
    };

    view! {
        <li>
            <button type="button" aria-pressed=aria_pressed on:click=pick class=class>
                <AgentTile name=name series=series />
                <span class="flex min-w-0 flex-1 flex-col leading-tight">
                    <span class="flex min-w-0 items-baseline gap-1.5 text-[13px]">
                        <span class="truncate font-medium">{move || name.get()}</span>
                        <span class="text-muted-foreground hidden truncate text-xs @md:inline">
                            {role}
                        </span>
                    </span>
                    {task_line}
                </span>
                <span class="flex shrink-0 flex-col items-end gap-0.5 text-xs">
                    <span class="flex items-center gap-1.5">
                        <StatusDot status=status is_pulsing=is_pulsing />
                        <WordRoll text=word labels=agent_status_words() />
                    </span>
                    <span class="text-muted-foreground flex items-center gap-1.5 tabular-nums">
                        {clock}
                        <CostFigure usd=cost />
                    </span>
                </span>
            </button>
        </li>
    }
}

fn fleet_row_of(
    run: Signal<RunSnapshot>,
    focus_agent_id: Signal<Option<String>>,
    pressed: Signal<Option<&'static str>>,
    on_pick: Callback<String>,
    id: AgentId,
) -> AnyView {
    view! {
        <FleetRow
            run=run
            focus_agent_id=focus_agent_id
            pressed=pressed
            on_pick=on_pick
            id=id
        />
    }
    .into_any()
}

/// The agents of the run, what each does now, its time and its spend.
/// Picking one makes the monitor follow it.
#[component]
pub fn Fleet(
    #[prop(into)] run: Signal<RunSnapshot>,
    #[prop(into)] focus_agent_id: Signal<Option<String>>,
    #[prop(into)] pressed: Signal<Option<&'static str>>,
    on_focus_agent: Callback<String>,
    class: &'static str,
) -> impl IntoView {
    let meta_text = move || run.with(meta_text_of);
    let meta = move || {
        view! { <span class="text-muted-foreground text-xs tabular-nums">{meta_text}</span> }
    };
    let panel_class = cn(&["@container", class]);
    let ids = AGENT_ORDER.iter();
    let rows: Vec<AnyView> = ids
        .map(|id| fleet_row_of(run, focus_agent_id, pressed, on_focus_agent, *id))
        .collect();

    view! {
        <Panel panel="fleet" title="Fleet" class=panel_class meta=meta>
            <ul aria-label="Agents of this run" class="-mx-2 flex flex-col">
                {rows}
            </ul>
        </Panel>
    }
}
