pub mod add_server_dialog;
pub mod data;
pub mod server_row;
pub mod session;

use leptos::html::Div;
use leptos::prelude::*;
use leptos::wasm_bindgen::JsCast;
use leptos::web_sys::HtmlElement;
use ndekoui_leptos::icons::PlusIcon;
use ndekoui_leptos::motion::{
    PresenceList, PresenceMode, PresenceMotion, PresenceRow, use_presence_list, use_row_presence,
};
use ndekoui_leptos::use_prefers_reduced_motion;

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

/// The item of the row `key`: the latest while it is in the list, the last
/// one while it leaves.
fn item_in<K, T>(list: &PresenceList<K, T>, key: &K) -> Option<T>
where
    K: Clone + PartialEq + Send + Sync + 'static,
    T: Clone + Send + Sync + 'static,
{
    let rows = list.rows();
    let row = rows.into_iter().find(|row| row.key == *key);
    row.map(|row| row.item)
}

fn focus_in(root: NodeRef<Div>, selector: &str) {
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
fn focus_later(root: NodeRef<Div>, selector: &'static str) {
    request_animation_frame(move || focus_in(root, selector));
}

#[component]
fn ReachFigure(
    label: &'static str,
    #[prop(into)] value: Signal<f64>,
    #[prop(into, optional)] suffix: Option<Signal<String>>,
) -> impl IntoView {
    let suffix = suffix.map(|suffix| {
        view! {
            <span class="text-muted-foreground text-xs tabular-nums">{move || suffix.get()}</span>
        }
    });

    view! {
        <div class="flex min-w-0 flex-col gap-0.5">
            <dt class="text-muted-foreground text-xs">{label}</dt>
            <dd class="flex items-baseline gap-1.5">
                <MotionNumber value=value class="text-2xl leading-8 font-semibold" />
                {suffix}
            </dd>
        </div>
    }
}

/// One server's row, folding in as it comes and out as it goes.
#[component]
fn ServerItem(
    fallback: ShownServer,
    list: PresenceList<String, ShownServer>,
    presence: PresenceRow,
    motion: Signal<PresenceMotion>,
    pressed: Signal<Option<&'static str>>,
    on_action: Callback<McpAction>,
    on_reconnect: Callback<String>,
) -> impl IntoView {
    let presence = use_row_presence(presence, motion);
    let key = fallback.server.id.clone();
    let shown = Memo::new(move |_| {
        let found = item_in(&list, &key);
        found.unwrap_or_else(|| fallback.clone())
    });

    view! {
        <li class="overflow-hidden" style=move || presence.style() node_ref=presence.node()>
            <ServerRow
                shown=shown
                pressed=pressed
                on_action=on_action
                on_reconnect=on_reconnect
            />
        </li>
    }
}

/// The MCP servers an agent can reach: each server's status and tools,
/// a switch per tool to turn it off or make it ask first, a token that
/// expired signed in again, and a dialog that tests a new server before
/// it is added.
#[component]
pub fn AgentOps04() -> impl IntoView {
    let session = use_session::<Div, _, _>(session());
    let node_ref = session.node_ref;
    let state = session.state;
    let act = session.act;
    let pressed = session.pressed;
    let is_autoplaying = session.is_autoplaying;
    let is_finished = session.is_finished;
    let timeouts = use_timeouts();
    let should_reduce_motion = use_prefers_reduced_motion();
    let motion = Signal::derive(move || row_presence_of(should_reduce_motion.get()));
    let reach = Memo::new(move |_| state.with(reach_of));
    let server_count = Memo::new(move |_| state.with(|state| state.servers.len()));
    let shown = Memo::new(move |_| state.with(shown_servers_of));
    let list = use_presence_list(shown, shown_id_of, PresenceMode::Sync);
    let dialog = Memo::new(move |_| state.with(|state| state.dialog.clone()));
    let is_dialog_open = move || dialog.with(|dialog| dialog.is_open);
    let is_empty = move || server_count.get() == 0;
    let message = Signal::derive(move || {
        let current = reach.get();
        let total = server_count.get();
        let line = reach_line_of(current, total);
        spoken_unless(is_autoplaying.get(), &line).to_string()
    });
    let can_replay = Signal::derive(move || {
        let has_finished = is_finished.get();
        let is_demonstrating = is_autoplaying.get();
        has_finished && !is_demonstrating
    });
    let connected_value = Signal::derive(move || reach.get().connected as f64);
    let tools_on_value = Signal::derive(move || reach.get().tools_on as f64);
    let ask_first_value = Signal::derive(move || reach.get().ask_first as f64);
    let connected_suffix = Signal::derive(move || format!("of {}", server_count.get()));
    let add_class = Signal::derive(move || {
        let is_add_pressed = pressed.get() == Some("add");
        pressed_solid_of(is_add_pressed).to_string()
    });
    let reconnect = Callback::new(move |id: String| {
        act.run(McpAction::Reconnect(id.clone()));
        let reconnected_id = id.clone();
        let reconnected = move || act.run(McpAction::Reconnected(reconnected_id));
        timeouts.schedule(reconnected, u64::from(RECONNECT_MS));
        let settled = move || act.run(McpAction::Settled(id));
        let settle_after = u64::from(RECONNECT_MS + SETTLE_MS);
        timeouts.schedule(settled, settle_after);
    });
    let test = Callback::new(move |_: ()| {
        act.run(McpAction::Test);
        let tested = move || act.run(McpAction::Tested);
        timeouts.schedule(tested, u64::from(TEST_MS));
    });
    let open_dialog = Callback::new(move |_: ()| {
        act.run(McpAction::DialogOpened);
        focus_later(node_ref, "[data-dialog-first]");
    });
    let close_dialog = Callback::new(move |_: ()| {
        act.run(McpAction::DialogClosed);
        focus_later(node_ref, "[data-add-server]");
    });
    let add_server = Callback::new(move |_: ()| {
        act.run(McpAction::Added);
        focus_later(node_ref, "[data-add-server]");
    });

    view! {
        <ClockGate is_active=session.is_in_view>
            <div
                node_ref=node_ref
                class="bg-background text-foreground @container relative h-dvh min-h-[40rem] w-full overflow-hidden"
            >
                <div inert=is_dialog_open class="h-full overflow-y-auto">
                    <div class="mx-auto flex max-w-3xl flex-col gap-5 p-4 @3xl:p-8">
                        <header class="flex flex-wrap items-center gap-x-3 gap-y-2">
                            <BrandTile brand=BrandSlug::Mcp size=BrandTileSize::Lg />
                            <div class="flex min-w-40 flex-1 flex-col leading-tight">
                                <h1 class="text-lg font-semibold text-balance">"MCP servers"</h1>
                                <p class="text-muted-foreground text-xs">
                                    "What the " {AGENT_NAME} " can reach"
                                </p>
                            </div>
                            <ReplayButton
                                is_shown=can_replay
                                on_replay=session.restart
                                label="Replay the setup"
                            />
                            <Button
                                r#type="button"
                                attr:data-add-server="true"
                                on_click=move |_| open_dialog.run(())
                                class=add_class
                            >
                                <PlusIcon />
                                "Add server"
                            </Button>
                        </header>

                        <dl class="grid grid-cols-3 gap-3">
                            <ReachFigure
                                label="Connected"
                                value=connected_value
                                suffix=connected_suffix
                            />
                            <ReachFigure label="Tools on" value=tools_on_value />
                            <ReachFigure label="Ask first" value=ask_first_value />
                        </dl>

                        <section aria-label="Servers" class=SECTION>
                            <ul class="flex flex-col">
                                <For each=move || list.rows() key=|row| row.key.clone() let:row>
                                    <ServerItem
                                        fallback=row.item
                                        list=list
                                        presence=row.presence
                                        motion=motion
                                        pressed=pressed
                                        on_action=act
                                        on_reconnect=reconnect
                                    />
                                </For>
                            </ul>
                            <Show when=is_empty>
                                <div class=EMPTY>
                                    <p class="text-muted-foreground text-[13px]">
                                        "No server is connected, so the agent has no tools. Add one to give it something to work with."
                                    </p>
                                    <Button
                                        r#type="button"
                                        variant=ButtonVariant::Outline
                                        size=ButtonSize::Sm
                                        on_click=move |_| open_dialog.run(())
                                    >
                                        <PlusIcon />
                                        "Add server"
                                    </Button>
                                </div>
                            </Show>
                        </section>

                        <Badge variant=BadgeVariant::Secondary class="self-start">
                            "Illustrative tool lists"
                        </Badge>
                    </div>
                </div>

                <AddServerDialog
                    dialog=dialog
                    pressed=pressed
                    on_action=act
                    on_test=test
                    on_add=add_server
                    on_close=close_dialog
                />
                <LiveRegion message=message />
            </div>
        </ClockGate>
    }
}
