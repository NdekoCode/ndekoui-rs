use dioxus::prelude::*;
use ndekoui_dioxus::icons::{ChevronDownIcon, LoaderIcon, RefreshCwIcon};
use ndekoui_dioxus::{cn, use_id};

use crate::components::core::motion_number::MotionNumber;
use crate::components::hooks::use_kept_height::use_kept_height;
use crate::components::hooks::use_session::{SessionConfig, SessionStep, StepBy, use_session};
use crate::components::hooks::use_timeouts::use_timeouts;
use crate::components::lib::brand_logos::BrandSlug;
use crate::components::lib::demonstration::{pressed_quiet_of, spoken_unless};
use crate::components::lib::run_session::resting_of;
use crate::components::lib::words::count_of;
use crate::components::ui::brand_tile::{BrandTile, BrandTileSize};
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::chat_motion::{Fold, Swap};
use crate::components::ui::company_mark::{CompanyMark, CompanyMarkSize};
use crate::components::ui::live_duration::ClockGate;
use crate::components::ui::live_region::LiveRegion;
use crate::components::ui::replay_button::ReplayButton;
use crate::components::ui::switch::Switch;

const SIGN_IN_MS: f64 = 1600.0;

const LOOP_AFTER_MS: f64 = 3000.0;

const PULL_REQUEST_TOOL: &str = "github-create_pull_request";

/// Where a tool server stands.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ServerStatus {
    Connected,
    NeedsSignIn,
    Asking,
    Connecting,
    Failed,
}

impl ServerStatus {
    const fn name(self) -> &'static str {
        match self {
            Self::Connected => "connected",
            Self::NeedsSignIn => "needs-sign-in",
            Self::Asking => "asking",
            Self::Connecting => "connecting",
            Self::Failed => "failed",
        }
    }

    const fn word(self) -> &'static str {
        match self {
            Self::Connected => "Connected",
            Self::NeedsSignIn => "Needs sign-in",
            Self::Asking => "Asking for sign-in",
            Self::Connecting => "Connecting",
            Self::Failed => "Failed",
        }
    }

    const fn dot(self) -> &'static str {
        match self {
            Self::Connected => "bg-success",
            Self::NeedsSignIn => "bg-warning",
            Self::Asking => "bg-info",
            Self::Connecting => "bg-info",
            Self::Failed => "bg-destructive",
        }
    }
}

/// A tool of a server.
#[derive(Clone, Debug, PartialEq)]
pub struct ServerTool {
    pub id: String,
    pub name: &'static str,
    /// How many times the agent called it this week.
    pub calls: usize,
    pub is_on: bool,
}

/// A server that lends the agent its tools.
#[derive(Clone, Debug, PartialEq)]
pub struct ToolServer {
    pub id: &'static str,
    pub name: &'static str,
    /// A known product wears its real mark. Without one, the server wears a
    /// mark drawn from its name.
    pub brand: Option<BrandSlug>,
    pub status: ServerStatus,
    /// True for the moment after a sign-in went through: the status says
    /// "Signed in".
    pub is_signed_in: bool,
    pub failure: Option<&'static str>,
    pub tools: Vec<ServerTool>,
}

fn chevron_turn_of(is_open: bool) -> &'static str {
    if is_open {
        return "rotate-180";
    }
    "rotate-0"
}

fn status_word_of(server: &ToolServer) -> &'static str {
    let is_connected = server.status == ServerStatus::Connected;
    if is_connected && server.is_signed_in {
        return "Signed in";
    }
    server.status.word()
}

fn action_label_of(status: ServerStatus) -> Option<&'static str> {
    if status == ServerStatus::NeedsSignIn {
        return Some("Reconnect");
    }
    if status == ServerStatus::Failed {
        return Some("Retry");
    }
    None
}

fn is_busy(status: ServerStatus) -> bool {
    let is_asking = status == ServerStatus::Asking;
    let is_connecting = status == ServerStatus::Connecting;
    is_asking || is_connecting
}

fn on_count_of(server: &ToolServer) -> usize {
    let on = server.tools.iter().filter(|tool| tool.is_on);
    on.count()
}

fn tool_tone_of(is_connected: bool, is_on: bool) -> &'static str {
    if !is_connected {
        return "opacity-50";
    }
    if !is_on {
        return "opacity-60";
    }
    "opacity-100"
}

fn surface_of(is_open: bool) -> &'static str {
    if is_open {
        return "bg-foreground/[0.04] dark:bg-foreground/[0.06]";
    }
    "bg-transparent"
}

fn drawer_note_of(server: &ToolServer) -> String {
    if server.status == ServerStatus::NeedsSignIn {
        return format!(
            "Sign in to {} so the agent can use these tools.",
            server.name
        );
    }
    if is_busy(server.status) {
        return format!("Waiting for {} to answer.", server.name);
    }
    "The agent only calls the tools that are on.".to_string()
}

fn tool_name_class_of(is_connected: bool, is_on: bool) -> String {
    let tone = tool_tone_of(is_connected, is_on);
    cn(&[
        "min-w-0 flex-1 truncate font-mono text-xs transition-opacity duration-200",
        tone,
    ])
}

/// Whether the demonstration holds down the control `prefix:id`.
fn is_pressed_key(pressed_key: Option<&str>, prefix: &str, id: &str) -> bool {
    let key = format!("{prefix}:{id}");
    pressed_key == Some(key.as_str())
}

/// The mark of a server: its product's logo, or a mark drawn from its name.
#[component]
fn ServerMark(brand: Option<BrandSlug>, name: &'static str) -> Element {
    let Some(brand) = brand else {
        return rsx! {
            CompanyMark { seed: name, size: CompanyMarkSize::Lg }
        };
    };
    rsx! {
        BrandTile { brand, size: BrandTileSize::Lg }
    }
}

/// The state of a server: a dot, or a spinner while it waits, and its word.
#[component]
fn StatusLine(server: ToolServer) -> Element {
    let word = status_word_of(&server);
    let is_working = is_busy(server.status);
    let dot_class = cn(&["size-1.5 rounded-full", server.status.dot()]);
    rsx! {
        span { class: "text-muted-foreground flex items-center gap-1.5 text-xs",
            Swap { swap_key: is_working.to_string(),
                if is_working {
                    LoaderIcon { class: "size-3 animate-spin" }
                } else {
                    span { "aria-hidden": "true", class: dot_class }
                }
            }
            Swap { swap_key: word, "{word}" }
        }
    }
}

/// How many tools a server lends, and how many are on once it is connected.
#[component]
fn ToolCount(server: ToolServer) -> Element {
    let tools = count_of(server.tools.len(), "tool", None);
    let is_connected = server.status == ServerStatus::Connected;
    if !is_connected {
        return rsx! {
            span { class: "text-muted-foreground shrink-0 text-xs tabular-nums", "{tools}" }
        };
    }
    let on_count = on_count_of(&server) as f64;
    rsx! {
        span { class: "text-muted-foreground shrink-0 text-xs",
            MotionNumber { value: on_count }
            " of "
            "{tools}"
            " on"
        }
    }
}

/// The tools of a server, each with its calls and the switch that allows it.
#[component]
fn ToolRows(
    server: ToolServer,
    on_tool_change: EventHandler<(&'static str, String, bool)>,
) -> Element {
    let is_connected = server.status == ServerStatus::Connected;
    let server_id = server.id;
    let label = format!("{} tools", server.name);
    rsx! {
        ul { "aria-label": label, class: "flex flex-col",
            for tool in server.tools {
                li {
                    key: "{tool.id}",
                    class: "flex min-h-9 items-center gap-3",
                    span { class: tool_name_class_of(is_connected, tool.is_on), "{tool.name}" }
                    span { class: "text-muted-foreground shrink-0 text-xs tabular-nums",
                        {count_of(tool.calls, "call", None)}
                    }
                    Switch {
                        checked: tool.is_on,
                        disabled: !is_connected,
                        "aria-label": format!("Allow {}", tool.name),
                        on_checked_change: {
                            let tool_id = tool.id.clone();
                            move |is_on: bool| on_tool_change.call((server_id, tool_id.clone(), is_on))
                        },
                    }
                }
            }
        }
    }
}

/// What the drawer of a server says above its tools.
#[component]
fn DrawerNote(server: ToolServer) -> Element {
    let is_failed = server.status == ServerStatus::Failed;
    if is_failed {
        let failure = server.failure.unwrap_or_default();
        return rsx! {
            p { class: "text-destructive-ink text-xs leading-5", "{failure}" }
        };
    }
    let note = drawer_note_of(&server);
    rsx! {
        p { class: "text-muted-foreground text-xs leading-5", "{note}" }
    }
}

/// A server of the list: its row opens the drawer of its tools, and a
/// button signs in again or retries when it needs to.
#[component]
fn ServerRow(
    server: ToolServer,
    is_open: bool,
    is_pressed: bool,
    is_action_pressed: bool,
    on_toggle: EventHandler<&'static str>,
    on_tool_change: EventHandler<(&'static str, String, bool)>,
    on_reconnect: EventHandler<&'static str>,
) -> Element {
    let drawer_id = use_id();
    let server_id = server.id;
    let action_label = action_label_of(server.status);
    let row_class = cn(&[
        "rounded-lg transition-colors duration-200",
        surface_of(is_open),
    ]);
    let button_class = cn(&[
        "focus-visible:ring-ring/25 hover:bg-foreground/[0.03] flex min-h-12 min-w-0 flex-1 basis-56 cursor-pointer items-center gap-3 rounded-lg px-2 py-2 text-start transition-[background-color,scale] outline-none focus-visible:ring-[3px]",
        pressed_quiet_of(is_pressed),
    ]);
    let chevron_class = cn(&[
        "text-muted-foreground size-4 shrink-0 transition-transform duration-200 ease-(--ease-out-strong)",
        chevron_turn_of(is_open),
    ]);
    rsx! {
        li { "data-status": server.status.name(), class: row_class,
            div { class: "flex flex-wrap items-center gap-x-2 gap-y-1 ps-1 pe-2",
                button {
                    r#type: "button",
                    "aria-expanded": "{is_open}",
                    "aria-controls": "{drawer_id}",
                    onclick: move |_| on_toggle.call(server_id),
                    class: button_class,
                    ServerMark { brand: server.brand, name: server.name }
                    span { class: "flex min-w-0 flex-1 flex-col",
                        span { class: "truncate text-[13px] font-medium", "{server.name}" }
                        StatusLine { server: server.clone() }
                    }
                    ToolCount { server: server.clone() }
                    ChevronDownIcon { class: chevron_class }
                }
                if let Some(label) = action_label {
                    Button {
                        r#type: "button",
                        variant: ButtonVariant::Outline,
                        size: ButtonSize::Sm,
                        onclick: move |_: MouseEvent| on_reconnect.call(server_id),
                        "aria-label": format!("{label} {}", server.name),
                        class: pressed_quiet_of(is_action_pressed),
                        RefreshCwIcon {}
                        "{label}"
                    }
                }
            }
            Fold { open: is_open, id: drawer_id.clone(),
                div { class: "flex flex-col gap-1 px-3 ps-[3.75rem] pt-1 pb-3",
                    DrawerNote { server: server.clone() }
                    ToolRows { server: server.clone(), on_tool_change }
                }
            }
        }
    }
}

fn tools_of(names: &[(&'static str, usize)], id_prefix: &str) -> Vec<ServerTool> {
    let tools = names.iter().map(|(name, calls)| ServerTool {
        id: format!("{id_prefix}-{name}"),
        name,
        calls: *calls,
        is_on: true,
    });
    tools.collect()
}

fn servers() -> Vec<ToolServer> {
    vec![
        ToolServer {
            id: "github",
            name: "GitHub",
            brand: Some(BrandSlug::GitHub),
            status: ServerStatus::Connected,
            is_signed_in: false,
            failure: None,
            tools: tools_of(
                &[
                    ("search_issues", 18),
                    ("read_file", 41),
                    ("list_commits", 7),
                    ("create_pull_request", 3),
                    ("add_comment", 5),
                ],
                "github",
            ),
        },
        ToolServer {
            id: "notion",
            name: "Notion",
            brand: Some(BrandSlug::Notion),
            status: ServerStatus::NeedsSignIn,
            is_signed_in: false,
            failure: None,
            tools: tools_of(
                &[
                    ("search_pages", 12),
                    ("read_page", 9),
                    ("create_page", 4),
                    ("query_database", 6),
                ],
                "notion",
            ),
        },
        ToolServer {
            id: "postgres",
            name: "Postgres",
            brand: Some(BrandSlug::PostgreSql),
            status: ServerStatus::Connected,
            is_signed_in: false,
            failure: None,
            tools: tools_of(
                &[
                    ("run_query", 26),
                    ("list_tables", 9),
                    ("describe_table", 14),
                ],
                "postgres",
            ),
        },
        ToolServer {
            id: "brightmoor",
            name: "Brightmoor ERP",
            brand: None,
            status: ServerStatus::Failed,
            is_signed_in: false,
            failure: Some("The server did not answer within 10 seconds."),
            tools: tools_of(&[("get_invoice", 8), ("list_orders", 2)], "brightmoor"),
        },
    ]
}

/// The servers and the one whose drawer is open.
#[derive(Clone, Debug, PartialEq)]
struct ServersState {
    servers: Vec<ToolServer>,
    open_id: Option<&'static str>,
}

#[derive(Clone, Debug, PartialEq)]
enum ServersAction {
    Open(Option<&'static str>),
    Tool {
        server_id: &'static str,
        tool_id: String,
        is_on: bool,
    },
    Reconnect(&'static str),
    Settle(&'static str),
    Hold,
}

fn initial() -> ServersState {
    ServersState {
        servers: servers(),
        open_id: None,
    }
}

fn with_server(
    state: &ServersState,
    server_id: &str,
    change: impl Fn(&ToolServer) -> ToolServer,
) -> ServersState {
    let servers = state.servers.iter().map(|server| {
        if server.id == server_id {
            return change(server);
        }
        server.clone()
    });
    ServersState {
        servers: servers.collect(),
        open_id: state.open_id,
    }
}

fn with_tool(server: &ToolServer, tool_id: &str, is_on: bool) -> ToolServer {
    let tools = server.tools.iter().map(|tool| {
        if tool.id == tool_id {
            return ServerTool {
                is_on,
                ..tool.clone()
            };
        }
        tool.clone()
    });
    ToolServer {
        tools: tools.collect(),
        ..server.clone()
    }
}

fn asked_again(server: &ToolServer) -> ToolServer {
    if server.status == ServerStatus::NeedsSignIn {
        return ToolServer {
            status: ServerStatus::Asking,
            ..server.clone()
        };
    }
    if server.status == ServerStatus::Failed {
        return ToolServer {
            status: ServerStatus::Connecting,
            failure: None,
            ..server.clone()
        };
    }
    server.clone()
}

fn settled(server: &ToolServer) -> ToolServer {
    if server.status == ServerStatus::Asking {
        return ToolServer {
            status: ServerStatus::Connected,
            is_signed_in: true,
            ..server.clone()
        };
    }
    if server.status == ServerStatus::Connecting {
        return ToolServer {
            status: ServerStatus::Connected,
            ..server.clone()
        };
    }
    server.clone()
}

fn reducer(state: &ServersState, action: &ServersAction) -> ServersState {
    match action {
        ServersAction::Open(server_id) => ServersState {
            open_id: *server_id,
            ..state.clone()
        },
        ServersAction::Tool {
            server_id,
            tool_id,
            is_on,
        } => with_server(state, server_id, |server| {
            with_tool(server, tool_id, *is_on)
        }),
        ServersAction::Reconnect(server_id) => with_server(state, server_id, asked_again),
        ServersAction::Settle(server_id) => with_server(state, server_id, settled),
        ServersAction::Hold => state.clone(),
    }
}

fn script() -> Vec<SessionStep<ServersState, ServersAction>> {
    let pull_request_off = ServersAction::Tool {
        server_id: "github",
        tool_id: PULL_REQUEST_TOOL.to_string(),
        is_on: false,
    };
    vec![
        SessionStep::new(1600.0, ServersAction::Open(Some("github")))
            .by(StepBy::Demo)
            .press("row:github"),
        SessionStep::new(1700.0, pull_request_off).by(StepBy::Demo),
        SessionStep::new(1800.0, ServersAction::Open(Some("notion")))
            .by(StepBy::Demo)
            .press("row:notion"),
        SessionStep::new(1500.0, ServersAction::Reconnect("notion"))
            .by(StepBy::Demo)
            .press("reconnect:notion"),
        SessionStep::new(SIGN_IN_MS, ServersAction::Settle("notion")),
        SessionStep::new(3800.0, ServersAction::Hold),
    ]
}

fn session_config() -> SessionConfig<ServersState, ServersAction> {
    let first = initial();
    let steps = script();
    let resting = resting_of(first.clone(), &steps, |state, action, _| {
        reducer(state, action)
    });
    SessionConfig::new(reducer, first, resting, steps, LOOP_AFTER_MS)
}

fn announcement_of(state: &ServersState) -> String {
    let asking = state
        .servers
        .iter()
        .find(|server| server.status == ServerStatus::Asking);
    if let Some(asking) = asking {
        return format!("Asking {} for sign-in", asking.name);
    }
    let signed_in = state.servers.iter().find(|server| server.is_signed_in);
    if let Some(signed_in) = signed_in {
        return format!("Signed in to {}", signed_in.name);
    }
    String::new()
}

/// An agent's tool servers: open one to switch its tools, sign in again to
/// one that needs it, retry one that failed.
#[component]
pub fn Agent13() -> Element {
    let timeouts = use_timeouts();
    let session = use_session(session_config());
    let state = session.state();
    let is_autoplaying = session.is_autoplaying();
    let has_signed_in = state.servers.iter().any(|server| server.is_signed_in);
    let is_script_over = session.is_finished();
    let is_person_left = !is_autoplaying;
    let is_settled = is_script_over && is_person_left;
    let can_replay = has_signed_in && is_settled;
    let announcement = announcement_of(&state);
    let spoken = spoken_unless(is_autoplaying, &announcement).to_string();
    let reconnect = move |server_id: &'static str| {
        session.act(ServersAction::Reconnect(server_id));
        timeouts.schedule(
            move || session.act(ServersAction::Settle(server_id)),
            SIGN_IN_MS as u64,
        );
    };
    let replay = move |_: ()| {
        timeouts.clear_all();
        session.restart();
    };
    let kept = use_kept_height();
    rsx! {
        div {
            "data-ndekoui-autoplay": session.mark(),
            "data-ndekoui-kept-height": kept.mark(),
            onmounted: move |event| {
                session.on_mounted(event.clone());
                kept.on_mounted(event);
            },
            class: "flex min-h-[28rem] w-full max-w-[32rem] flex-col gap-2",
            ClockGate { is_active: session.is_in_view(),
                ToolServers {
                    servers: state.servers,
                    open_id: state.open_id,
                    on_open_change: move |server_id: Option<&'static str>| session.act(ServersAction::Open(server_id)),
                    on_tool_change: move |(server_id, tool_id, is_on): (&'static str, String, bool)| {
                        session
                            .act(ServersAction::Tool {
                                server_id,
                                tool_id,
                                is_on,
                            })
                    },
                    on_reconnect: reconnect,
                    pressed_key: session.pressed(),
                }
            }
            div { class: "flex h-7 items-center justify-end",
                ReplayButton { is_shown: can_replay, on_replay: replay }
            }
            LiveRegion { message: spoken }
        }
    }
}

/// The servers an agent takes its tools from, each a row that opens the
/// drawer of its tools.
#[component]
fn ToolServers(
    servers: Vec<ToolServer>,
    /// The server whose tools show, or none when every drawer is closed.
    open_id: Option<&'static str>,
    on_open_change: EventHandler<Option<&'static str>>,
    on_tool_change: EventHandler<(&'static str, String, bool)>,
    /// Reconnect for a server that needs signing in, Retry for one that
    /// failed.
    on_reconnect: EventHandler<&'static str>,
    /// The control a demonstration holds down: `row:github`,
    /// `reconnect:notion`.
    #[props(default)]
    pressed_key: Option<&'static str>,
    #[props(into)] class: Option<String>,
) -> Element {
    let toggle = move |server_id: &'static str| {
        let is_open = open_id == Some(server_id);
        if is_open {
            on_open_change.call(None);
            return;
        }
        on_open_change.call(Some(server_id));
    };
    let caller_classes = class.unwrap_or_default();
    let classes = cn(&[
        "bg-card hairline-ring ring-border rounded-xl p-2 shadow-[0_1px_2px_rgb(0_0_0/0.04)]",
        &caller_classes,
    ]);
    rsx! {
        section { "aria-label": "Tool servers", class: classes,
            ul { class: "flex flex-col gap-1",
                for server in servers {
                    ServerRow {
                        key: "{server.id}",
                        is_open: open_id == Some(server.id),
                        is_pressed: is_pressed_key(pressed_key, "row", server.id),
                        is_action_pressed: is_pressed_key(pressed_key, "reconnect", server.id),
                        server: server.clone(),
                        on_toggle: toggle,
                        on_tool_change,
                        on_reconnect,
                    }
                }
            }
        }
    }
}
