pub mod data;
pub mod drift_rows;
pub mod glass;
pub mod session;
pub mod tool_pills;

use dioxus::prelude::*;
use ndekoui_dioxus::effect::{on_cleanup, start_timeout, use_cleanup_effect};
use ndekoui_dioxus::motion::use_travel_group;

use crate::components::core::motion_number::MotionNumber;
use crate::components::hooks::use_session::{SessionConfig, use_session};
use crate::components::lib::demonstration::spoken_unless;
use crate::components::ui::live_region::LiveRegion;
use crate::components::ui::replay_button::ReplayButton;

use self::data::{SECTION, TOOLS, Tool, ToolId, name_of, tool_of};
use self::drift_rows::{DriftLayer, DriftRows};
use self::glass::Glass;
use self::session::{
    CONNECT_MS, LOOP_AFTER_MS, ToolsAction, ToolsState, initial, reducer, resting, script,
};
use self::tool_pills::ToolPills;

const COLOUR_LAYER: &str = "pointer-events-none absolute inset-0 transition-opacity delay-200 duration-200 [clip-path:inset(0_calc(50%_-_3rem)_round_3rem)] data-[open=true]:opacity-0 data-[open=true]:delay-0 data-[open=true]:duration-100";

/// Where the script below takes the block's autoplay mark.
const MARK_SLOT: &str = "__MARK__";

/// Where the script below takes the selector of what it focuses.
const SELECTOR_SLOT: &str = "__SELECTOR__";

/// Focuses what the selector finds in the block once the page has drawn it.
/// A script moves the focus, since Dioxus desktop and mobile run Rust
/// outside the webview.
const FOCUS_LATER: &str = r#"
requestAnimationFrame(() => {
  document.querySelector(`[data-ndekoui-autoplay="${__MARK__}"] ${__SELECTOR__}`)?.focus();
});
"#;

fn spoken_line_of(state: &ToolsState) -> String {
    let Some(open_id) = state.open_id else {
        return String::new();
    };
    let Some(tool) = tool_of(open_id) else {
        return String::new();
    };
    let name = name_of(tool);
    if state.is_connecting {
        return format!("Connecting {name}");
    }
    let is_connected = state.connected.contains(&tool.id);
    if is_connected {
        return format!("{name} is connected");
    }
    format!("{name}: {}", tool.summary)
}

fn is_connected_tool(open_id: Option<ToolId>, connected: &[ToolId]) -> bool {
    let Some(id) = open_id else {
        return false;
    };
    connected.contains(&id)
}

fn open_tool_of(open_id: Option<ToolId>) -> Option<&'static Tool> {
    let id = open_id?;
    tool_of(id)
}

/// The selector of the pill of the tool `id`.
fn pill_selector_of(id: ToolId) -> Option<String> {
    let tool = tool_of(id)?;
    let selector = format!("[data-tool=\"{}\"]", tool.slug);
    Some(selector)
}

fn focus_later(mark: Option<String>, selector: &str) {
    let Some(mark) = mark else {
        return;
    };
    let mark = format!("{mark:?}");
    let selector = format!("{selector:?}");
    let source = FOCUS_LATER.replace(MARK_SLOT, &mark);
    let source = source.replace(SELECTOR_SLOT, &selector);
    let _ = document::eval(&source);
}

/// Rows of tool tiles drift behind a window that shows them in colour once
/// connected. A press opens a tool: the window grows into its panel, with
/// a connect button that morphs, and the pills below keep count.
#[component]
pub fn Integrations04() -> Element {
    let session = use_session(SessionConfig::new(
        reducer,
        initial(),
        resting(),
        script(),
        LOOP_AFTER_MS,
    ));
    let glass = use_travel_group();
    let mut is_hovering = use_signal(|| false);
    let is_connecting = use_memo(move || session.state().is_connecting);
    let state = session.state();
    let is_autoplaying = session.is_autoplaying();
    let open_id = state.open_id;
    let open_tool = open_tool_of(open_id);
    let is_open = open_id.is_some();
    let is_off_screen = !session.is_in_view();
    let is_hovered = is_hovering();
    let is_held = is_off_screen || is_hovered || is_open;
    let is_open_connected = is_connected_tool(open_id, &state.connected);
    let line = spoken_line_of(&state);
    let message = spoken_unless(is_autoplaying, &line).to_string();
    let can_replay = session.is_finished() && !is_autoplaying;
    let count_value = state.connected.len() as f64;
    let count_line = format!("of {} connected", TOOLS.len());
    let is_connect_pressed = session.pressed() == Some("connect");

    // The tool connects on its own a moment after Connect, whoever pressed.
    use_cleanup_effect(move || {
        if !is_connecting() {
            return;
        }
        let timer = start_timeout(move || session.act(ToolsAction::Connected), CONNECT_MS);
        on_cleanup(move || timer.clear());
    });

    let open_by_person = move |id: ToolId| {
        session.act(ToolsAction::Opened { id });
        focus_later(session.mark(), "[data-connect]");
    };
    let close_by_person = move |_: ()| {
        let closing = session.state().open_id;
        session.act(ToolsAction::Closed);
        let Some(closing) = closing else {
            return;
        };
        let Some(selector) = pill_selector_of(closing) else {
            return;
        };
        focus_later(session.mark(), &selector);
    };
    let disconnect_open = move |_: ()| {
        let Some(id) = session.state().open_id else {
            return;
        };
        session.act(ToolsAction::Disconnected { id });
    };
    let close_on_escape = move |event: KeyboardEvent| {
        let is_escape = event.key() == Key::Escape;
        let is_shown_open = session.state().open_id.is_some();
        let should_close = is_escape && is_shown_open;
        if !should_close {
            return;
        }
        event.prevent_default();
        close_by_person(());
    };
    let hold_while_hovering = move |event: PointerEvent| {
        let is_mouse = event.pointer_type() == "mouse";
        if is_mouse {
            is_hovering.set(true);
        }
    };

    rsx! {
        div {
            "data-ndekoui-autoplay": session.mark(),
            onmounted: move |event| session.on_mounted(event),
            onkeydown: close_on_escape,
            class: "@container",
            section { class: "px-4 py-16 @2xl:px-6 @2xl:py-24 @5xl:px-8",
                div { class: "mx-auto flex max-w-4xl flex-col items-center gap-10",
                    header { class: "flex max-w-xl flex-col items-center gap-3 text-center",
                        h2 { class: "text-2xl font-semibold text-balance @2xl:text-3xl",
                            "{SECTION.title}"
                        }
                        p { class: "text-muted-foreground text-base text-pretty",
                            "{SECTION.description}"
                        }
                    }
                    div {
                        "data-held": "{is_held}",
                        onpointerenter: hold_while_hovering,
                        onpointerleave: move |_| is_hovering.set(false),
                        class: "group/reel relative h-52 w-full",
                        div {
                            aria_hidden: "true",
                            class: "absolute inset-0 mask-x-from-85% motion-reduce:mask-none",
                            DriftRows {
                                layer: DriftLayer::Grey,
                                connected: state.connected.clone(),
                                on_pick: open_by_person,
                            }
                        }
                        div {
                            aria_hidden: "true",
                            "data-open": "{is_open}",
                            class: COLOUR_LAYER,
                            DriftRows {
                                layer: DriftLayer::Colour,
                                connected: state.connected.clone(),
                            }
                        }
                        Glass {
                            group: glass,
                            tool: open_tool,
                            is_connected: is_open_connected,
                            is_connecting: state.is_connecting,
                            is_connect_pressed,
                            on_connect: move |_| session.act(ToolsAction::ConnectStarted),
                            on_disconnect: disconnect_open,
                            on_close: close_by_person,
                        }
                    }
                    div { class: "flex flex-col items-center gap-3",
                        p { class: "text-muted-foreground flex items-baseline gap-1 text-xs tabular-nums",
                            MotionNumber { value: count_value }
                            span { "{count_line}" }
                        }
                        ToolPills {
                            connected: state.connected.clone(),
                            open_id,
                            pressed: session.pressed(),
                            on_pick: open_by_person,
                        }
                        ReplayButton {
                            is_shown: can_replay,
                            on_replay: move |_| session.restart(),
                            label: "Replay",
                        }
                    }
                }
            }
            LiveRegion { message }
        }
    }
}
