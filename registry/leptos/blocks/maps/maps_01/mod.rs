pub mod data;
pub mod geo;
pub mod globe_stage;
pub mod region_list;
pub mod session;

use leptos::ev;
use leptos::prelude::*;
use ndekoui_leptos::icons::ArrowRightIcon;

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
    ActivityAction, ActivityState, Handoff, LOOP_AFTER_MS, facing_line_of, handoff_line_of,
    initial, reducer, resting, script, total_runs_of,
};

const ARROW_KEYS: [&str; 4] = ["ArrowLeft", "ArrowRight", "ArrowUp", "ArrowDown"];

fn is_arrow_key(key: &str) -> bool {
    ARROW_KEYS.contains(&key)
}

fn message_of(state: &ActivityState, is_autoplaying: bool) -> String {
    let spoken = spoken_unless(is_autoplaying, &state.notice);
    spoken.to_string()
}

fn globe_label_of(state: &ActivityState) -> String {
    let facing_line = facing_line_of(&state.facing);
    format!("Globe of agent activity, {facing_line}")
}

/// What the line shows of one hand-off. The leaving line keeps its own.
#[component]
fn HandoffEntry(handoff: Handoff) -> impl IntoView {
    let agent = agent_of(handoff.agent_id);
    let color = series_color_of(agent.series);
    let from = region_of(handoff.from).name;
    let to = region_of(handoff.to).name;
    view! {
        <span aria-hidden="true" class="flex items-center">
            <MeshTile seed=agent.name color=color size=MeshTileSize::Sm class="me-1.5" />
            <span class="text-foreground me-1.5 font-medium">{agent.name}</span>
            {from}
            <ArrowRightIcon class="mx-1 size-3" />
            {to}
        </span>
    }
}

/// The latest hand-off, under the globe, so the arc says what it is. It
/// stays on one line.
#[component]
fn HandoffLine(#[prop(into)] handoff: Signal<Handoff>) -> impl IntoView {
    let line = Signal::derive(move || handoff.with(handoff_line_of));
    view! {
        <p
            class="text-muted-foreground flex h-5 items-center justify-center text-xs whitespace-nowrap"
        >
            <span class="sr-only">{move || line.get()}</span>
            <Swap swap_key=line>
                <HandoffEntry handoff=handoff.get_untracked() />
            </Swap>
        </p>
    }
}

/// A globe of agent activity by region: a hand-off turns the globe to its
/// route and draws its arc, picking a region turns the globe to it, and
/// each region's runs, tokens and spend roll as runs come and go.
#[component]
pub fn Maps01() -> impl IntoView {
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
    let restart = session.restart;
    let is_finished = session.is_finished;
    let is_visible = use_document_visible();
    let released_id = RwSignal::new(None::<RegionId>);
    let selected_id = Signal::derive(move || state.with(|state| state.selected_id));
    let is_on_screen = Signal::derive(move || {
        let in_view = is_in_view.get();
        let visible = is_visible.get();
        in_view && visible
    });
    let is_held = Signal::derive(move || {
        let released = released_id.get();
        let selected = selected_id.get();
        released != Some(selected)
    });
    let total = Signal::derive(move || state.with(total_runs_of));
    let can_replay = Signal::derive(move || {
        let finished = is_finished.get();
        let autoplaying = is_autoplaying.get();
        finished && !autoplaying
    });
    let message = Signal::derive(move || {
        let autoplaying = is_autoplaying.get();
        state.with(|state| message_of(state, autoplaying))
    });
    let globe_label = Signal::derive(move || state.with(globe_label_of));
    let handoff = Signal::derive(move || state.with(|state| state.last_handoff));
    let drawing_id = Signal::derive(move || state.with(|state| state.drawing_id));
    let facing = Signal::derive(move || state.with(|state| state.facing));
    let loads = Signal::derive(move || state.with(|state| state.loads));
    let pick = Callback::new(move |id: RegionId| {
        released_id.set(None);
        act.run(ActivityAction::Selected { id });
    });
    let let_go = move || {
        let selected = selected_id.get_untracked();
        released_id.set(Some(selected));
    };
    let let_go_on_arrows = move |event: ev::KeyboardEvent| {
        let key = event.key();
        if is_arrow_key(&key) {
            let_go();
        }
    };
    let replay = Callback::new(move |_: ()| {
        released_id.set(None);
        restart.run(());
    });
    view! {
        <div
            node_ref=session.node_ref
            class="bg-background text-foreground @container min-h-dvh w-full"
        >
            <div class="mx-auto flex max-w-5xl flex-col gap-5 p-4 @3xl:gap-6 @3xl:p-8">
                <header class="flex flex-wrap items-center gap-x-3 gap-y-2">
                    <div class="flex min-w-0 flex-1 flex-col gap-0.5">
                        <h1 class="text-lg font-semibold text-balance">{ACTIVITY_TITLE}</h1>
                        <p
                            class="text-muted-foreground flex flex-wrap items-center gap-x-2 gap-y-1 text-xs"
                        >
                            "Live runs, tokens and spend by region"
                            <Badge variant=BadgeVariant::Secondary>"Illustrative"</Badge>
                        </p>
                    </div>
                    <ReplayButton
                        is_shown=can_replay
                        on_replay=replay
                        label="Replay the activity"
                    />
                </header>
                <div
                    class="grid grid-cols-1 items-center gap-6 @3xl:grid-cols-2 @3xl:gap-8"
                >
                    <div class="flex min-w-0 flex-col items-center gap-3">
                        <div
                            on:pointerdown=move |_| let_go()
                            on:keydown=let_go_on_arrows
                            class="relative aspect-square w-full max-w-[17rem] @md:max-w-[20rem] @3xl:max-w-[26rem]"
                        >
                            <div
                                aria-hidden="true"
                                class="bg-foreground/[0.04] absolute inset-[10%] rounded-full"
                            ></div>
                            <GlobeStage
                                selected_id=selected_id
                                handoff=handoff
                                drawing_id=drawing_id
                                facing=facing
                                is_held=is_held
                                is_active=is_on_screen
                                label=globe_label
                            />
                        </div>
                        <HandoffLine handoff=handoff />
                    </div>
                    <RegionList
                        loads=loads
                        selected_id=selected_id
                        total=total
                        pressed=session.pressed
                        on_select=pick
                    />
                </div>
            </div>
            <LiveRegion message=message />
        </div>
    }
}
