use gpui::{ClickEvent, Role};
use ndekoui_gpui::html;
use ndekoui_gpui::icons::{ChevronDownIcon, LoaderIcon, RefreshCwIcon};
use ndekoui_gpui::prelude::*;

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

    fn dot(self) -> Look {
        match self {
            Self::Connected => Look::new().bg(theme().success),
            Self::NeedsSignIn => Look::new().bg(theme().warning),
            Self::Asking => Look::new().bg(theme().info),
            Self::Connecting => Look::new().bg(theme().info),
            Self::Failed => Look::new().bg(theme().destructive),
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct ServerTool {
    pub id: String,
    pub name: &'static str,
    pub calls: usize,
    pub is_on: bool,
}

#[derive(Clone, Debug, PartialEq)]
pub struct ToolServer {
    pub id: &'static str,
    pub name: &'static str,
    pub brand: Option<BrandSlug>,
    pub status: ServerStatus,
    pub is_signed_in: bool,
    pub failure: Option<&'static str>,
    pub tools: Vec<ServerTool>,
}

fn chevron_turn_of(is_open: bool) -> Look {
    if is_open {
        return Look::new().rotate(180.0);
    }
    Look::new().rotate(0.0)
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

fn tool_tone_of(is_connected: bool, is_on: bool) -> Look {
    if !is_connected {
        return Look::new().opacity(0.5);
    }
    if !is_on {
        return Look::new().opacity(0.6);
    }
    Look::new().opacity(1.0)
}

fn surface_of(is_open: bool) -> Look {
    if is_open {
        return Look::new()
            .bg(theme().foreground.opacity(0.04))
            .dark(|look| look.bg(theme().foreground.opacity(0.06)));
    }
    Look::new().bg(transparent_black())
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

fn tool_name_look_of(is_connected: bool, is_on: bool) -> Look {
    let tone = tool_tone_of(is_connected, is_on);
    cn([
        Look::new()
            .min_w_0()
            .flex_1()
            .truncate()
            .font_family(MONO)
            .text_xs()
            .line_height(rems(1.0))
            .transition(Moves::OPACITY, 200, Curve::Default),
        tone,
    ])
}

fn is_pressed_key(pressed_key: Option<&str>, prefix: &str, id: &str) -> bool {
    let key = format!("{prefix}:{id}");
    pressed_key == Some(key.as_str())
}

struct ServerMark {
    key: Key,
    brand: Option<BrandSlug>,
    name: &'static str,
}

component!(ServerMark);

impl ServerMark {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            brand: None,
            name: "",
        }
    }

    pub fn brand(mut self, brand: BrandSlug) -> Self {
        self.brand = Some(brand);
        self
    }

    pub fn name(mut self, name: &'static str) -> Self {
        self.name = name;
        self
    }
}

impl RenderOnce for ServerMark {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { brand, name, .. } = self;

        let Some(brand) = brand else {
            return CompanyMark::new()
                .seed(name)
                .size(CompanyMarkSize::Lg)
                .into_any_element();
        };
        BrandTile::new()
            .brand(brand)
            .size(BrandTileSize::Lg)
            .into_any_element()
    }
}

struct StatusLine {
    key: Key,
    server: ToolServer,
}

component!(StatusLine);

impl StatusLine {
    #[track_caller]
    pub fn new(server: ToolServer) -> Self {
        Self {
            key: Key::here(),
            server,
        }
    }
}

impl RenderOnce for StatusLine {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { server, .. } = self;

        let word = status_word_of(&server);
        let is_working = is_busy(server.status);
        let dot_look = cn([Look::new().size_1p5().rounded_full(), server.status.dot()]);
        div()
            .look(
                Look::new()
                    .text_color(theme().muted_foreground)
                    .flex()
                    .items_center()
                    .gap_1p5()
                    .text_xs()
                    .line_height(rems(1.0)),
            )
            .child(
                Swap::new()
                    .swap_key(is_working.to_string())
                    .content(move || {
                        if is_working {
                            LoaderIcon::new()
                                .look(Look::new().size_3().animate(Animation::Spin))
                                .into_any_element()
                        } else {
                            div()
                                .look(dot_look.clone())
                                .data("aria-hidden", true)
                                .into_any_element()
                        }
                    }),
            )
            .child(Swap::new().swap_key(word).content(move || word))
    }
}

struct ToolCount {
    key: Key,
    server: ToolServer,
}

component!(ToolCount);

impl ToolCount {
    #[track_caller]
    pub fn new(server: ToolServer) -> Self {
        Self {
            key: Key::here(),
            server,
        }
    }
}

impl RenderOnce for ToolCount {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { server, .. } = self;

        let tools = count_of(server.tools.len(), "tool", None);
        let is_connected = server.status == ServerStatus::Connected;
        if !is_connected {
            return div()
                .look(
                    Look::new()
                        .text_color(theme().muted_foreground)
                        .flex_shrink_0()
                        .text_xs()
                        .line_height(rems(1.0))
                        .tabular(),
                )
                .child(tools)
                .into_any_element();
        }
        let on_count = on_count_of(&server) as f64;
        html::inline()
            .look(
                Look::new()
                    .text_color(theme().muted_foreground)
                    .flex_shrink_0()
                    .text_xs()
                    .line_height(rems(1.0)),
            )
            .child(MotionNumber::new().value(on_count))
            .child(format!(" of {tools} on"))
            .into_any_element()
    }
}

struct ToolRows {
    key: Key,
    server: ToolServer,
    on_tool_change: EventHandler<(&'static str, String, bool)>,
}

component!(ToolRows);

impl ToolRows {
    #[track_caller]
    pub fn new(server: ToolServer) -> Self {
        Self {
            key: Key::here(),
            server,
            on_tool_change: Callback::new(|_| {}),
        }
    }

    pub fn on_tool_change(
        mut self,
        on_tool_change: impl Fn((&'static str, String, bool)) + 'static,
    ) -> Self {
        self.on_tool_change = Callback::new(on_tool_change);
        self
    }
}

impl RenderOnce for ToolRows {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self {
            server,
            on_tool_change,
            ..
        } = self;

        let is_connected = server.status == ServerStatus::Connected;
        let server_id = server.id;
        let label = format!("{} tools", server.name);
        div()
            .look(Look::new().flex().flex_col())
            .role(Role::List)
            .aria_label(label)
            .children(server.tools.into_iter().map(|tool| {
                div()
                    .id(tool.id.clone())
                    .look(Look::new().flex().min_h_9().items_center().gap_3())
                    .child(
                        div()
                            .look(tool_name_look_of(is_connected, tool.is_on))
                            .child(tool.name),
                    )
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .text_color(theme().muted_foreground)
                                    .flex_shrink_0()
                                    .text_xs()
                                    .line_height(rems(1.0))
                                    .tabular(),
                            )
                            .child(count_of(tool.calls, "call", None)),
                    )
                    .child(
                        Switch::new()
                            .checked(tool.is_on)
                            .disabled(!is_connected)
                            .aria_label(format!("Allow {}", tool.name))
                            .on_checked_change({
                                let tool_id = tool.id.clone();
                                {
                                    let on_tool_change = on_tool_change.clone();
                                    let server_id = server_id;
                                    move |is_on: bool| {
                                        on_tool_change.call((server_id, tool_id.clone(), is_on))
                                    }
                                }
                            }),
                    )
            }))
    }
}

struct DrawerNote {
    key: Key,
    server: ToolServer,
}

component!(DrawerNote);

impl DrawerNote {
    #[track_caller]
    pub fn new(server: ToolServer) -> Self {
        Self {
            key: Key::here(),
            server,
        }
    }
}

impl RenderOnce for DrawerNote {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { server, .. } = self;

        let is_failed = server.status == ServerStatus::Failed;
        if is_failed {
            let failure = server.failure.unwrap_or_default();
            return div()
                .look(
                    Look::new()
                        .text_color(theme().destructive_ink)
                        .text_xs()
                        .line_height(rems(1.25)),
                )
                .child(failure)
                .into_any_element();
        }
        let note = drawer_note_of(&server);
        div()
            .look(
                Look::new()
                    .text_color(theme().muted_foreground)
                    .text_xs()
                    .line_height(rems(1.25)),
            )
            .child(note)
            .into_any_element()
    }
}

struct ServerRow {
    key: Key,
    server: ToolServer,
    is_open: bool,
    is_pressed: bool,
    is_action_pressed: bool,
    on_toggle: EventHandler<&'static str>,
    on_tool_change: EventHandler<(&'static str, String, bool)>,
    on_reconnect: EventHandler<&'static str>,
}

component!(ServerRow);

impl ServerRow {
    #[track_caller]
    pub fn new(server: ToolServer) -> Self {
        Self {
            key: Key::here(),
            server,
            is_open: false,
            is_pressed: false,
            is_action_pressed: false,
            on_toggle: Callback::new(|_| {}),
            on_tool_change: Callback::new(|_| {}),
            on_reconnect: Callback::new(|_| {}),
        }
    }

    pub fn is_open(mut self, is_open: bool) -> Self {
        self.is_open = is_open;
        self
    }

    pub fn is_pressed(mut self, is_pressed: bool) -> Self {
        self.is_pressed = is_pressed;
        self
    }

    pub fn is_action_pressed(mut self, is_action_pressed: bool) -> Self {
        self.is_action_pressed = is_action_pressed;
        self
    }

    pub fn on_toggle(mut self, on_toggle: impl Fn(&'static str) + 'static) -> Self {
        self.on_toggle = Callback::new(on_toggle);
        self
    }

    pub fn on_tool_change(
        mut self,
        on_tool_change: impl Fn((&'static str, String, bool)) + 'static,
    ) -> Self {
        self.on_tool_change = Callback::new(on_tool_change);
        self
    }

    pub fn on_reconnect(mut self, on_reconnect: impl Fn(&'static str) + 'static) -> Self {
        self.on_reconnect = Callback::new(on_reconnect);
        self
    }
}

impl RenderOnce for ServerRow {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            server,
            is_open,
            is_pressed,
            is_action_pressed,
            on_toggle,
            on_tool_change,
            on_reconnect,
            ..
        } = self;

        let drawer_id = use_id(window, cx);
        let server_id = server.id;
        let action_label = action_label_of(server.status);
        let row_look = cn([
            Look::new()
                .rounded(theme().radius_lg)
                .transition(Moves::COLORS, 200, Curve::Default),
            surface_of(is_open),
        ]);
        let button_look = cn([
            Look::new()
                .flex()
                .min_h_12()
                .min_w_0()
                .flex_1()
                .flex_basis(rems(14.0))
                .cursor_pointer()
                .items_center()
                .gap_3()
                .rounded(theme().radius_lg)
                .px_2()
                .py_2()
                .text_left()
                .transition(Moves::COLORS | Moves::MOVE, 150, Curve::Default)
                .hover(|look| look.bg(theme().foreground.opacity(0.03)))
                .focus_visible(|look| look.ring(px(3.0), theme().ring.opacity(0.25))),
            pressed_quiet_of(is_pressed),
        ]);
        let chevron_look = cn([
            Look::new()
                .text_color(theme().muted_foreground)
                .size_4()
                .flex_shrink_0()
                .transition(Moves::MOVE, 200, Curve::OutStrong),
            chevron_turn_of(is_open),
        ]);
        div()
            .look(row_look)
            .child(
                div()
                    .look(
                        Look::new()
                            .flex()
                            .flex_wrap()
                            .items_center()
                            .gap_x_2()
                            .gap_y_1()
                            .pl_1()
                            .pr_2(),
                    )
                    .child(
                        html::button()
                            .look(button_look)
                            .aria_expanded(is_open)
                            .on_click({
                                let server_id = server_id;
                                move |_| on_toggle.call(server_id)
                            })
                            .child(
                                ServerMark::new()
                                    .when_some(server.brand, |parent, brand| parent.brand(brand))
                                    .name(server.name),
                            )
                            .child(
                                div()
                                    .look(Look::new().flex().min_w_0().flex_1().flex_col())
                                    .child(
                                        div()
                                            .look(
                                                Look::new()
                                                    .truncate()
                                                    .text_size(px(13.0))
                                                    .font_weight(FontWeight::MEDIUM),
                                            )
                                            .child(server.name),
                                    )
                                    .child(StatusLine::new(server.clone())),
                            )
                            .child(ToolCount::new(server.clone()))
                            .child(ChevronDownIcon::new().look(chevron_look)),
                    )
                    .when_some(action_label, |parent, label| {
                        parent.child(
                            Button::new()
                                .look(pressed_quiet_of(is_action_pressed))
                                .r#type("button")
                                .variant(ButtonVariant::Outline)
                                .size(ButtonSize::Sm)
                                .on_click(move |_: ClickEvent| on_reconnect.call(server_id))
                                .aria_label(format!("{label} {}", server.name))
                                .child(RefreshCwIcon::new())
                                .child(label),
                        )
                    }),
            )
            .child(
                Fold::new().open(is_open).id(drawer_id.clone()).child(
                    div()
                        .look(
                            Look::new()
                                .flex()
                                .flex_col()
                                .gap_1()
                                .px_3()
                                .pl(rems(3.75))
                                .pt_1()
                                .pb_3(),
                        )
                        .child(DrawerNote::new(server.clone()))
                        .child(
                            ToolRows::new(server.clone())
                                .on_tool_change(move |event| on_tool_change.call(event)),
                        ),
                ),
            )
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

pub struct Agent13 {
    key: Key,
}

component!(Agent13);
ndekoui_gpui::default_new!(Agent13);

#[allow(dead_code)]
impl Agent13 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Agent13 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let timeouts = use_timeouts(window, cx);
        let session = use_session(window, cx, session_config());
        let state = session.state();
        let is_autoplaying = session.is_autoplaying();
        let has_signed_in = state.servers.iter().any(|server| server.is_signed_in);
        let is_script_over = session.is_finished();
        let is_person_left = !is_autoplaying;
        let is_settled = is_script_over && is_person_left;
        let can_replay = has_signed_in && is_settled;
        let announcement = announcement_of(&state);
        let spoken = spoken_unless(is_autoplaying, &announcement).to_string();
        let reconnect = {
            let session = session.clone();
            let timeouts = timeouts.clone();
            move |server_id: &'static str| {
                session.act(ServersAction::Reconnect(server_id));
                timeouts.schedule(
                    {
                        let session = session.clone();
                        move || session.act(ServersAction::Settle(server_id))
                    },
                    SIGN_IN_MS as u64,
                );
            }
        };
        let replay = {
            let session = session.clone();
            move |_: ()| {
                timeouts.clear_all();
                session.restart();
            }
        };
        let kept = use_kept_height(window, cx);
        div()
            .look(cn([
                Look::new().min_h(kept.min_height()),
                Look::new()
                    .flex()
                    .min_h(rems(28.0))
                    .w_full()
                    .max_w(rems(32.0))
                    .flex_col()
                    .gap_2(),
            ]))
            .child(
                ClockGate::new().is_active(session.is_in_view()).child(
                    ToolServers::new(state.servers)
                        .when_some(state.open_id, |parent, open_id| parent.open_id(open_id))
                        .on_open_change({
                            let session = session.clone();
                            move |server_id: Option<&'static str>| {
                                session.act(ServersAction::Open(server_id))
                            }
                        })
                        .on_tool_change({
                            let session = session.clone();
                            move |(server_id, tool_id, is_on): (&'static str, String, bool)| {
                                session.act(ServersAction::Tool {
                                    server_id,
                                    tool_id,
                                    is_on,
                                })
                            }
                        })
                        .on_reconnect(reconnect)
                        .when_some(session.pressed(), |parent, pressed_key| {
                            parent.pressed_key(pressed_key)
                        }),
                ),
            )
            .child(
                div()
                    .look(Look::new().flex().h_7().items_center().justify_end())
                    .child(ReplayButton::new().is_shown(can_replay).on_replay(replay)),
            )
            .child(LiveRegion::new().message(spoken))
            .child(session.probe())
            .child(kept.probe())
    }
}

struct ToolServers {
    key: Key,
    servers: Vec<ToolServer>,
    open_id: Option<&'static str>,
    on_open_change: EventHandler<Option<&'static str>>,
    on_tool_change: EventHandler<(&'static str, String, bool)>,
    on_reconnect: EventHandler<&'static str>,
    pressed_key: Option<&'static str>,
    look: Option<Look>,
}

component!(ToolServers);

impl ToolServers {
    #[track_caller]
    pub fn new(servers: Vec<ToolServer>) -> Self {
        Self {
            key: Key::here(),
            servers,
            open_id: None,
            on_open_change: Callback::new(|_| {}),
            on_tool_change: Callback::new(|_| {}),
            on_reconnect: Callback::new(|_| {}),
            pressed_key: None,
            look: None,
        }
    }

    pub fn open_id(mut self, open_id: &'static str) -> Self {
        self.open_id = Some(open_id);
        self
    }

    pub fn on_open_change(
        mut self,
        on_open_change: impl Fn(Option<&'static str>) + 'static,
    ) -> Self {
        self.on_open_change = Callback::new(on_open_change);
        self
    }

    pub fn on_tool_change(
        mut self,
        on_tool_change: impl Fn((&'static str, String, bool)) + 'static,
    ) -> Self {
        self.on_tool_change = Callback::new(on_tool_change);
        self
    }

    pub fn on_reconnect(mut self, on_reconnect: impl Fn(&'static str) + 'static) -> Self {
        self.on_reconnect = Callback::new(on_reconnect);
        self
    }

    pub fn pressed_key(mut self, pressed_key: &'static str) -> Self {
        self.pressed_key = Some(pressed_key);
        self
    }

    pub fn look(mut self, look: Look) -> Self {
        self.look = Some(look);
        self
    }
}

impl RenderOnce for ToolServers {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self {
            servers,
            open_id,
            on_open_change,
            on_tool_change,
            on_reconnect,
            pressed_key,
            look,
            ..
        } = self;

        let toggle = {
            let open_id = open_id.clone();
            move |server_id: &'static str| {
                let is_open = open_id == Some(server_id);
                if is_open {
                    on_open_change.call(None);
                    return;
                }
                on_open_change.call(Some(server_id));
            }
        };
        let caller_looks = look.unwrap_or_default();
        let looks = cn([
            Look::new()
                .bg(theme().card)
                .ring(theme().hairline, theme().border)
                .rounded(theme().radius_xl)
                .p_2()
                .shadow_css(&[
                    BoxShadow::new(px(0.0), px(1.0), black().opacity(0.04)).blur_radius(px(2.0))
                ]),
            caller_looks,
        ]);
        div()
            .look(looks)
            .role(Role::Region)
            .aria_label("Tool servers")
            .child(
                div()
                    .look(Look::new().flex().flex_col().gap_1())
                    .role(Role::List)
                    .children(servers.into_iter().map(|server| {
                        ServerRow::new(server.clone())
                            .key(server.id)
                            .is_open(open_id == Some(server.id))
                            .is_pressed(is_pressed_key(pressed_key, "row", server.id))
                            .is_action_pressed(is_pressed_key(pressed_key, "reconnect", server.id))
                            .on_toggle(toggle.clone())
                            .on_tool_change({
                                let on_tool_change = on_tool_change.clone();
                                move |event| on_tool_change.call(event)
                            })
                            .on_reconnect({
                                let on_reconnect = on_reconnect.clone();
                                move |event| on_reconnect.call(event)
                            })
                    })),
            )
    }
}
