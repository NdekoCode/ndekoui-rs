pub mod add_server_dialog;
pub mod data;
pub mod server_row;
pub mod session;

use gpui::Role;
use ndekoui_gpui::icons::PlusIcon;
use ndekoui_gpui::motion::{
    PresenceMode, PresenceMotion, PresenceRow, use_presence_list, use_row_presence,
};
use ndekoui_gpui::prelude::*;
use ndekoui_gpui::{html, page};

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

fn section_look() -> Look {
    Look::new()
        .bg(theme().card)
        .ring(theme().hairline, theme().border)
        .flex()
        .flex_col()
        .rounded(theme().radius_xl)
        .p_1()
        .shadow_css(&[BoxShadow::new(px(0.0), px(1.0), black().opacity(0.04)).blur_radius(px(2.0))])
        .dark(|look| look.bg(theme().foreground.opacity(0.03)))
}

fn empty_look() -> Look {
    Look::new()
        .flex()
        .flex_col()
        .items_start()
        .gap_3()
        .p_3()
        .transition(Moves::OPACITY, 300, Curve::Default)
        .starting(|look| look.opacity(0.0))
}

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

fn focus_later(selector: &str) {
    page::focus_on(selector);
}

struct ReachFigure {
    key: Key,
    label: &'static str,
    value: f64,
    suffix: Option<String>,
}

component!(ReachFigure);

impl ReachFigure {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            label: "",
            value: 0.0,
            suffix: None,
        }
    }

    pub fn label(mut self, label: &'static str) -> Self {
        self.label = label;
        self
    }

    pub fn value(mut self, value: f64) -> Self {
        self.value = value;
        self
    }

    pub fn suffix(mut self, suffix: impl Into<String>) -> Self {
        self.suffix = Some(suffix.into());
        self
    }
}

impl RenderOnce for ReachFigure {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self {
            label,
            value,
            suffix,
            ..
        } = self;

        div()
            .look(Look::new().flex().min_w_0().flex_col().gap_0p5())
            .child(
                div()
                    .look(
                        Look::new()
                            .text_color(theme().muted_foreground)
                            .text_xs()
                            .line_height(rems(1.0)),
                    )
                    .child(label),
            )
            .child(
                div()
                    .look(Look::new().flex().items_baseline().gap_1p5())
                    .child(
                        MotionNumber::new()
                            .look(
                                Look::new()
                                    .text_2xl()
                                    .line_height(rems(2.0))
                                    .font_weight(FontWeight::SEMIBOLD),
                            )
                            .value(value),
                    )
                    .when_some(suffix, |parent, suffix| {
                        parent.child(
                            div()
                                .look(
                                    Look::new()
                                        .text_color(theme().muted_foreground)
                                        .text_xs()
                                        .line_height(rems(1.0))
                                        .tabular(),
                                )
                                .child(suffix),
                        )
                    }),
            )
    }
}

struct ServerItem {
    key: Key,
    shown: ShownServer,
    presence: PresenceRow,
    motion: PresenceMotion,
    pressed: Option<&'static str>,
    on_action: EventHandler<McpAction>,
    on_reconnect: EventHandler<String>,
}

component!(ServerItem);

impl ServerItem {
    #[track_caller]
    pub fn new(shown: ShownServer, presence: PresenceRow, motion: PresenceMotion) -> Self {
        Self {
            key: Key::here(),
            shown,
            presence,
            motion,
            pressed: None,
            on_action: Callback::new(|_| {}),
            on_reconnect: Callback::new(|_| {}),
        }
    }

    pub fn pressed(mut self, pressed: Option<&'static str>) -> Self {
        self.pressed = pressed;
        self
    }

    pub fn on_action(mut self, on_action: impl Fn(McpAction) + 'static) -> Self {
        self.on_action = Callback::new(on_action);
        self
    }

    pub fn on_reconnect(mut self, on_reconnect: impl Fn(String) + 'static) -> Self {
        self.on_reconnect = Callback::new(on_reconnect);
        self
    }
}

impl RenderOnce for ServerItem {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            shown,
            presence,
            motion,
            pressed,
            on_action,
            on_reconnect,
            ..
        } = self;

        let presence = use_row_presence(window, cx, presence, motion);
        div()
            .look(cn([Look::new().overflow_hidden(), presence.look()]))
            .child(
                ServerRow::new(shown)
                    .pressed(pressed)
                    .on_action(move |event| on_action.call(event))
                    .on_reconnect(move |event| on_reconnect.call(event)),
            )
            .carried(presence)
    }
}

pub struct AgentOps04 {
    key: Key,
}

component!(AgentOps04);
ndekoui_gpui::default_new!(AgentOps04);

#[allow(dead_code)]
impl AgentOps04 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for AgentOps04 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let session = use_session(window, cx, session());
        let timeouts = use_timeouts(window, cx);
        let should_reduce_motion = use_prefers_reduced_motion(window, cx);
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
        let list = use_presence_list(window, cx, &shown, shown_id_of, PresenceMode::Sync);
        let rows = list.rows();
        let is_add_pressed = pressed == Some("add");
        let add_look = pressed_solid_of(is_add_pressed);
        let connected_suffix = format!("of {server_count}");
        let act = {
            let session = session.clone();
            move |action: McpAction| session.act(action)
        };
        let reconnect = {
            let session = session.clone();
            let timeouts = timeouts.clone();
            move |id: String| {
                session.act(McpAction::Reconnect(id.clone()));
                let reconnected_id = id.clone();
                let reconnected = {
                    let session = session.clone();
                    move || session.act(McpAction::Reconnected(reconnected_id))
                };
                timeouts.schedule(reconnected, u64::from(RECONNECT_MS));
                let settled = {
                    let session = session.clone();
                    move || session.act(McpAction::Settled(id))
                };
                let settle_after = u64::from(RECONNECT_MS + SETTLE_MS);
                timeouts.schedule(settled, settle_after);
            }
        };
        let test = {
            let session = session.clone();
            move |_: ()| {
                session.act(McpAction::Test);
                let tested = {
                    let session = session.clone();
                    move || session.act(McpAction::Tested)
                };
                timeouts.schedule(tested, u64::from(TEST_MS));
            }
        };
        let open_dialog = {
            let session = session.clone();
            move || {
                session.act(McpAction::DialogOpened);
                focus_later("[data-dialog-first]");
            }
        };
        let close_dialog = {
            let session = session.clone();
            move |_: ()| {
                session.act(McpAction::DialogClosed);
                focus_later("[data-add-server]");
            }
        };
        let add_server = {
            let session = session.clone();
            move |_: ()| {
                session.act(McpAction::Added);
                focus_later("[data-add-server]");
            }
        };

        ClockGate::new()
            .is_active(session.is_in_view())
            .child(
                div()
                    .look(
                        Look::new()
                            .bg(theme().background)
                            .text_color(theme().foreground)
                            .container()
                            .relative()
                            .h(vh(100.0))
                            .min_h(rems(40.0))
                            .w_full()
                            .overflow_hidden(),
                    )
                    .child(
                        html::tag()
                            .look(Look::new().h_full().overflow_y_scroll())
                            .inert(state.dialog.is_open)
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .mx_auto()
                                            .flex()
                                            .max_w(rems(48.0))
                                            .flex_col()
                                            .gap_5()
                                            .p_4()
                                            .at_container(px(768.0), |look| look.p_8()),
                                    )
                                    .child(
                                        div()
                                            .look(
                                                Look::new()
                                                    .flex()
                                                    .flex_wrap()
                                                    .items_center()
                                                    .gap_x_3()
                                                    .gap_y_2(),
                                            )
                                            .child(
                                                BrandTile::new()
                                                    .brand(BrandSlug::Mcp)
                                                    .size(BrandTileSize::Lg),
                                            )
                                            .child(
                                                div()
                                                    .look(
                                                        Look::new()
                                                            .flex()
                                                            .min_w_40()
                                                            .flex_1()
                                                            .flex_col()
                                                            .line_height(relative(1.25)),
                                                    )
                                                    .child(
                                                        div()
                                                            .look(
                                                                Look::new()
                                                                    .text_lg()
                                                                    .line_height(rems(1.75))
                                                                    .font_weight(FontWeight::SEMIBOLD)
                                                                    .balance(),
                                                            )
                                                            .child("MCP servers"),
                                                    )
                                                    .child(
                                                        div()
                                                            .look(
                                                                Look::new()
                                                                    .text_color(theme().muted_foreground)
                                                                    .text_xs()
                                                                    .line_height(rems(1.0)),
                                                            )
                                                            .child(format!("What the {AGENT_NAME} can reach")),
                                                    ),
                                            )
                                            .child(
                                                ReplayButton::new()
                                                    .is_shown(can_replay)
                                                    .on_replay({
                                                        let session = session.clone();
                                                        move |_| session.restart()
                                                    })
                                                    .label("Replay the setup"),
                                            )
                                            .child(
                                                Button::new()
                                                    .look(add_look)
                                                    .r#type("button")
                                                    .data("add-server", true)
                                                    .on_click({
                                                        let open_dialog = open_dialog.clone();
                                                        move |_| open_dialog()
                                                    })
                                                    .child(PlusIcon::new())
                                                    .child("Add server"),
                                            ),
                                    )
                                    .child(
                                        div()
                                            .look(Look::new().grid().grid_cols(3).gap_3())
                                            .child(
                                                ReachFigure::new()
                                                    .label("Connected")
                                                    .value(reach.connected as f64)
                                                    .suffix(connected_suffix),
                                            )
                                            .child(
                                                ReachFigure::new()
                                                    .label("Tools on")
                                                    .value(reach.tools_on as f64),
                                            )
                                            .child(
                                                ReachFigure::new()
                                                    .label("Ask first")
                                                    .value(reach.ask_first as f64),
                                            ),
                                    )
                                    .child(
                                        div()
                                            .look(section_look())
                                            .role(Role::Region)
                                            .aria_label("Servers")
                                            .child(
                                                div()
                                                    .look(Look::new().flex().flex_col())
                                                    .role(Role::List)
                                                    .children(
                                                        rows
                                                            .into_iter()
                                                            .map(|row| {
                                                                ServerItem::new(row.item, row.presence, motion)
                                                                    .key(row.key.clone())
                                                                    .pressed(pressed)
                                                                    .on_action(act)
                                                                    .on_reconnect(reconnect)
                                                            }),
                                                    ),
                                            )
                                            .when(
                                                is_empty,
                                                |parent| {
                                                    parent
                                                        .child(
                                                            div()
                                                                .look(empty_look())
                                                                .child(
                                                                    div()
                                                                        .look(
                                                                            Look::new()
                                                                                .text_color(theme().muted_foreground)
                                                                                .text_size(px(13.0)),
                                                                        )
                                                                        .child(
                                                                            "No server is connected, so the agent has no tools. Add one to give it something to work with.",
                                                                        ),
                                                                )
                                                                .child(
                                                                    Button::new()
                                                                        .r#type("button")
                                                                        .variant(ButtonVariant::Outline)
                                                                        .size(ButtonSize::Sm)
                                                                        .on_click(move |_| open_dialog())
                                                                        .child(PlusIcon::new())
                                                                        .child("Add server"),
                                                                ),
                                                        )
                                                },
                                            ),
                                    )
                                    .child(
                                        Badge::new()
                                            .look(Look::new().self_start())
                                            .variant(BadgeVariant::Secondary)
                                            .child("Illustrative tool lists"),
                                    ),
                            ),
                    )
                    .child(
                        AddServerDialog::new(state.dialog.clone())
                            .pressed(pressed)
                            .on_action(act)
                            .on_test(test)
                            .on_add(add_server)
                            .on_close(close_dialog),
                    )
                    .child(LiveRegion::new().message(message))
                    .child(session.probe()),
            )
    }
}
