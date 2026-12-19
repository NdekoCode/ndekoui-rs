pub mod brief_panel;
pub mod data;
pub mod direction_art;
pub mod direction_tiles;
pub mod generate_bar;
pub mod session;

use leptos::html::Section;
use leptos::prelude::*;
use leptos::wasm_bindgen::JsCast;
use leptos::web_sys::HtmlElement;
use ndekoui_leptos::icons::SwatchBookIcon;
use ndekoui_leptos::motion::use_travel_group;

use crate::components::hooks::use_kept_height::use_kept_height;
use crate::components::hooks::use_session::{SessionConfig, use_session};
use crate::components::lib::demonstration::spoken_unless;
use crate::components::ui::live_region::LiveRegion;
use crate::components::ui::replay_button::ReplayButton;

use self::brief_panel::BriefPanel;
use self::data::SECTION;
use self::direction_tiles::DirectionTiles;
use self::session::{DirectionAction, LOOP_AFTER_MS, initial, reducer, resting, script};

const FIRST_TILE: &str = "[data-direction-tile]";

fn focus_in(root: NodeRef<Section>, selector: &str) {
    let Some(root) = root.get_untracked() else {
        return;
    };
    let Ok(Some(target)) = root.query_selector(selector) else {
        return;
    };
    let Ok(target) = target.dyn_into::<HtmlElement>() else {
        return;
    };
    let _ = target.focus();
}

/// Focuses the element `selector` finds in the block, once the page has
/// drawn the change.
fn focus_later(root: NodeRef<Section>, selector: &'static str) {
    request_animation_frame(move || focus_in(root, selector));
}

/// A new project that starts from a visual direction: the picked tile's art
/// travels into a brief whose keywords can be edited, then the options are
/// generated. The demonstration picks a direction, retypes a keyword and
/// generates.
#[component]
pub fn AiProduct07() -> impl IntoView {
    let config = SessionConfig::new(reducer, initial(), resting(), script(), LOOP_AFTER_MS);
    let session = use_session::<Section, _, _>(config);
    use_kept_height(session.node_ref);
    let node_ref = session.node_ref;
    let state = session.state;
    let act = session.act;
    let pressed = session.pressed;
    let is_autoplaying = session.is_autoplaying;
    let is_finished = session.is_finished;
    let group = use_travel_group();
    let picked_id = Signal::derive(move || state.with(|current| current.picked_id));
    let message = Signal::derive(move || {
        let spoken = state.with(|current| current.spoken.clone());
        let said = spoken_unless(is_autoplaying.get(), &spoken);
        said.to_string()
    });
    let can_replay = Signal::derive(move || {
        let has_finished = is_finished.get();
        let is_demonstrating = is_autoplaying.get();
        has_finished && !is_demonstrating
    });
    let on_pick = Callback::new(move |id| act.run(DirectionAction::Picked(id)));
    let on_keyword = Callback::new(move |(index, text): (usize, String)| {
        act.run(DirectionAction::KeywordEdited { index, text });
    });
    let on_generate = Callback::new(move |()| act.run(DirectionAction::GenerateStarted));
    // The button leaves with the results, so the focus goes back to the
    // first direction.
    let on_start_over = Callback::new(move |()| {
        act.run(DirectionAction::StartedOver);
        focus_later(node_ref, FIRST_TILE);
    });

    view! {
        <section node_ref=node_ref class="@container min-h-[96rem] @3xl:min-h-[52rem]">
            <div class="mx-auto flex max-w-6xl flex-col gap-10 px-4 py-16 @2xl:px-6 @2xl:py-24 @5xl:px-8">
                <header class="flex flex-wrap items-end justify-between gap-x-6 gap-y-4">
                    <div class="flex max-w-2xl flex-col gap-3">
                        <p class="text-primary-ink flex items-center gap-1.5 text-[13px] font-medium">
                            <SwatchBookIcon class="size-4" />
                            {SECTION.label}
                        </p>
                        <h2 class="text-2xl font-semibold text-balance @2xl:text-3xl">
                            {SECTION.title}
                        </h2>
                        <p class="text-muted-foreground text-base text-pretty">{SECTION.lead}</p>
                    </div>
                    <ReplayButton is_shown=can_replay on_replay=session.restart label="Replay" />
                </header>
                <div class="grid gap-6 @3xl:grid-cols-[22rem_minmax(0,1fr)] @3xl:items-start">
                    <DirectionTiles
                        picked_id=picked_id
                        pressed=pressed
                        group=group
                        on_pick=on_pick
                    />
                    <BriefPanel
                        state=state
                        pressed=pressed
                        group=group
                        on_keyword=on_keyword
                        on_generate=on_generate
                        on_start_over=on_start_over
                    />
                </div>
            </div>
            <LiveRegion message=message />
        </section>
    }
}
