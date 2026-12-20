pub mod data;
pub mod geo;
pub mod globe_stage;
pub mod region_list;
pub mod session;

use dioxus::prelude::*;
use ndekoui_dioxus::icons::ArrowRightIcon;

use crate::components::hooks::use_agent_run::use_document_visible;
use crate::components::hooks::use_session::{SessionConfig, use_session};
use crate::components::lib::agent_run::series_color_of;
use crate::components::lib::demonstration::spoken_unless;
use crate::components::ui::badge::{Badge, BadgeVariant};
use crate::components::ui::chat_motion::Swap;
use crate::components::ui::live_region::LiveRegion;
use crate::components::ui::mesh_tile::{MeshTile, MeshTileSize};
use crate::components::ui::replay_button::ReplayButton;

use self::data::{ACTIVITY_TITLE, RegionId, agent_of, region_of};
use self::globe_stage::GlobeStage;
use self::region_list::RegionList;
use self::session::{
    ActivityAction, Handoff, LOOP_AFTER_MS, facing_line_of, handoff_line_of, initial, reducer,
    resting, script, total_runs_of,
};

fn is_arrow_key(key: &Key) -> bool {
    matches!(
        key,
        Key::ArrowLeft | Key::ArrowRight | Key::ArrowUp | Key::ArrowDown
    )
}

/// A person who turns the globe by hand keeps it where they leave it,
/// until a region is picked again.
fn let_go(mut released_id: Signal<Option<RegionId>>, selected_id: RegionId) {
    released_id.set(Some(selected_id));
}

/// The latest hand-off, under the globe, so the arc says what it is. It
/// stays on one line.
#[component]
fn HandoffLine(handoff: Handoff) -> Element {
    let agent = agent_of(handoff.agent_id);
    let color = series_color_of(agent.series);
    let line = handoff_line_of(&handoff);
    let from = region_of(handoff.from).name;
    let to = region_of(handoff.to).name;
    rsx! {
        p { class: "text-muted-foreground flex h-5 items-center justify-center text-xs whitespace-nowrap",
            span { class: "sr-only", "{line}" }
            Swap { swap_key: line.clone(),
                span { "aria-hidden": "true", class: "flex items-center",
                    MeshTile {
                        seed: agent.name,
                        color,
                        size: MeshTileSize::Sm,
                        class: "me-1.5",
                    }
                    span { class: "text-foreground me-1.5 font-medium", "{agent.name}" }
                    "{from}"
                    ArrowRightIcon { class: "mx-1 size-3" }
                    "{to}"
                }
            }
        }
    }
}

/// A globe of agent activity by region: a hand-off turns the globe to its
/// route and draws its arc, picking a region turns the globe to it, and
/// each region's runs, tokens and spend roll as runs come and go.
#[component]
pub fn Maps01() -> Element {
    let session = use_session(SessionConfig::new(
        reducer,
        initial(),
        resting(),
        script(),
        LOOP_AFTER_MS,
    ));
    let is_visible = use_document_visible();
    let mut released_id = use_signal(|| None::<RegionId>);
    let is_in_view = session.is_in_view();
    let is_on_screen = is_in_view && is_visible();
    let is_autoplaying = session.is_autoplaying();
    let state = session.state();
    let selected_id = state.selected_id;
    let is_held = released_id() != Some(selected_id);
    let total = total_runs_of(&state);
    let can_replay = session.is_finished() && !is_autoplaying;
    let message = spoken_unless(is_autoplaying, &state.notice).to_string();
    let facing_line = facing_line_of(&state.facing);
    let globe_label = format!("Globe of agent activity, {facing_line}");
    let pick = move |id: RegionId| {
        released_id.set(None);
        session.act(ActivityAction::Selected { id });
    };
    let let_go_on_arrows = move |event: KeyboardEvent| {
        let key = event.key();
        if is_arrow_key(&key) {
            let_go(released_id, selected_id);
        }
    };
    let replay = move |_: ()| {
        released_id.set(None);
        session.restart();
    };
    rsx! {
        div {
            "data-ndekoui-autoplay": session.mark(),
            onmounted: move |event| session.on_mounted(event),
            class: "bg-background text-foreground @container min-h-dvh w-full",
            div { class: "mx-auto flex max-w-5xl flex-col gap-5 p-4 @3xl:gap-6 @3xl:p-8",
                header { class: "flex flex-wrap items-center gap-x-3 gap-y-2",
                    div { class: "flex min-w-0 flex-1 flex-col gap-0.5",
                        h1 { class: "text-lg font-semibold text-balance", "{ACTIVITY_TITLE}" }
                        p { class: "text-muted-foreground flex flex-wrap items-center gap-x-2 gap-y-1 text-xs",
                            "Live runs, tokens and spend by region"
                            Badge { variant: BadgeVariant::Secondary, "Illustrative" }
                        }
                    }
                    ReplayButton {
                        is_shown: can_replay,
                        on_replay: replay,
                        label: "Replay the activity",
                    }
                }
                div { class: "grid grid-cols-1 items-center gap-6 @3xl:grid-cols-2 @3xl:gap-8",
                    div { class: "flex min-w-0 flex-col items-center gap-3",
                        div {
                            onpointerdown: move |_| let_go(released_id, selected_id),
                            onkeydown: let_go_on_arrows,
                            class: "relative aspect-square w-full max-w-[17rem] @md:max-w-[20rem] @3xl:max-w-[26rem]",
                            div {
                                "aria-hidden": "true",
                                class: "bg-foreground/[0.04] absolute inset-[10%] rounded-full",
                            }
                            GlobeStage {
                                selected_id,
                                handoff: state.last_handoff,
                                drawing_id: state.drawing_id,
                                facing: state.facing,
                                is_held,
                                is_active: is_on_screen,
                                label: globe_label,
                            }
                        }
                        HandoffLine { handoff: state.last_handoff }
                    }
                    RegionList {
                        loads: state.loads,
                        selected_id,
                        total,
                        pressed: session.pressed(),
                        on_select: pick,
                    }
                }
            }
            LiveRegion { message: "{message}" }
        }
    }
}
