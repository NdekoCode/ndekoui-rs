use leptos::ev;
use leptos::html::Div;
use leptos::prelude::*;
use ndekoui_leptos::icons::{ChevronDownIcon, LoaderIcon, RefreshCwIcon};
use ndekoui_leptos::{cn, use_id};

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

fn server_in(servers: &[ToolServer], id: &str) -> Option<ToolServer> {
    let server = servers.iter().find(|server| server.id == id);
    server.cloned()
}

fn server_ids_of(servers: &[ToolServer]) -> Vec<&'static str> {
    let ids = servers.iter().map(|server| server.id);
    ids.collect()
}

fn is_tool_on_in(server: &ToolServer, tool_id: &str) -> bool {
    let tool = server.tools.iter().find(|tool| tool.id == tool_id);
    tool.is_some_and(|tool| tool.is_on)
}

/// The mark of a server: its product's logo, or a mark drawn from its name.
#[component]
fn ServerMark(brand: Option<BrandSlug>, name: &'static str) -> impl IntoView {
    let Some(brand) = brand else {
        return view! { <CompanyMark seed=name size=CompanyMarkSize::Lg /> }.into_any();
    };
    view! { <BrandTile brand=brand size=BrandTileSize::Lg /> }.into_any()
}

/// The state of a server: a dot, or a spinner while it waits, and its word.
#[component]
fn StatusLine(server: Signal<ToolServer>) -> impl IntoView {
    let word = Signal::derive(move || server.with(status_word_of).to_string());
    let is_working = Signal::derive(move || server.with(|server| is_busy(server.status)));
    let working_key = Signal::derive(move || is_working.get().to_string());
    let dot_class = move || {
        let dot = server.with(|server| server.status.dot());
        cn(&["size-1.5 rounded-full", dot])
    };
    let mark = move || {
        if is_working.get() {
            return view! { <LoaderIcon class="size-3 animate-spin" /> }.into_any();
        }
        view! { <span aria-hidden="true" class=dot_class></span> }.into_any()
    };
    view! {
        <span class="text-muted-foreground flex items-center gap-1.5 text-xs">
            <Swap swap_key=working_key>{mark}</Swap>
            <Swap swap_key=word>{move || word.get()}</Swap>
        </span>
    }
}

/// How many tools a server lends, and how many are on once it is connected.
#[component]
fn ToolCount(server: Signal<ToolServer>) -> impl IntoView {
    let is_connected =
        Memo::new(move |_| server.with(|server| server.status == ServerStatus::Connected));
    let on_count = Signal::derive(move || server.with(on_count_of) as f64);
    let tools = move || server.with(|server| count_of(server.tools.len(), "tool", None));
    move || {
        if is_connected.get() {
            return view! {
                <span class="text-muted-foreground shrink-0 text-xs">
                    <MotionNumber value=on_count />
                    " of "
                    {tools}
                    " on"
                </span>
            }
            .into_any();
        }
        view! { <span class="text-muted-foreground shrink-0 text-xs tabular-nums">{tools}</span> }
            .into_any()
    }
}

/// The tools of a server, each with its calls and the switch that allows it.
#[component]
fn ToolRows(
    server: Signal<ToolServer>,
    on_tool_change: Callback<(&'static str, String, bool)>,
) -> impl IntoView {
    let first = server.get_untracked();
    let server_id = first.id;
    let label = format!("{} tools", first.name);
    let is_connected =
        Signal::derive(move || server.with(|server| server.status == ServerStatus::Connected));
    let rows = first.tools.into_iter().map(|tool| {
        let tool_id = tool.id.clone();
        let changed_id = tool.id.clone();
        let is_on = Signal::derive(move || server.with(|server| is_tool_on_in(server, &tool_id)));
        let name_class = move || {
            let tone = tool_tone_of(is_connected.get(), is_on.get());
            cn(&[
                "min-w-0 flex-1 truncate font-mono text-xs transition-opacity duration-200",
                tone,
            ])
        };
        let calls = count_of(tool.calls, "call", None);
        let allow_label = format!("Allow {}", tool.name);
        let is_disabled = Signal::derive(move || !is_connected.get());
        let change = Callback::new(move |is_on: bool| {
            on_tool_change.run((server_id, changed_id.clone(), is_on));
        });
        view! {
            <li class="flex min-h-9 items-center gap-3">
                <span class=name_class>{tool.name}</span>
                <span class="text-muted-foreground shrink-0 text-xs tabular-nums">{calls}</span>
                <Switch
                    checked=is_on
                    disabled=is_disabled
                    attr:aria-label=allow_label
                    on_checked_change=change
                />
            </li>
        }
    });
    let rows = rows.collect_view();
    view! {
        <ul aria-label=label class="flex flex-col">
            {rows}
        </ul>
    }
}

/// What the drawer of a server says above its tools.
#[component]
fn DrawerNote(server: Signal<ToolServer>) -> impl IntoView {
    move || {
        let failure = server.with(|server| {
            let is_failed = server.status == ServerStatus::Failed;
            is_failed.then(|| server.failure.unwrap_or_default())
        });
        if let Some(failure) = failure {
            return view! { <p class="text-destructive-ink text-xs leading-5">{failure}</p> }
                .into_any();
        }
        let note = server.with(drawer_note_of);
        view! { <p class="text-muted-foreground text-xs leading-5">{note}</p> }.into_any()
    }
}

/// A server of the list: its row opens the drawer of its tools, and a
/// button signs in again or retries when it needs to.
#[component]
fn ServerRow(
    server: Signal<ToolServer>,
    is_open: Signal<bool>,
    is_pressed: Signal<bool>,
    is_action_pressed: Signal<bool>,
    on_toggle: Callback<&'static str>,
    on_tool_change: Callback<(&'static str, String, bool)>,
    on_reconnect: Callback<&'static str>,
) -> impl IntoView {
    let drawer_id = use_id();
    let first = server.get_untracked();
    let server_id = first.id;
    let server_name = first.name;
    let action_label = Signal::derive(move || server.with(|server| action_label_of(server.status)));
    let data_status = move || server.with(|server| server.status.name());
    let row_class = move || {
        let surface = surface_of(is_open.get());
        cn(&["rounded-lg transition-colors duration-200", surface])
    };
    let button_class = move || {
        let pressed = pressed_quiet_of(is_pressed.get());
        cn(&[
            "focus-visible:ring-ring/25 hover:bg-foreground/[0.03] flex min-h-12 min-w-0 flex-1 basis-56 cursor-pointer items-center gap-3 rounded-lg px-2 py-2 text-start transition-[background-color,scale] outline-none focus-visible:ring-[3px]",
            pressed,
        ])
    };
    let chevron_class = Signal::derive(move || {
        let turn = chevron_turn_of(is_open.get());
        cn(&[
            "text-muted-foreground size-4 shrink-0 transition-transform duration-200 ease-(--ease-out-strong)",
            turn,
        ])
    });

    let action_class =
        Signal::derive(move || pressed_quiet_of(is_action_pressed.get()).to_string());
    let expanded = move || is_open.get().to_string();
    let controls = drawer_id.clone();
    let action = move || {
        let label = action_label.get()?;
        let aria_label = format!("{label} {server_name}");
        let view = view! {
            <Button
                r#type="button"
                variant=ButtonVariant::Outline
                size=ButtonSize::Sm
                on_click=move |_: ev::MouseEvent| on_reconnect.run(server_id)
                attr:aria-label=aria_label
                class=action_class
            >
                <RefreshCwIcon />
                {label}
            </Button>
        };
        Some(view)
    };
    view! {
        <li data-status=data_status class=row_class>
            <div class="flex flex-wrap items-center gap-x-2 gap-y-1 ps-1 pe-2">
                <button
                    type="button"
                    aria-expanded=expanded
                    aria-controls=controls
                    on:click=move |_| on_toggle.run(server_id)
                    class=button_class
                >
                    <ServerMark brand=first.brand name=server_name />
                    <span class="flex min-w-0 flex-1 flex-col">
                        <span class="truncate text-[13px] font-medium">{server_name}</span>
                        <StatusLine server=server />
                    </span>
                    <ToolCount server=server />
                    <ChevronDownIcon class=chevron_class />
                </button>
                {action}
            </div>
            <Fold open=is_open id=drawer_id>
                <div class="flex flex-col gap-1 px-3 ps-[3.75rem] pt-1 pb-3">
                    <DrawerNote server=server />
                    <ToolRows server=server on_tool_change=on_tool_change />
                </div>
            </Fold>
        </li>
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
pub fn Agent13() -> impl IntoView {
    let timeouts = use_timeouts();
    let session = use_session::<Div, _, _>(session_config());
    let state = session.state;
    let act = session.act;
    let pressed = session.pressed;
    let is_autoplaying = session.is_autoplaying;
    let is_finished = session.is_finished;
    let restart = session.restart;
    let servers = Signal::derive(move || state.with(|state| state.servers.clone()));
    let open_id = Signal::derive(move || state.with(|state| state.open_id));
    let can_replay = Signal::derive(move || {
        let has_signed_in =
            state.with(|state| state.servers.iter().any(|server| server.is_signed_in));
        let is_script_over = is_finished.get();
        let is_person_left = !is_autoplaying.get();
        let is_settled = is_script_over && is_person_left;
        has_signed_in && is_settled
    });
    let spoken = Signal::derive(move || {
        let announcement = state.with(announcement_of);
        spoken_unless(is_autoplaying.get(), &announcement).to_string()
    });
    let change_open = Callback::new(move |server_id: Option<&'static str>| {
        act.run(ServersAction::Open(server_id))
    });
    let change_tool = Callback::new(
        move |(server_id, tool_id, is_on): (&'static str, String, bool)| {
            act.run(ServersAction::Tool {
                server_id,
                tool_id,
                is_on,
            });
        },
    );
    let reconnect = Callback::new(move |server_id: &'static str| {
        act.run(ServersAction::Reconnect(server_id));
        timeouts.schedule(
            move || act.run(ServersAction::Settle(server_id)),
            SIGN_IN_MS as u64,
        );
    });
    let replay = Callback::new(move |()| {
        timeouts.clear_all();
        restart.run(());
    });
    use_kept_height(session.node_ref);
    view! {
        <div node_ref=session.node_ref class="flex min-h-[28rem] w-full max-w-[32rem] flex-col gap-2">
            <ClockGate is_active=session.is_in_view>
                <ToolServers
                    servers=servers
                    open_id=open_id
                    on_open_change=change_open
                    on_tool_change=change_tool
                    on_reconnect=reconnect
                    pressed_key=pressed
                />
            </ClockGate>
            <div class="flex h-7 items-center justify-end">
                <ReplayButton is_shown=can_replay on_replay=replay />
            </div>
            <LiveRegion message=spoken />
        </div>
    }
}

/// The servers an agent takes its tools from, each a row that opens the
/// drawer of its tools.
#[component]
fn ToolServers(
    #[prop(into)] servers: Signal<Vec<ToolServer>>,
    /// The server whose tools show, or none when every drawer is closed.
    #[prop(into)]
    open_id: Signal<Option<&'static str>>,
    #[prop(into)] on_open_change: Callback<Option<&'static str>>,
    #[prop(into)] on_tool_change: Callback<(&'static str, String, bool)>,
    /// Reconnect for a server that needs signing in, Retry for one that
    /// failed.
    #[prop(into)]
    on_reconnect: Callback<&'static str>,
    /// The control a demonstration holds down: `row:github`,
    /// `reconnect:notion`.
    #[prop(into, optional)]
    pressed_key: Signal<Option<&'static str>>,
    #[prop(into, optional)] class: MaybeProp<String>,
) -> impl IntoView {
    let toggle = Callback::new(move |server_id: &'static str| {
        let is_open = open_id.get_untracked() == Some(server_id);
        if is_open {
            on_open_change.run(None);
            return;
        }
        on_open_change.run(Some(server_id));
    });
    let classes = move || {
        let caller_class = class.get();
        let caller_classes = caller_class.unwrap_or_default();
        cn(&[
            "bg-card hairline-ring ring-border rounded-xl p-2 shadow-[0_1px_2px_rgb(0_0_0/0.04)]",
            &caller_classes,
        ])
    };
    let ids = Memo::new(move |_| servers.with(|all| server_ids_of(all)));
    let rows = move || {
        let rows = ids.get().into_iter().map(|id| {
            let server = Signal::derive(move || {
                let found = servers.with(|all| server_in(all, id));
                found.unwrap_or_else(|| missing_server(id))
            });
            let row_key = format!("row:{id}");
            let action_key = format!("reconnect:{id}");
            let is_open = Signal::derive(move || open_id.get() == Some(id));
            let is_pressed = Signal::derive(move || pressed_key.get() == Some(row_key.as_str()));
            let is_action_pressed =
                Signal::derive(move || pressed_key.get() == Some(action_key.as_str()));
            view! {
                <ServerRow
                    server=server
                    is_open=is_open
                    is_pressed=is_pressed
                    is_action_pressed=is_action_pressed
                    on_toggle=toggle
                    on_tool_change=on_tool_change
                    on_reconnect=on_reconnect
                />
            }
        });
        rows.collect_view()
    };
    view! {
        <section aria-label="Tool servers" class=classes>
            <ul class="flex flex-col gap-1">{rows}</ul>
        </section>
    }
}

/// A server the list no longer holds: a failed one with no tools.
fn missing_server(id: &'static str) -> ToolServer {
    ToolServer {
        id,
        name: "",
        brand: None,
        status: ServerStatus::Failed,
        is_signed_in: false,
        failure: None,
        tools: Vec::new(),
    }
}
