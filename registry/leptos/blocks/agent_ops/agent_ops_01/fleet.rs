use leptos::prelude::*;
use ndekoui_leptos::icons::{CheckIcon, ChevronDownIcon, XIcon};
use ndekoui_leptos::number_format::{Currency, NumberFormatOptions, NumberStyle};
use ndekoui_leptos::{cn, use_id};

use crate::components::core::motion_number::MotionNumber;
use crate::components::core::word_roll::WordRoll;
use crate::components::lib::agent_run::{AgentStatus, series_color_of};
use crate::components::ui::brand_tile::{BrandTile, BrandTileSize};
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::chat_motion::Fold;
use crate::components::ui::live_duration::LiveDuration;
use crate::components::ui::mesh_tile::{MeshTile, MeshTileSize};

use super::data::{AGENT_COUNT, Agent, AgentId, ModelId, main_agents, model_of, sub_agents_of};
use super::session::{AgentLive, Decision};

/// Every status, in the order the words are listed.
const STATUS_ORDER: [AgentStatus; 5] = [
    AgentStatus::Idle,
    AgentStatus::Running,
    AgentStatus::Waiting,
    AgentStatus::Failed,
    AgentStatus::Done,
];

const SMALL_COST: NumberFormatOptions = NumberFormatOptions {
    style: NumberStyle::Currency(Currency::Usd),
    minimum_fraction_digits: Some(3),
    maximum_fraction_digits: Some(3),
    ..NumberFormatOptions::new()
};

const LARGE_COST: NumberFormatOptions = NumberFormatOptions {
    style: NumberStyle::Currency(Currency::Usd),
    minimum_fraction_digits: Some(2),
    maximum_fraction_digits: Some(2),
    ..NumberFormatOptions::new()
};

const CARD: &str = "bg-card hairline-ring ring-border dark:bg-foreground/[0.03] flex flex-col rounded-xl p-1 shadow-[0_1px_2px_rgb(0_0_0/0.04)]";

const STATUS_WORD: &str = "inline-flex items-center gap-1.5 text-xs transition-colors duration-200";

const STATUS_DOT: &str = "size-2 shrink-0 rounded-full transition-colors duration-200";

const CHEVRON: &str = "transition-transform duration-200 ease-(--ease-out-strong)";

const SUB_AGENT_ROW: &str = "bg-foreground/[0.03] dark:bg-foreground/[0.05] flex items-start gap-2.5 rounded-lg px-2.5 py-2";

fn status_word_of(status: AgentStatus) -> &'static str {
    match status {
        AgentStatus::Idle => "Stopped",
        AgentStatus::Running => "Running",
        AgentStatus::Waiting => "Waiting on you",
        AgentStatus::Failed => "Failed",
        AgentStatus::Done => "Done",
    }
}

fn status_words() -> Vec<String> {
    let words = STATUS_ORDER.iter();
    let words = words.map(|status| status_word_of(*status).to_string());
    words.collect()
}

fn dot_tone_of(status: AgentStatus) -> &'static str {
    match status {
        AgentStatus::Idle => "bg-muted-foreground/45",
        AgentStatus::Running => "bg-info",
        AgentStatus::Waiting => "bg-warning",
        AgentStatus::Failed => "bg-destructive",
        AgentStatus::Done => "bg-success",
    }
}

fn word_tone_of(status: AgentStatus) -> &'static str {
    match status {
        AgentStatus::Idle => "text-muted-foreground",
        AgentStatus::Running => "text-foreground",
        AgentStatus::Waiting => "text-warning-foreground",
        AgentStatus::Failed => "text-destructive-ink",
        AgentStatus::Done => "text-muted-foreground",
    }
}

fn decision_word_of(decision: Decision) -> &'static str {
    match decision {
        Decision::Approved => "Approved by you",
        Decision::Denied => "Denied by you",
    }
}

/// Three decimals under a dollar, two above.
fn cost_format_of(usd: f64) -> NumberFormatOptions {
    if usd < 1.0 {
        return SMALL_COST;
    }
    LARGE_COST
}

fn is_live(status: AgentStatus) -> bool {
    let is_running = status == AgentStatus::Running;
    let is_waiting = status == AgentStatus::Waiting;
    is_running || is_waiting
}

fn chevron_turn_of(is_open: bool) -> &'static str {
    if is_open {
        return "rotate-180";
    }
    "rotate-0"
}

fn pressed_quiet_of(is_pressed: bool) -> &'static str {
    if is_pressed {
        return "scale-[0.94] bg-foreground/[0.07] text-foreground";
    }
    ""
}

fn sub_agents_word_of(count: usize) -> String {
    if count == 1 {
        return "1 sub-agent".to_string();
    }
    format!("{count} sub-agents")
}

fn toggle_label_of(agent: &Agent, count: usize, is_open: bool) -> String {
    let sub_agents = sub_agents_word_of(count);
    if is_open {
        return format!("Hide the {sub_agents} of {}", agent.name);
    }
    format!("Show the {sub_agents} of {}", agent.name)
}

fn live_of(agents: &[AgentLive; AGENT_COUNT], id: AgentId) -> AgentLive {
    agents[id.index()]
}

#[component]
fn StatusWord(#[prop(into)] status: Signal<AgentStatus>) -> impl IntoView {
    let word = Signal::derive(move || status_word_of(status.get()).to_string());
    let word_class = move || cn(&[STATUS_WORD, word_tone_of(status.get())]);
    let dot_class = move || cn(&[STATUS_DOT, dot_tone_of(status.get())]);

    view! {
        <span class=word_class>
            <span aria-hidden="true" class=dot_class></span>
            <WordRoll text=word labels=status_words() />
        </span>
    }
}

#[component]
fn ModelMark(model_id: ModelId) -> impl IntoView {
    let model = model_of(model_id);
    let color = series_color_of(model.series);
    let dot_style = format!("background-color:{color}");

    view! {
        <span class="text-muted-foreground flex min-w-0 items-center gap-1.5 text-xs">
            <span aria-hidden="true" style=dot_style class="size-2 shrink-0 rounded-full"></span>
            <BrandTile brand=model.brand size=BrandTileSize::Sm />
            <span class="truncate">{model.name}</span>
        </span>
    }
}

#[component]
fn DecisionTrace(decision: Decision) -> impl IntoView {
    let is_approved = decision == Decision::Approved;
    let is_denied = !is_approved;

    view! {
        <p class="text-muted-foreground flex items-center gap-1.5 text-xs transition-opacity duration-300 starting:opacity-0">
            {is_approved
                .then(|| view! { <CheckIcon class="text-success-foreground size-3.5 shrink-0" /> })}
            {is_denied.then(|| view! { <XIcon class="text-destructive-ink size-3.5 shrink-0" /> })}
            {decision_word_of(decision)}
        </p>
    }
}

#[component]
fn Figures(#[prop(into)] live: Signal<AgentLive>) -> impl IntoView {
    let cost = Signal::derive(move || live.get().cost_usd);
    let cost_format = Signal::derive(move || cost_format_of(cost.get()));
    let timespan = Signal::derive(move || live.get().timespan);
    let is_running = Signal::derive(move || is_live(live.get().status));

    view! {
        <div class="flex shrink-0 flex-col items-end w-16">
            <MotionNumber
                value=cost
                format=cost_format
                class="text-[13px] leading-5 font-medium"
            />
            <LiveDuration
                item=timespan
                is_running=is_running
                class="text-muted-foreground text-xs leading-5"
            />
        </div>
    }
}

#[component]
fn SubAgentRow(
    agent: &'static Agent,
    #[prop(into)] agents: Signal<[AgentLive; AGENT_COUNT]>,
) -> impl IntoView {
    let live = Memo::new(move |_| agents.with(|agents| live_of(agents, agent.id)));
    let status = Signal::derive(move || live.get().status);
    let task = move || live.get().task;

    view! {
        <li class=SUB_AGENT_ROW>
            <MeshTile seed=agent.name class="mt-px" />
            <div class="flex min-w-0 flex-1 flex-col">
                <p class="flex flex-wrap items-center gap-x-2">
                    <span class="text-[13px] leading-5 font-medium">{agent.name}</span>
                    <StatusWord status=status />
                </p>
                <p class="text-muted-foreground truncate text-xs leading-5">{task}</p>
            </div>
            <Figures live=live />
        </li>
    }
}

#[component]
fn FleetRow(
    agent: &'static Agent,
    #[prop(into)] agents: Signal<[AgentLive; AGENT_COUNT]>,
    #[prop(into)] is_open: Signal<bool>,
    #[prop(into)] is_toggle_pressed: Signal<bool>,
    on_toggle: Callback<AgentId>,
) -> impl IntoView {
    let panel_id = StoredValue::new(use_id());
    let live = Memo::new(move |_| agents.with(|agents| live_of(agents, agent.id)));
    let status = Signal::derive(move || live.get().status);
    let task = move || live.get().task;
    let decision = Memo::new(move |_| live.get().decision);
    let sub_agents = sub_agents_of(agent.id);
    let sub_agent_count = sub_agents.len();
    let has_sub_agents = sub_agent_count > 0;
    let toggle_label = move || toggle_label_of(agent, sub_agent_count, is_open.get());
    let aria_expanded = move || is_open.get().to_string();
    let toggle_class = move || {
        let pressed_look = pressed_quiet_of(is_toggle_pressed.get());
        cn(&["text-muted-foreground", pressed_look])
    };
    let chevron_class = move || cn(&[CHEVRON, chevron_turn_of(is_open.get())]);
    let trace = move || {
        let decision = decision.get();
        decision.map(|decision| view! { <DecisionTrace decision=decision /> })
    };
    let sub_rows = move || {
        let rows = sub_agents.iter();
        let rows = rows.copied();
        let rows = rows.map(|sub_agent| view! { <SubAgentRow agent=sub_agent agents=agents /> });
        rows.collect_view()
    };
    let sub_list_label = format!("Sub-agents of {}", agent.name);
    let toggle = has_sub_agents.then(|| {
        view! {
            <Button
                r#type="button"
                variant=ButtonVariant::Ghost
                size=ButtonSize::IconSm
                attr:aria-expanded=aria_expanded
                attr:aria-controls=panel_id.get_value()
                attr:aria-label=toggle_label
                on_click=move |_| on_toggle.run(agent.id)
                class=Signal::derive(toggle_class)
            >
                <ChevronDownIcon class=Signal::derive(chevron_class) />
            </Button>
        }
    });
    let sub_panel = has_sub_agents.then(|| {
        view! {
            <Fold open=is_open id=panel_id.get_value() class="ps-10">
                <ul aria-label=sub_list_label class="flex flex-col gap-1 pt-2">
                    {sub_rows}
                </ul>
            </Fold>
        }
    });

    view! {
        <li class="flex flex-col px-2 py-2">
            <div class="flex items-start gap-3">
                <MeshTile seed=agent.name size=MeshTileSize::Lg />
                <div class="flex min-w-0 flex-1 flex-col gap-0.5">
                    <p class="flex flex-wrap items-center gap-x-2.5">
                        <span class="text-[13px] leading-5 font-medium">{agent.name}</span>
                        <StatusWord status=status />
                    </p>
                    <p class="text-foreground/85 truncate text-xs leading-5">{task}</p>
                    {trace}
                    <div class="pt-0.5 @2xl:hidden">
                        <ModelMark model_id=agent.model />
                    </div>
                </div>
                <div class="hidden w-36 shrink-0 pt-0.5 @2xl:block">
                    <ModelMark model_id=agent.model />
                </div>
                <Figures live=live />
                <span class="flex size-7 shrink-0 items-center justify-center">
                    {toggle}
                </span>
            </div>
            {sub_panel}
        </li>
    }
}

/// Every main agent with its status, task, model, cost and time, each
/// with its sub-agents folded under it.
#[component]
pub fn Fleet(
    #[prop(into)] agents: Signal<[AgentLive; AGENT_COUNT]>,
    #[prop(into)] running_count: Signal<usize>,
    #[prop(into)] open_id: Signal<Option<AgentId>>,
    #[prop(into)] pressed: Signal<Option<&'static str>>,
    on_toggle: Callback<AgentId>,
) -> impl IntoView {
    let is_any_running = move || running_count.get() > 0;
    let running_value = Signal::derive(move || running_count.get() as f64);
    let rows = move || {
        let rows = main_agents().into_iter();
        let rows = rows.map(|agent| {
            let is_open = Signal::derive(move || open_id.get() == Some(agent.id));
            let toggle_control = format!("toggle-{}", agent.id.value());
            let is_toggle_pressed = Signal::derive(move || {
                let current = pressed.get();
                current.is_some_and(|control| control == toggle_control)
            });
            view! {
                <FleetRow
                    agent=agent
                    agents=agents
                    is_open=is_open
                    is_toggle_pressed=is_toggle_pressed
                    on_toggle=on_toggle
                />
            }
        });
        rows.collect_view()
    };

    view! {
        <section aria-label="Fleet" class=CARD>
            <header class="flex h-9 items-center gap-2 px-3">
                <h2 class="text-sm font-medium">"Fleet"</h2>
                <span class="text-muted-foreground flex items-center gap-1.5 text-xs">
                    <Show when=is_any_running>
                        <span
                            aria-hidden="true"
                            class="bg-info size-1.5 animate-pulse rounded-full"
                        ></span>
                    </Show>
                    <MotionNumber value=running_value />
                    "running"
                </span>
            </header>
            <ul class="flex flex-col">{rows}</ul>
        </section>
    }
}
