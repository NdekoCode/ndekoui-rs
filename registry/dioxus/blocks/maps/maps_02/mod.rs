pub mod data;
pub mod map_stage;
pub mod projection;
pub mod session;

use dioxus::prelude::*;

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
use self::session::{LOOP_AFTER_MS, MapAction, initial, reducer, resting, script, total_runs_of};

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

#[component]
fn AgentEntry(agent_id: AgentId) -> Element {
    let agent = agent_of(agent_id);
    let color = series_color_of(agent.series);
    rsx! {
        span { class: "flex items-center gap-1.5",
            MeshTile { seed: agent.name, color, size: MeshTileSize::Sm }
            "{agent.name}"
        }
    }
}

/// What the marks of the map mean: a light takes the colour of the agent
/// whose run it carries.
#[component]
fn Legend() -> Element {
    rsx! {
        ul {
            aria_label: "Legend",
            class: "text-muted-foreground flex flex-wrap items-center gap-x-5 gap-y-2 text-xs",
            li { class: "flex items-center gap-1.5",
                span {
                    "aria-hidden": "true",
                    class: "bg-primary ring-card size-2.5 rounded-full ring-2",
                }
                "Region, larger with more runs"
            }
            li { class: "flex items-center gap-1.5",
                span {
                    "aria-hidden": "true",
                    class: "bg-foreground/30 h-px w-4 rounded-full",
                }
                "Route"
            }
            li { class: "flex flex-wrap items-center gap-x-3 gap-y-1",
                span { "Run handed off by" }
                for agent_id in AGENT_IDS {
                    AgentEntry { key: "{agent_id:?}", agent_id }
                }
            }
        }
    }
}

/// A dotted world map of six regions joined by routes: each run handed off
/// travels its route as a light in the colour of its agent and lands with a
/// ring while the count rolls, and every region is a button whose bubble
/// says how many runs it holds now.
#[component]
pub fn Maps02() -> Element {
    let session = use_session(SessionConfig::new(
        reducer,
        initial(),
        resting(),
        script(),
        LOOP_AFTER_MS,
    ));
    let is_visible = use_document_visible();
    let is_in_view = session.is_in_view();
    let is_on_screen = is_in_view && is_visible();
    let is_autoplaying = session.is_autoplaying();
    let state = session.state();
    let total = total_runs_of(&state);
    let can_replay = session.is_finished() && !is_autoplaying;
    let message = spoken_unless(is_autoplaying, &state.notice).to_string();
    let regions_word = regions_word_of(REGIONS.len());
    let live_word = live_word_of(total);
    let total_value = f64::from(total);
    rsx! {
        div {
            "data-ndekoui-autoplay": session.mark(),
            onmounted: move |event| session.on_mounted(event),
            class: "bg-background text-foreground @container min-h-dvh w-full",
            div { class: "mx-auto flex max-w-5xl flex-col gap-4 p-4 @3xl:gap-5 @3xl:p-8",
                header { class: "flex flex-wrap items-end gap-x-4 gap-y-3",
                    div { class: "flex min-w-0 flex-1 flex-col gap-0.5",
                        h1 { class: "text-lg font-semibold text-balance", "{MAP_TITLE}" }
                        p { class: "text-muted-foreground flex flex-wrap items-center gap-x-2 gap-y-1 text-xs",
                            "Runs handed off between {regions_word}"
                            Badge { variant: BadgeVariant::Secondary, "Illustrative" }
                        }
                    }
                    ReplayButton {
                        is_shown: can_replay,
                        on_replay: move |_| session.restart(),
                        label: "Replay the map",
                    }
                    p { class: "flex items-baseline gap-1.5",
                        MotionNumber {
                            value: total_value,
                            class: "text-2xl leading-8 font-semibold",
                        }
                        span { class: "text-muted-foreground text-xs", "{live_word}" }
                    }
                }
                div { class: "bg-foreground/[0.03] rounded-xl p-3 @2xl:p-6",
                    MapStage {
                        runs: state.runs,
                        flights: state.flights.clone(),
                        landings: state.landings,
                        selected_id: state.selected_id,
                        pressed: session.pressed(),
                        is_active: is_on_screen,
                        on_toggle: move |id: RegionId| session.act(MapAction::Toggled { id }),
                        on_clear: move |_| session.act(MapAction::Cleared),
                    }
                }
                Legend {}
            }
            LiveRegion { message: "{message}" }
        }
    }
}
