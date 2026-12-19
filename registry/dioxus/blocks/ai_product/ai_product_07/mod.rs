pub mod brief_panel;
pub mod data;
pub mod direction_art;
pub mod direction_tiles;
pub mod generate_bar;
pub mod session;

use dioxus::prelude::*;
use ndekoui_dioxus::icons::SwatchBookIcon;
use ndekoui_dioxus::motion::use_travel_group;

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

/// Focuses what the selector finds in the block whose autoplay mark it
/// receives, once the page has drawn the change.
const FOCUS_LATER: &str = r#"
const [mark, selector] = await dioxus.recv();
requestAnimationFrame(() => {
  document.querySelector(`[data-ndekoui-autoplay="${mark}"] ${selector}`)?.focus();
});
"#;

/// Focuses the element `selector` finds in the block, once the page has
/// drawn the change.
fn focus_later(mark: Option<String>, selector: &str) {
    let Some(mark) = mark else {
        return;
    };
    let script = document::eval(FOCUS_LATER);
    let _ = script.send((mark, selector));
}

/// A new project that starts from a visual direction: the picked tile's art
/// travels into a brief whose keywords can be edited, then the options are
/// generated. The demonstration picks a direction, retypes a keyword and
/// generates.
#[component]
pub fn AiProduct07() -> Element {
    let session = use_session(SessionConfig::new(
        reducer,
        initial(),
        resting(),
        script(),
        LOOP_AFTER_MS,
    ));
    let kept = use_kept_height();
    let group = use_travel_group();
    let state = session.state();
    let pressed = session.pressed();
    let is_autoplaying = session.is_autoplaying();
    let message = spoken_unless(is_autoplaying, &state.spoken);
    let can_replay = session.is_finished() && !is_autoplaying;
    // The button leaves with the results, so the focus goes back to the
    // first direction.
    let start_over = move |_: ()| {
        session.act(DirectionAction::StartedOver);
        focus_later(session.mark(), FIRST_TILE);
    };
    rsx! {
        section {
            "data-ndekoui-autoplay": session.mark(),
            "data-ndekoui-kept-height": kept.mark(),
            onmounted: move |event| {
                session.on_mounted(event.clone());
                kept.on_mounted(event);
            },
            class: "@container min-h-[96rem] @3xl:min-h-[52rem]",
            div { class: "mx-auto flex max-w-6xl flex-col gap-10 px-4 py-16 @2xl:px-6 @2xl:py-24 @5xl:px-8",
                header { class: "flex flex-wrap items-end justify-between gap-x-6 gap-y-4",
                    div { class: "flex max-w-2xl flex-col gap-3",
                        p { class: "text-primary-ink flex items-center gap-1.5 text-[13px] font-medium",
                            SwatchBookIcon { class: "size-4" }
                            "{SECTION.label}"
                        }
                        h2 { class: "text-2xl font-semibold text-balance @2xl:text-3xl",
                            "{SECTION.title}"
                        }
                        p { class: "text-muted-foreground text-base text-pretty",
                            "{SECTION.lead}"
                        }
                    }
                    ReplayButton {
                        is_shown: can_replay,
                        on_replay: move |_| session.restart(),
                        label: "Replay",
                    }
                }
                div { class: "grid gap-6 @3xl:grid-cols-[22rem_minmax(0,1fr)] @3xl:items-start",
                    DirectionTiles {
                        picked_id: state.picked_id,
                        pressed,
                        group,
                        on_pick: move |id| session.act(DirectionAction::Picked(id)),
                    }
                    BriefPanel {
                        state: state.clone(),
                        pressed,
                        group,
                        on_keyword: move |(index, text): (usize, String)| {
                            session
                                .act(DirectionAction::KeywordEdited {
                                    index,
                                    text,
                                });
                        },
                        on_generate: move |_| session.act(DirectionAction::GenerateStarted),
                        on_start_over: start_over,
                    }
                }
            }
            LiveRegion { message }
        }
    }
}
