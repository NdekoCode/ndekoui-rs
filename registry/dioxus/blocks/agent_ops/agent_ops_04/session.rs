use crate::components::hooks::use_session::{SessionConfig, SessionStep, StepBy};

use super::data::{
    ADDED_SERVER_ID, Access, DEMO_ADDRESS, DEMO_ADDRESS_FIRST, DEMO_NAME, FOUND_TOOLS, Server,
    Tool, Transport, servers,
};

/// Restored is connected a moment ago: the row still shows the button that
/// did it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ConnectionStatus {
    Connected,
    Expired,
    Reconnecting,
    Restored,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ToolSetting {
    pub name: &'static str,
    pub is_enabled: bool,
    pub asks_first: bool,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ServerLive {
    pub status: ConnectionStatus,
    /// One setting per tool, in the server's order.
    pub tools: Vec<ToolSetting>,
}

/// A server and where it stands now.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ServerEntry {
    pub server: Server,
    pub live: ServerLive,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TestStatus {
    Idle,
    Testing,
    Connected,
    Failed,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DialogState {
    pub is_open: bool,
    pub name: String,
    pub address: String,
    pub transport: Transport,
    pub test: TestStatus,
    pub failure: Option<&'static str>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct McpState {
    pub servers: Vec<ServerEntry>,
    /// The server whose tools are unfolded.
    pub open_id: Option<String>,
    /// The server that asks, in its own row, whether it should be removed.
    pub removing_id: Option<String>,
    pub dialog: DialogState,
    added_count: u32,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum McpAction {
    Toggled(String),
    ToolEnabled {
        id: String,
        tool: &'static str,
        is_enabled: bool,
    },
    ToolAsks {
        id: String,
        tool: &'static str,
        asks_first: bool,
    },
    Reconnect(String),
    Reconnected(String),
    Settled(String),
    RemoveAsked(String),
    RemoveCancelled,
    Removed(String),
    DialogOpened,
    DialogClosed,
    Named(String),
    Addressed(String),
    Transport(Transport),
    Test,
    Tested,
    Added,
}

type Step = SessionStep<McpState, McpAction>;

/// A tool that writes asks first until a person decides otherwise.
fn setting_of(tool: &Tool) -> ToolSetting {
    ToolSetting {
        name: tool.name,
        is_enabled: true,
        asks_first: tool.access == Access::Write,
    }
}

fn live_of(server: &Server, status: ConnectionStatus) -> ServerLive {
    let tools = server.tools.iter().map(setting_of).collect();
    ServerLive { status, tools }
}

fn first_status_of(server: &Server) -> ConnectionStatus {
    if server.id == "linear" {
        return ConnectionStatus::Expired;
    }
    ConnectionStatus::Connected
}

fn entry_of(server: Server) -> ServerEntry {
    let status = first_status_of(&server);
    let live = live_of(&server, status);
    ServerEntry { server, live }
}

fn empty_dialog() -> DialogState {
    DialogState {
        is_open: false,
        name: String::new(),
        address: String::new(),
        transport: Transport::Remote,
        test: TestStatus::Idle,
        failure: None,
    }
}

fn initial() -> McpState {
    let entries = servers().into_iter().map(entry_of).collect();
    McpState {
        servers: entries,
        open_id: None,
        removing_id: None,
        dialog: empty_dialog(),
        added_count: 0,
    }
}

/// `https://`, then an address without spaces that ends in `/mcp`, with
/// or without a last slash.
fn is_remote_shape(address: &str) -> bool {
    let Some(rest) = address.strip_prefix("https://") else {
        return false;
    };
    let has_space = rest.chars().any(char::is_whitespace);
    if has_space {
        return false;
    }
    let path = rest.strip_suffix('/').unwrap_or(rest);
    let Some(host) = path.strip_suffix("/mcp") else {
        return false;
    };
    !host.is_empty()
}

/// What a test connection answers, read from the address alone: nothing
/// is called.
fn failure_of(dialog: &DialogState) -> Option<&'static str> {
    let address = dialog.address.trim();
    if dialog.transport == Transport::Local {
        if address.is_empty() {
            return Some("Enter the command that starts the server");
        }
        return None;
    }
    if !address.starts_with("https://") {
        return Some("A remote server needs an address that starts with https://");
    }
    if !is_remote_shape(address) {
        return Some("No MCP server answered at this address. Most remote servers end in /mcp");
    }
    None
}

pub fn enabled_count_of(live: &ServerLive) -> usize {
    let enabled = live.tools.iter().filter(|setting| setting.is_enabled);
    enabled.count()
}

fn with_live(state: &McpState, id: &str, change: impl Fn(&ServerLive) -> ServerLive) -> McpState {
    let mut next = state.clone();
    let found = next.servers.iter_mut().find(|entry| entry.server.id == id);
    let Some(entry) = found else {
        return next;
    };
    entry.live = change(&entry.live);
    next
}

fn with_tool(
    state: &McpState,
    id: &str,
    tool: &str,
    change: impl Fn(&ToolSetting) -> ToolSetting,
) -> McpState {
    with_live(state, id, |live| {
        let mut next = live.clone();
        let found = next.tools.iter_mut().find(|setting| setting.name == tool);
        if let Some(setting) = found {
            *setting = change(setting);
        }
        next
    })
}

fn with_status(
    state: &McpState,
    id: &str,
    from: ConnectionStatus,
    to: ConnectionStatus,
) -> McpState {
    with_live(state, id, |live| {
        if live.status != from {
            return live.clone();
        }
        ServerLive {
            status: to,
            tools: live.tools.clone(),
        }
    })
}

fn toggled(state: &McpState, id: &str) -> McpState {
    let is_open = state.open_id.as_deref() == Some(id);
    if is_open {
        return McpState {
            open_id: None,
            ..state.clone()
        };
    }
    McpState {
        open_id: Some(id.to_string()),
        ..state.clone()
    }
}

fn removed(state: &McpState, id: &str) -> McpState {
    let kept = state.servers.iter().filter(|entry| entry.server.id != id);
    let servers = kept.cloned().collect();
    let was_open = state.open_id.as_deref() == Some(id);
    let mut open_id = state.open_id.clone();
    if was_open {
        open_id = None;
    }
    McpState {
        servers,
        open_id,
        removing_id: None,
        ..state.clone()
    }
}

/// Changing a field makes the last test stale: Add waits for a new one.
fn edited(state: &McpState, change: impl Fn(&mut DialogState)) -> McpState {
    if state.dialog.test == TestStatus::Testing {
        return state.clone();
    }
    let mut next = state.clone();
    change(&mut next.dialog);
    next.dialog.test = TestStatus::Idle;
    next.dialog.failure = None;
    next
}

fn test(state: &McpState) -> McpState {
    let is_testing = state.dialog.test == TestStatus::Testing;
    let can_test = state.dialog.is_open && !is_testing;
    if !can_test {
        return state.clone();
    }
    let mut next = state.clone();
    next.dialog.test = TestStatus::Testing;
    next
}

fn tested(state: &McpState) -> McpState {
    if state.dialog.test != TestStatus::Testing {
        return state.clone();
    }
    let mut next = state.clone();
    let failure = failure_of(&state.dialog);
    if failure.is_some() {
        next.dialog.test = TestStatus::Failed;
        next.dialog.failure = failure;
        return next;
    }
    next.dialog.test = TestStatus::Connected;
    next
}

fn name_of(dialog: &DialogState) -> String {
    let trimmed = dialog.name.trim();
    if trimmed.is_empty() {
        return String::from("New server");
    }
    trimmed.to_string()
}

fn added(state: &McpState) -> McpState {
    if state.dialog.test != TestStatus::Connected {
        return state.clone();
    }
    let count = state.added_count + 1;
    let address = state.dialog.address.trim();
    let server = Server {
        id: format!("{ADDED_SERVER_ID}-{count}"),
        name: name_of(&state.dialog),
        transport: state.dialog.transport,
        brand: None,
        address: Some(address.to_string()),
        tools: &FOUND_TOOLS,
    };
    let live = live_of(&server, ConnectionStatus::Connected);
    let mut next = state.clone();
    next.servers.push(ServerEntry { server, live });
    next.dialog.is_open = false;
    next.added_count = count;
    next
}

fn dialog_opened(state: &McpState) -> McpState {
    let dialog = DialogState {
        is_open: true,
        ..empty_dialog()
    };
    McpState {
        dialog,
        ..state.clone()
    }
}

fn dialog_closed(state: &McpState) -> McpState {
    let mut next = state.clone();
    next.dialog.is_open = false;
    next
}

fn reducer(state: &McpState, action: &McpAction) -> McpState {
    match action {
        McpAction::Toggled(id) => toggled(state, id),
        McpAction::ToolEnabled {
            id,
            tool,
            is_enabled,
        } => with_tool(state, id, tool, |setting| ToolSetting {
            is_enabled: *is_enabled,
            ..*setting
        }),
        McpAction::ToolAsks {
            id,
            tool,
            asks_first,
        } => with_tool(state, id, tool, |setting| ToolSetting {
            asks_first: *asks_first,
            ..*setting
        }),
        McpAction::Reconnect(id) => with_status(
            state,
            id,
            ConnectionStatus::Expired,
            ConnectionStatus::Reconnecting,
        ),
        McpAction::Reconnected(id) => with_status(
            state,
            id,
            ConnectionStatus::Reconnecting,
            ConnectionStatus::Restored,
        ),
        McpAction::Settled(id) => with_status(
            state,
            id,
            ConnectionStatus::Restored,
            ConnectionStatus::Connected,
        ),
        McpAction::RemoveAsked(id) => McpState {
            removing_id: Some(id.clone()),
            ..state.clone()
        },
        McpAction::RemoveCancelled => McpState {
            removing_id: None,
            ..state.clone()
        },
        McpAction::Removed(id) => removed(state, id),
        McpAction::DialogOpened => dialog_opened(state),
        McpAction::DialogClosed => dialog_closed(state),
        McpAction::Named(text) => edited(state, |dialog| dialog.name = text.clone()),
        McpAction::Addressed(text) => edited(state, |dialog| dialog.address = text.clone()),
        McpAction::Transport(transport) => edited(state, |dialog| dialog.transport = *transport),
        McpAction::Test => test(state),
        McpAction::Tested => tested(state),
        McpAction::Added => added(state),
    }
}

const CHUNK: usize = 3;

fn delay_of_chunk(index: usize, start_after: f64) -> f64 {
    if index == 0 {
        return start_after;
    }
    70.0
}

/// The demonstration types from what the field holds to the full text, a
/// few characters at a time.
fn typing_steps(
    from: &str,
    to: &str,
    start_after: f64,
    write: fn(String) -> McpAction,
) -> Vec<Step> {
    let mut steps = Vec::new();
    let first = from.len() + CHUNK;
    let last = to.len() + CHUNK;
    for end in (first..last).step_by(CHUNK) {
        let kept = end.min(to.len());
        let text = to[..kept].to_string();
        let after = delay_of_chunk(steps.len(), start_after);
        let step = SessionStep::new(after, write(text)).by(StepBy::Demo);
        steps.push(step);
    }
    steps
}

/// How long a token takes to come back.
pub const RECONNECT_MS: u32 = 1500;

/// How long a restored row keeps its button before it settles.
pub const SETTLE_MS: u32 = 1600;

/// How long a test connection takes.
pub const TEST_MS: u32 = 1200;

const LOOP_AFTER_MS: f64 = 3600.0;

fn server_id(text: &str) -> String {
    text.to_string()
}

fn demo_step(after: f64, action: McpAction) -> Step {
    SessionStep::new(after, action).by(StepBy::Demo)
}

/// GitHub unfolds and lets one tool run without asking, Linear signs in
/// again, then a server is added: its first address fails the test, the
/// fixed one passes.
fn script() -> Vec<Step> {
    let comment_runs_alone = McpAction::ToolAsks {
        id: server_id("github"),
        tool: "comment_on_issue",
        asks_first: false,
    };
    let mut steps = vec![
        demo_step(1300.0, McpAction::Toggled(server_id("github"))).press("toggle-github"),
        demo_step(1500.0, comment_runs_alone),
        demo_step(1500.0, McpAction::Reconnect(server_id("linear"))).press("reconnect-linear"),
        SessionStep::new(
            f64::from(RECONNECT_MS),
            McpAction::Reconnected(server_id("linear")),
        ),
        SessionStep::new(
            f64::from(SETTLE_MS),
            McpAction::Settled(server_id("linear")),
        ),
        demo_step(600.0, McpAction::DialogOpened).press("add"),
    ];
    steps.extend(typing_steps("", DEMO_NAME, 800.0, McpAction::Named));
    steps.extend(typing_steps(
        "",
        DEMO_ADDRESS_FIRST,
        500.0,
        McpAction::Addressed,
    ));
    steps.push(demo_step(600.0, McpAction::Test).press("test"));
    steps.push(SessionStep::new(f64::from(TEST_MS), McpAction::Tested));
    steps.extend(typing_steps(
        DEMO_ADDRESS_FIRST,
        DEMO_ADDRESS,
        1700.0,
        McpAction::Addressed,
    ));
    steps.push(demo_step(600.0, McpAction::Test).press("test"));
    steps.push(SessionStep::new(f64::from(TEST_MS), McpAction::Tested));
    steps.push(demo_step(1700.0, McpAction::Added).press("confirm"));
    steps
}

/// Under reduced motion the first server shows its tools and one server
/// waits for a new token.
fn resting() -> McpState {
    McpState {
        open_id: Some(server_id("github")),
        ..initial()
    }
}

/// The MCP servers page's session.
pub fn session() -> SessionConfig<McpState, McpAction> {
    SessionConfig::new(reducer, initial(), resting(), script(), LOOP_AFTER_MS)
}
