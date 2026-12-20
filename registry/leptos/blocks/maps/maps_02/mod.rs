pub mod data;
pub mod map_stage;
pub mod projection;
pub mod session;

use leptos::prelude::*;

use crate::components::core::motion_number::MotionNumber;
use crate::components::hooks::use_agent_run::use_document_visible;
use crate::components::hooks::use_session::{SessionConfig, use_session};
use crate::components::lib::agent_run::series_color_of;
use crate::components::lib::demonstration::spoken_unless;
use crate::components::ui::badge::{Badge, BadgeVariant};
use crate::components::ui::live_region::LiveRegion;
use crate::components::ui::mesh_tile::{MeshTile, MeshTileSize};
use crate::components::ui::replay_button::ReplayButton;

use self::data::{AGENT_IDS, AgentId, MAP_TITLE, REGIONS, RegionId, agent_of};
use self::map_stage::MapStage;
use self::session::{
    LOOP_AFTER_MS, MapAction, MapState, initial, reducer, resting, script, total_runs_of,
};

fn live_word_of(count: i32) -> &'static str {
    if count == 1 {
        return "run live";
    }
    "runs live"
}

fn regions_word_of(count: usize) -> String {
    if count == 1 {
        return "1 region".to_string();
    }
    format!("{count} regions")
}

fn message_of(state: &MapState, is_autoplaying: bool) -> String {
    let spoken = spoken_unless(is_autoplaying, &state.notice);
    spoken.to_string()
}

#[component]
fn AgentEntry(agent_id: AgentId) -> impl IntoView {
    let agent = agent_of(agent_id);
    let color = series_color_of(agent.series);
    view! {
        <span class="flex items-center gap-1.5">
            <MeshTile seed=agent.name color=color size=MeshTileSize::Sm />
            {agent.name}
        </span>
    }
}

/// What the marks of the map mean: a light takes the colour of the agent
/// whose run it carries.
#[component]
fn Legend() -> impl IntoView {
    let entries = AGENT_IDS
        .iter()
        .map(|id| view! { <AgentEntry agent_id=*id /> })
        .collect_view();
    view! {
        <ul
            aria-label="Legend"
            class="text-muted-foreground flex flex-wrap items-center gap-x-5 gap-y-2 text-xs"
        >
            <li class="flex items-center gap-1.5">
                <span
                    aria-hidden="true"
                    class="bg-primary ring-card size-2.5 rounded-full ring-2"
                ></span>
                "Region, larger with more runs"
            </li>
            <li class="flex items-center gap-1.5">
                <span aria-hidden="true" class="bg-foreground/30 h-px w-4 rounded-full"></span>
                "Route"
            </li>
            <li class="flex flex-wrap items-center gap-x-3 gap-y-1">
                <span>"Run handed off by"</span>
                {entries}
            </li>
        </ul>
    }
}

/// A dotted world map of six regions joined by routes: each run handed off
/// travels its route as a light in the colour of its agent and lands with a
/// ring while the count rolls, and every region is a button whose bubble
/// says how many runs it holds now.
#[component]
pub fn Maps02() -> impl IntoView {
    let session = use_session::<leptos::html::Div, _, _>(SessionConfig::new(
        reducer,
        initial(),
        resting(),
        script(),
        LOOP_AFTER_MS,
    ));
    let is_in_view = session.is_in_view;
    let is_autoplaying = session.is_autoplaying;
    let state = session.state;
    let act = session.act;
    let is_finished = session.is_finished;
    let is_visible = use_document_visible();
    let is_on_screen = Signal::derive(move || is_in_view.get() && is_visible.get());
    let total = Signal::derive(move || state.with(total_runs_of));
    let total_value = Signal::derive(move || f64::from(total.get()));
    let live_word = move || live_word_of(total.get());
    let can_replay = Signal::derive(move || is_finished.get() && !is_autoplaying.get());
    let message = Signal::derive(move || {
        let autoplaying = is_autoplaying.get();
        state.with(|state| message_of(state, autoplaying))
    });
    let regions_word = regions_word_of(REGIONS.len());
    let lead = format!("Runs handed off between {regions_word}");
    let runs = Signal::derive(move || state.with(|state| state.runs));
    let flights = Signal::derive(move || state.with(|state| state.flights.clone()));
    let landings = Signal::derive(move || state.with(|state| state.landings));
    let selected_id = Signal::derive(move || state.with(|state| state.selected_id));
    let toggle = Callback::new(move |id: RegionId| act.run(MapAction::Toggled { id }));
    let clear = Callback::new(move |_: ()| act.run(MapAction::Cleared));
    view! {
        <div
            node_ref=session.node_ref
            class="bg-background text-foreground @container min-h-dvh w-full"
        >
            <div class="mx-auto flex max-w-5xl flex-col gap-4 p-4 @3xl:gap-5 @3xl:p-8">
                <header class="flex flex-wrap items-end gap-x-4 gap-y-3">
                    <div class="flex min-w-0 flex-1 flex-col gap-0.5">
                        <h1 class="text-lg font-semibold text-balance">{MAP_TITLE}</h1>
                        <p
                            class="text-muted-foreground flex flex-wrap items-center gap-x-2 gap-y-1 text-xs"
                        >
                            {lead}
                            <Badge variant=BadgeVariant::Secondary>"Illustrative"</Badge>
                        </p>
                    </div>
                    <ReplayButton
                        is_shown=can_replay
                        on_replay=session.restart
                        label="Replay the map"
                    />
                    <p class="flex items-baseline gap-1.5">
                        <MotionNumber value=total_value class="text-2xl leading-8 font-semibold" />
                        <span class="text-muted-foreground text-xs">{live_word}</span>
                    </p>
                </header>
                <div class="bg-foreground/[0.03] rounded-xl p-3 @2xl:p-6">
                    <MapStage
                        runs=runs
                        flights=flights
                        landings=landings
                        selected_id=selected_id
                        pressed=session.pressed
                        is_active=is_on_screen
                        on_toggle=toggle
                        on_clear=clear
                    />
                </div>
                <Legend />
            </div>
            <LiveRegion message=message />
        </div>
    }
}
