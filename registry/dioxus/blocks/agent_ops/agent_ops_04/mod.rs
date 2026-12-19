pub mod add_server_dialog;
pub mod data;
pub mod server_row;
pub mod session;

use dioxus::prelude::*;
use ndekoui_dioxus::icons::PlusIcon;
use ndekoui_dioxus::motion::{
    PresenceMode, PresenceMotion, PresenceRow, use_presence_list, use_row_presence,
};
use ndekoui_dioxus::use_prefers_reduced_motion;

use crate::components::core::motion_number::MotionNumber;
use crate::components::hooks::use_session::use_session;
use crate::components::hooks::use_timeouts::use_timeouts;
use crate::components::lib::brand_logos::BrandSlug;
use crate::components::lib::demonstration::{pressed_solid_of, spoken_unless};
use crate::components::lib::motion_presets::row_presence_of;
use crate::components::lib::words::count_of;
use crate::components::ui::badge::{Badge, BadgeVariant};
use crate::components::ui::brand_tile::{BrandTile, BrandTileSize};
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::live_duration::ClockGate;
use crate::components::ui::live_region::LiveRegion;
use crate::components::ui::replay_button::ReplayButton;

use self::add_server_dialog::AddServerDialog;
use self::data::AGENT_NAME;
use self::server_row::{ServerRow, ShownServer};
use self::session::{
    ConnectionStatus, McpAction, McpState, RECONNECT_MS, SETTLE_MS, ServerEntry, ServerLive,
    TEST_MS, session,
};

const SECTION: &str = "bg-card hairline-ring ring-border dark:bg-foreground/[0.03] flex flex-col rounded-xl p-1 shadow-[0_1px_2px_rgb(0_0_0/0.04)]";

const EMPTY: &str =
    "flex flex-col items-start gap-3 p-3 transition-opacity duration-300 starting:opacity-0";

const FOCUS_LATER: &str = r#"
const [mark, selector] = await dioxus.recv();
requestAnimationFrame(() => {
  document.querySelector(`[data-ndekoui-autoplay="${mark}"] ${selector}`)?.focus();
});
"#;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
struct Reach {
    connected: usize,
    tools_on: usize,
    ask_first: usize,
}

fn is_connected(live: &ServerLive) -> bool {
    let is_steady = live.status == ConnectionStatus::Connected;
    let is_restored = live.status == ConnectionStatus::Restored;
    is_steady || is_restored
}

/// Only the tools of connected servers count: the agent cannot call the
/// others.
fn reach_of(state: &McpState) -> Reach {
    let mut reach = Reach::default();
    for entry in &state.servers {
        if !is_connected(&entry.live) {
            continue;
        }
        reach.connected += 1;
        for setting in &entry.live.tools {
            if !setting.is_enabled {
                continue;
            }
            reach.tools_on += 1;
            if setting.asks_first {
                reach.ask_first += 1;
            }
        }
    }
    reach
}

fn reach_line_of(reach: Reach, total: usize) -> String {
    let servers = count_of(total, "server", None);
    let tools = count_of(reach.tools_on, "tool", None);
    let connected = reach.connected;
    let ask_first = reach.ask_first;
    format!("{connected} of {servers} connected, {tools} on, {ask_first} ask first")
}

fn shown_of(state: &McpState, entry: &ServerEntry) -> ShownServer {
    let id = Some(entry.server.id.as_str());
    let is_open = state.open_id.as_deref() == id;
    let is_removing = state.removing_id.as_deref() == id;
    ShownServer {
        server: entry.server.clone(),
        live: entry.live.clone(),
        is_open,
        is_removing,
    }
}

fn shown_servers_of(state: &McpState) -> Vec<ShownServer> {
    let shown = state.servers.iter().map(|entry| shown_of(state, entry));
    shown.collect()
}

fn shown_id_of(shown: &ShownServer) -> String {
    shown.server.id.clone()
}

/// Focuses the element `selector` finds in the block, once the page has
/// drawn the change.
fn focus_later(mark: Option<String>, selector: &str) {
    let Some(mark) = mark else {
        return;
    };
    let script = document::eval(FOCUS_LATER);
    let _ = script.send((mark, selector));
}

#[component]
fn ReachFigure(label: &'static str, value: f64, suffix: Option<String>) -> Element {
    rsx! {
        div { class: "flex min-w-0 flex-col gap-0.5",
            dt { class: "text-muted-foreground text-xs", "{label}" }
            dd { class: "flex items-baseline gap-1.5",
                MotionNumber { value, class: "text-2xl leading-8 font-semibold" }
                if let Some(suffix) = suffix {
                    span { class: "text-muted-foreground text-xs tabular-nums", "{suffix}" }
                }
            }
        }
    }
}

/// One server's row, folding in as it comes and out as it goes.
#[component]
fn ServerItem(
    shown: ShownServer,
    presence: PresenceRow,
    motion: PresenceMotion,
    #[props(!optional)] pressed: Option<&'static str>,
    on_action: EventHandler<McpAction>,
    on_reconnect: EventHandler<String>,
) -> Element {
    let presence = use_row_presence(presence, motion);
    rsx! {
        li {
            class: "overflow-hidden",
            style: presence.style(),
            "data-ndekoui-presence": presence.mark(),
            onmounted: move |event| presence.on_mounted(event),
            ServerRow {
                shown,
                pressed,
                on_action,
                on_reconnect,
            }
        }
    }
}

/// The MCP servers an agent can reach: each server's status and tools,
/// a switch per tool to turn it off or make it ask first, a token that
/// expired signed in again, and a dialog that tests a new server before
/// it is added.
#[component]
pub fn AgentOps04() -> Element {
    let session = use_session(session());
    let timeouts = use_timeouts();
    let should_reduce_motion = use_prefers_reduced_motion();
    let motion = row_presence_of(should_reduce_motion());
    let state = session.state();
    let pressed = session.pressed();
    let is_autoplaying = session.is_autoplaying();
    let reach = reach_of(&state);
    let server_count = state.servers.len();
    let is_empty = server_count == 0;
    let reach_line = reach_line_of(reach, server_count);
    let message = spoken_unless(is_autoplaying, &reach_line).to_string();
    let is_finished = session.is_finished();
    let can_replay = is_finished && !is_autoplaying;
    let shown = shown_servers_of(&state);
    let list = use_presence_list(&shown, shown_id_of, PresenceMode::Sync);
    let rows = list.rows();
    let is_add_pressed = pressed == Some("add");
    let add_class = pressed_solid_of(is_add_pressed);
    let connected_suffix = format!("of {server_count}");
    let act = move |action: McpAction| session.act(action);
    let reconnect = move |id: String| {
        session.act(McpAction::Reconnect(id.clone()));
        let reconnected_id = id.clone();
        let reconnected = move || session.act(McpAction::Reconnected(reconnected_id));
        timeouts.schedule(reconnected, u64::from(RECONNECT_MS));
        let settled = move || session.act(McpAction::Settled(id));
        let settle_after = u64::from(RECONNECT_MS + SETTLE_MS);
        timeouts.schedule(settled, settle_after);
    };
    let test = move |_: ()| {
        session.act(McpAction::Test);
        let tested = move || session.act(McpAction::Tested);
        timeouts.schedule(tested, u64::from(TEST_MS));
    };
    let open_dialog = move || {
        session.act(McpAction::DialogOpened);
        focus_later(session.mark(), "[data-dialog-first]");
    };
    let close_dialog = move |_: ()| {
        session.act(McpAction::DialogClosed);
        focus_later(session.mark(), "[data-add-server]");
    };
    let add_server = move |_: ()| {
        session.act(McpAction::Added);
        focus_later(session.mark(), "[data-add-server]");
    };

    rsx! {
        ClockGate { is_active: session.is_in_view(),
            div {
                "data-ndekoui-autoplay": session.mark(),
                onmounted: move |event| session.on_mounted(event),
                class: "bg-background text-foreground @container relative h-dvh min-h-[40rem] w-full overflow-hidden",
                div {
                    inert: state.dialog.is_open,
                    class: "h-full overflow-y-auto",
                    div { class: "mx-auto flex max-w-3xl flex-col gap-5 p-4 @3xl:p-8",
                        header { class: "flex flex-wrap items-center gap-x-3 gap-y-2",
                            BrandTile {
                                brand: BrandSlug::Mcp,
                                size: BrandTileSize::Lg,
                            }
                            div { class: "flex min-w-40 flex-1 flex-col leading-tight",
                                h1 { class: "text-lg font-semibold text-balance", "MCP servers" }
                                p { class: "text-muted-foreground text-xs",
                                    "What the {AGENT_NAME} can reach"
                                }
                            }
                            ReplayButton {
                                is_shown: can_replay,
                                on_replay: move |_| session.restart(),
                                label: "Replay the setup",
                            }
                            Button {
                                r#type: "button",
                                "data-add-server": "true",
                                onclick: move |_| open_dialog(),
                                class: add_class,
                                PlusIcon {}
                                "Add server"
                            }
                        }

                        dl { class: "grid grid-cols-3 gap-3",
                            ReachFigure {
                                label: "Connected",
                                value: reach.connected as f64,
                                suffix: connected_suffix,
                            }
                            ReachFigure {
                                label: "Tools on",
                                value: reach.tools_on as f64,
                            }
                            ReachFigure {
                                label: "Ask first",
                                value: reach.ask_first as f64,
                            }
                        }

                        section { aria_label: "Servers", class: SECTION,
                            ul { class: "flex flex-col",
                                for row in rows {
                                    ServerItem {
                                        key: "{row.key}",
                                        shown: row.item,
                                        presence: row.presence,
                                        motion,
                                        pressed,
                                        on_action: act,
                                        on_reconnect: reconnect,
                                    }
                                }
                            }
                            if is_empty {
                                div { class: EMPTY,
                                    p { class: "text-muted-foreground text-[13px]",
                                        "No server is connected, so the agent has no tools. Add one to give it something to work with."
                                    }
                                    Button {
                                        r#type: "button",
                                        variant: ButtonVariant::Outline,
                                        size: ButtonSize::Sm,
                                        onclick: move |_| open_dialog(),
                                        PlusIcon {}
                                        "Add server"
                                    }
                                }
                            }
                        }

                        Badge {
                            variant: BadgeVariant::Secondary,
                            class: "self-start",
                            "Illustrative tool lists"
                        }
                    }
                }

                AddServerDialog {
                    dialog: state.dialog.clone(),
                    pressed,
                    on_action: act,
                    on_test: test,
                    on_add: add_server,
                    on_close: close_dialog,
                }
                LiveRegion { message }
            }
        }
    }
}
