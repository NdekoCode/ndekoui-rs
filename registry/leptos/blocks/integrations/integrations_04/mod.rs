pub mod data;
pub mod drift_rows;
pub mod glass;
pub mod session;
pub mod tool_pills;

use leptos::ev;
use leptos::html::Div;
use leptos::prelude::*;
use leptos::wasm_bindgen::JsCast;
use leptos::web_sys::HtmlElement;
use ndekoui_leptos::effect::start_timeout;
use ndekoui_leptos::motion::use_travel_group;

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

fn bool_text(value: bool) -> &'static str {
    if value {
        return "true";
    }
    "false"
}

fn focus_in(root: NodeRef<Div>, selector: &str) {
    let Some(root) = root.get_untracked() else {
        return;
    };
    let found = root.query_selector(selector);
    let Ok(Some(target)) = found else {
        return;
    };
    let Ok(target) = target.dyn_into::<HtmlElement>() else {
        return;
    };
    let _ = target.focus();
}

/// Focuses what `selector` finds in the block once the page has drawn it.
fn focus_later(root: NodeRef<Div>, selector: String) {
    request_animation_frame(move || focus_in(root, &selector));
}

/// Rows of tool tiles drift behind a window that shows them in colour once
/// connected. A press opens a tool: the window grows into its panel, with
/// a connect button that morphs, and the pills below keep count.
#[component]
pub fn Integrations04() -> impl IntoView {
    let config = SessionConfig::new(reducer, initial(), resting(), script(), LOOP_AFTER_MS);
    let session = use_session::<Div, _, _>(config);
    let state = session.state;
    let is_autoplaying = session.is_autoplaying;
    let is_finished = session.is_finished;
    let is_in_view = session.is_in_view;
    let pressed = session.pressed;
    let act = session.act;
    let root = session.node_ref;
    let glass = use_travel_group();
    let is_hovering = RwSignal::new(false);
    let open_id = Memo::new(move |_| state.with(|current| current.open_id));
    let is_connecting = Memo::new(move |_| state.with(|current| current.is_connecting));
    let connected = Memo::new(move |_| state.with(|current| current.connected.clone()));
    let open_tool = Memo::new(move |_| open_tool_of(open_id.get()));
    let is_open = Memo::new(move |_| open_id.get().is_some());
    let held_text = move || {
        let is_off_screen = !is_in_view.get();
        let is_hovered = is_hovering.get();
        let is_shown_open = is_open.get();
        let is_held = is_off_screen || is_hovered || is_shown_open;
        bool_text(is_held)
    };
    let open_text = move || bool_text(is_open.get());
    let is_open_connected = Signal::derive(move || {
        let current_open = open_id.get();
        connected.with(|current| is_connected_tool(current_open, current))
    });
    let message = Signal::derive(move || {
        let line = state.with(spoken_line_of);
        let spoken = spoken_unless(is_autoplaying.get(), &line);
        spoken.to_string()
    });
    let can_replay = Signal::derive(move || is_finished.get() && !is_autoplaying.get());
    let count_value = Signal::derive(move || {
        let count = connected.with(Vec::len);
        count as f64
    });
    let count_line = format!("of {} connected", TOOLS.len());
    let is_connect_pressed = Signal::derive(move || pressed.get() == Some("connect"));

    // The tool connects on its own a moment after Connect, whoever pressed.
    Effect::new(move |_| {
        if !is_connecting.get() {
            return;
        }
        let timer = start_timeout(move || act.run(ToolsAction::Connected), CONNECT_MS);
        on_cleanup(move || timer.clear());
    });

    let open_by_person = Callback::new(move |id: ToolId| {
        act.run(ToolsAction::Opened { id });
        focus_later(root, "[data-connect]".to_string());
    });
    let close_by_person = Callback::new(move |_: ()| {
        let closing = open_id.get_untracked();
        act.run(ToolsAction::Closed);
        let Some(closing) = closing else {
            return;
        };
        let Some(selector) = pill_selector_of(closing) else {
            return;
        };
        focus_later(root, selector);
    });
    let disconnect_open = Callback::new(move |_: ()| {
        let Some(id) = open_id.get_untracked() else {
            return;
        };
        act.run(ToolsAction::Disconnected { id });
    });
    let connect = Callback::new(move |_: ()| act.run(ToolsAction::ConnectStarted));
    let close_on_escape = move |event: ev::KeyboardEvent| {
        let is_escape = event.key() == "Escape";
        let is_shown_open = is_open.get_untracked();
        let should_close = is_escape && is_shown_open;
        if !should_close {
            return;
        }
        event.prevent_default();
        close_by_person.run(());
    };
    let hold_while_hovering = move |event: ev::PointerEvent| {
        let is_mouse = event.pointer_type() == "mouse";
        if is_mouse {
            is_hovering.set(true);
        }
    };
    let release_hover = move |_: ev::PointerEvent| is_hovering.set(false);

    view! {
        <div node_ref=root on:keydown=close_on_escape class="@container">
            <section class="px-4 py-16 @2xl:px-6 @2xl:py-24 @5xl:px-8">
                <div class="mx-auto flex max-w-4xl flex-col items-center gap-10">
                    <header class="flex max-w-xl flex-col items-center gap-3 text-center">
                        <h2 class="text-2xl font-semibold text-balance @2xl:text-3xl">
                            {SECTION.title}
                        </h2>
                        <p class="text-muted-foreground text-base text-pretty">
                            {SECTION.description}
                        </p>
                    </header>
                    <div
                        data-held=held_text
                        on:pointerenter=hold_while_hovering
                        on:pointerleave=release_hover
                        class="group/reel relative h-52 w-full"
                    >
                        <div
                            aria-hidden="true"
                            class="absolute inset-0 mask-x-from-85% motion-reduce:mask-none"
                        >
                            <DriftRows
                                layer=DriftLayer::Grey
                                connected=connected
                                on_pick=open_by_person
                            />
                        </div>
                        <div aria-hidden="true" data-open=open_text class=COLOUR_LAYER>
                            <DriftRows layer=DriftLayer::Colour connected=connected />
                        </div>
                        <Glass
                            group=glass
                            tool=open_tool
                            is_connected=is_open_connected
                            is_connecting=is_connecting
                            is_connect_pressed=is_connect_pressed
                            on_connect=connect
                            on_disconnect=disconnect_open
                            on_close=close_by_person
                        />
                    </div>
                    <div class="flex flex-col items-center gap-3">
                        <p class="text-muted-foreground flex items-baseline gap-1 text-xs tabular-nums">
                            <MotionNumber value=count_value />
                            <span>{count_line}</span>
                        </p>
                        <ToolPills
                            connected=connected
                            open_id=open_id
                            pressed=pressed
                            on_pick=open_by_person
                        />
                        <ReplayButton is_shown=can_replay on_replay=session.restart label="Replay" />
                    </div>
                </div>
            </section>
            <LiveRegion message=message />
        </div>
    }
}
