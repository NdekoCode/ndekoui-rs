use gpui::{ClickEvent, Role};
use ndekoui_gpui::css::css_color;
use ndekoui_gpui::html;
use ndekoui_gpui::icons::{ChevronDownIcon, Trash2Icon};
use ndekoui_gpui::prelude::*;

use crate::components::core::motion_number::MotionNumber;
use crate::components::core::word_roll::WordRoll;
use crate::components::ui::badge::{Badge, BadgeVariant};
use crate::components::ui::brand_tile::{BrandTile, BrandTileSize};
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::chat_motion::{Fold, Swap};
use crate::components::ui::chip::Chip;
use crate::components::ui::mesh_tile::{MeshTile, MeshTileSize};
use crate::components::ui::morph_button::{MorphButton, MorphLabels, MorphState};
use crate::components::ui::status_orb::{StatusOrb, StatusOrbSize, StatusOrbTone};
use crate::components::ui::switch::Switch;

use super::data::{Server, Tool};
use super::session::{ConnectionStatus, McpAction, ServerLive, ToolSetting, enabled_count_of};

const STATUS_WORDS: [&str; 3] = ["Connected", "Token expired", "Reconnecting"];

fn status_word_look() -> Look {
    Look::new()
        .hidden()
        .text_xs()
        .line_height(rems(1.0))
        .transition(Moves::COLORS, 200, Curve::Default)
        .at_container(px(448.0), |look| look.block())
}

fn reason_word_look() -> Look {
    Look::new()
        .font_weight(FontWeight::MEDIUM)
        .transition(Moves::COLORS, 200, Curve::Default)
        .at_container(px(448.0), |look| look.hidden())
}

fn chevron_look() -> Look {
    Look::new().transition(Moves::MOVE, 200, Curve::OutStrong)
}

fn tool_row_look() -> Look {
    Look::new()
        .bg(theme().foreground.opacity(0.03))
        .flex()
        .flex_col()
        .gap_2()
        .rounded(theme().radius_lg)
        .px_2p5()
        .py_2()
        .at_container(px(576.0), |look| look.flex_row().items_center().gap_4())
        .dark(|look| look.bg(theme().foreground.opacity(0.05)))
}

fn ask_label_look() -> Look {
    Look::new()
        .flex()
        .cursor_pointer()
        .items_center()
        .gap_2()
        .text_xs()
        .line_height(rems(1.0))
        .transition(Moves::OPACITY, 200, Curve::Default)
}

fn fade_in_look() -> Look {
    Look::new()
        .transition(Moves::OPACITY, 200, Curve::Default)
        .starting(|look| look.opacity(0.0))
}

fn lost_line_look() -> Look {
    Look::new()
        .text_color(theme().muted_foreground)
        .text_xs()
        .line_height(rems(1.0))
        .transition(Moves::OPACITY, 200, Curve::Default)
        .starting(|look| look.opacity(0.0))
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ShownServer {
    pub server: Server,
    pub live: ServerLive,
    pub is_open: bool,
    pub is_removing: bool,
}

fn status_word_of(status: ConnectionStatus) -> &'static str {
    match status {
        ConnectionStatus::Connected => "Connected",
        ConnectionStatus::Expired => "Token expired",
        ConnectionStatus::Reconnecting => "Reconnecting",
        ConnectionStatus::Restored => "Connected",
    }
}

fn status_words() -> Vec<String> {
    let words = STATUS_WORDS.map(String::from);
    Vec::from(words)
}

fn status_key_of(status: ConnectionStatus) -> &'static str {
    match status {
        ConnectionStatus::Connected => "connected",
        ConnectionStatus::Expired => "expired",
        ConnectionStatus::Reconnecting => "reconnecting",
        ConnectionStatus::Restored => "restored",
    }
}

fn orb_tone_of(status: ConnectionStatus) -> StatusOrbTone {
    match status {
        ConnectionStatus::Connected => StatusOrbTone::Success,
        ConnectionStatus::Expired => StatusOrbTone::Error,
        ConnectionStatus::Reconnecting => StatusOrbTone::Loading,
        ConnectionStatus::Restored => StatusOrbTone::Success,
    }
}

fn word_tone_of(status: ConnectionStatus) -> Look {
    if status == ConnectionStatus::Expired {
        return Look::new().text_color(theme().destructive_ink);
    }
    Look::new().text_color(theme().muted_foreground)
}

fn reason_tone_of(status: ConnectionStatus) -> Look {
    if status == ConnectionStatus::Expired {
        return Look::new().text_color(theme().destructive_ink);
    }
    Look::new().text_color(theme().foreground)
}

fn reconnect_state_of(status: ConnectionStatus) -> MorphState {
    match status {
        ConnectionStatus::Connected => MorphState::Done,
        ConnectionStatus::Expired => MorphState::Idle,
        ConnectionStatus::Reconnecting => MorphState::Busy,
        ConnectionStatus::Restored => MorphState::Done,
    }
}

fn reconnect_labels() -> MorphLabels {
    MorphLabels::new("Reconnect", "Reconnecting", "Connected")
}

fn reason_line_of(status: ConnectionStatus) -> &'static str {
    match status {
        ConnectionStatus::Connected => "Signed in. The tools are back",
        ConnectionStatus::Expired => "The agent cannot use these tools until you sign in again",
        ConnectionStatus::Reconnecting => "Asking for a new token",
        ConnectionStatus::Restored => "Signed in. The tools are back",
    }
}

fn tools_word_of(count: usize) -> &'static str {
    if count == 1 {
        return "tool on";
    }
    "tools on"
}

fn lost_line_of(count: usize) -> String {
    if count == 1 {
        return String::from("The agent loses its tool");
    }
    format!("The agent loses its {count} tools")
}

fn chevron_turn_of(is_open: bool) -> Look {
    if is_open {
        return Look::new().rotate(180.0);
    }
    Look::new().rotate(0.0)
}

fn pressed_quiet_of(is_pressed: bool) -> Look {
    if is_pressed {
        return Look::new()
            .scale(0.94)
            .bg(theme().foreground.opacity(0.07))
            .text_color(theme().foreground);
    }
    Look::new()
}

fn toggle_label_of(name: &str, is_open: bool) -> String {
    if is_open {
        return format!("Hide the tools of {name}");
    }
    format!("Show the tools of {name}")
}

fn remove_variant_of(is_removing: bool) -> ButtonVariant {
    if is_removing {
        return ButtonVariant::Destructive;
    }
    ButtonVariant::Ghost
}

fn remove_look_of(is_removing: bool) -> Look {
    if is_removing {
        return Look::new();
    }
    Look::new().text_color(theme().destructive_ink)
}

fn remove_label_of(name: &str, is_removing: bool) -> String {
    if is_removing {
        return format!("Remove {name}");
    }
    String::from("Remove server")
}

fn ask_look_of(is_enabled: bool) -> Look {
    if is_enabled {
        return Look::new();
    }
    Look::new().cursor_not_allowed().opacity(0.5)
}

struct ToolRow {
    key: Key,
    server_id: String,
    tool: Tool,
    setting: ToolSetting,
    on_action: EventHandler<McpAction>,
}

component!(ToolRow);

impl ToolRow {
    #[track_caller]
    pub fn new(tool: Tool, setting: ToolSetting) -> Self {
        Self {
            key: Key::here(),
            server_id: String::new(),
            tool,
            setting,
            on_action: Callback::new(|_| {}),
        }
    }

    pub fn server_id(mut self, server_id: impl Into<String>) -> Self {
        self.server_id = server_id.into();
        self
    }

    pub fn on_action(mut self, on_action: impl Fn(McpAction) + 'static) -> Self {
        self.on_action = Callback::new(on_action);
        self
    }
}

impl RenderOnce for ToolRow {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self {
            server_id,
            tool,
            setting,
            on_action,
            ..
        } = self;

        let enabled_id = server_id.clone();
        let set_enabled = {
            let on_action = on_action.clone();
            let tool = tool.clone();
            move |is_enabled: bool| {
                on_action.call(McpAction::ToolEnabled {
                    id: enabled_id.clone(),
                    tool: tool.name,
                    is_enabled,
                });
            }
        };
        let set_asks_first = {
            let tool = tool.clone();
            move |asks_first: bool| {
                on_action.call(McpAction::ToolAsks {
                    id: server_id.clone(),
                    tool: tool.name,
                    asks_first,
                });
            }
        };
        let ask_look = cn([ask_label_look(), ask_look_of(setting.is_enabled)]);
        let enabled_label = format!("Let the agent use {}", tool.name);
        let ask_label = format!("Ask first before {}", tool.name);

        div()
            .look(tool_row_look())
            .child(
                div()
                    .look(Look::new().flex().min_w_0().flex_1().flex_col().gap_0p5())
                    .child(
                        div()
                            .look(Look::new().flex().flex_wrap().items_center().gap_2())
                            .child(
                                div()
                                    .look(cn([
                                        Look::new().font_family(MONO),
                                        Look::new()
                                            .font_family(MONO)
                                            .text_xs()
                                            .line_height(rems(1.0)),
                                    ]))
                                    .child(tool.name),
                            )
                            .child(
                                Chip::new()
                                    .color(css_color(tool.access.color()))
                                    .child(tool.access.word()),
                            ),
                    )
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .text_color(theme().muted_foreground)
                                    .text_xs()
                                    .line_height(rems(1.0)),
                            )
                            .child(tool.summary),
                    ),
            )
            .child(
                div()
                    .look(Look::new().flex().flex_shrink_0().items_center().gap_4())
                    .child(
                        html::label()
                            .look(
                                Look::new()
                                    .flex()
                                    .cursor_pointer()
                                    .items_center()
                                    .gap_2()
                                    .text_xs()
                                    .line_height(rems(1.0)),
                            )
                            .child(
                                Switch::new()
                                    .checked(setting.is_enabled)
                                    .on_checked_change(set_enabled)
                                    .aria_label(enabled_label),
                            )
                            .child("Enabled"),
                    )
                    .child(
                        html::label()
                            .look(ask_look)
                            .child(
                                Switch::new()
                                    .checked(setting.asks_first)
                                    .disabled(!setting.is_enabled)
                                    .on_checked_change(set_asks_first)
                                    .aria_label(ask_label),
                            )
                            .child("Ask first"),
                    ),
            )
    }
}

pub struct ServerRow {
    key: Key,
    shown: ShownServer,
    pressed: Option<&'static str>,
    on_action: EventHandler<McpAction>,
    on_reconnect: EventHandler<String>,
}

component!(ServerRow);

#[allow(dead_code)]
impl ServerRow {
    #[track_caller]
    pub fn new(shown: ShownServer) -> Self {
        Self {
            key: Key::here(),
            shown,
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

impl RenderOnce for ServerRow {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            shown,
            pressed,
            on_action,
            on_reconnect,
            ..
        } = self;

        let panel_id = use_id(window, cx);
        let server = shown.server;
        let live = shown.live;
        let is_open = shown.is_open;
        let is_removing = shown.is_removing;
        let status = live.status;
        let enabled_count = enabled_count_of(&live) as f64;
        let tool_count = server.tools.len();
        let tools_word = tools_word_of(tool_count);
        let tools_line = format!("of {tool_count} {tools_word}");
        let needs_attention = status != ConnectionStatus::Connected;
        let toggle_control = format!("toggle-{}", server.id);
        let reconnect_control = format!("reconnect-{}", server.id);
        let is_toggle_pressed = pressed == Some(toggle_control.as_str());
        let is_reconnect_pressed = pressed == Some(reconnect_control.as_str());
        let toggle_look = cn([
            Look::new().text_color(theme().muted_foreground),
            pressed_quiet_of(is_toggle_pressed),
        ]);
        let own_chevron_look = cn([chevron_look(), chevron_turn_of(is_open)]);
        let toggle_label = toggle_label_of(&server.name, is_open);
        let word = status_word_of(status);
        let word_look = cn([status_word_look(), word_tone_of(status)]);
        let reason_look = cn([reason_word_look(), reason_tone_of(status)]);
        let reason = reason_line_of(status);
        let remove_label = remove_label_of(&server.name, is_removing);
        let list_label = format!("Tools of {}", server.name);
        let lost_line = lost_line_of(tool_count);
        let toggle_id = server.id.clone();
        let reconnect_id = server.id.clone();
        let remove_id = server.id.clone();
        let remove_step = {
            let is_removing = is_removing.clone();
            let on_action = on_action.clone();
            move |_: ClickEvent| {
                let id = remove_id.clone();
                if is_removing {
                    on_action.call(McpAction::Removed(id));
                    return;
                }
                on_action.call(McpAction::RemoveAsked(id));
            }
        };
        let settings = server.tools.iter().zip(live.tools.iter());

        div()
            .look(Look::new().flex().flex_col().px_2().py_2p5())
            .child(
                div()
                    .look(Look::new().flex().items_center().gap_3())
                    .map(|parent| {
                        if let Some(brand) = server.brand {
                            return parent
                                .child(BrandTile::new().brand(brand).size(BrandTileSize::Lg));
                        }
                        parent.child(
                            MeshTile::new()
                                .seed(server.name.clone())
                                .size(MeshTileSize::Lg),
                        )
                    })
                    .child(
                        div()
                            .look(Look::new().flex().min_w_0().flex_1().flex_col().gap_0p5())
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .flex()
                                            .flex_wrap()
                                            .items_center()
                                            .gap_x_2()
                                            .gap_y_0p5(),
                                    )
                                    .child(
                                        div()
                                            .look(
                                                Look::new()
                                                    .text_size(px(13.0))
                                                    .line_height(rems(1.25))
                                                    .font_weight(FontWeight::MEDIUM),
                                            )
                                            .child(server.name.clone()),
                                    )
                                    .child(
                                        Badge::new()
                                            .variant(BadgeVariant::Secondary)
                                            .child(server.transport.word()),
                                    ),
                            )
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .text_color(theme().muted_foreground)
                                            .flex()
                                            .min_w_0()
                                            .items_center()
                                            .gap_1()
                                            .text_xs()
                                            .line_height(rems(1.0)),
                                    )
                                    .child(MotionNumber::new().value(enabled_count))
                                    .child(
                                        div().look(Look::new().flex_shrink_0()).child(tools_line),
                                    )
                                    .when_some(server.address.as_ref(), |parent, address| {
                                        parent.child(
                                            div()
                                                .look(cn([
                                                    Look::new().font_family(MONO),
                                                    Look::new()
                                                        .min_w_0()
                                                        .truncate()
                                                        .pl_1()
                                                        .font_family(MONO),
                                                ]))
                                                .child(address.clone()),
                                        )
                                    }),
                            ),
                    )
                    .child(
                        div()
                            .look(Look::new().flex().flex_shrink_0().items_center().gap_2())
                            .child(
                                div()
                                    .look(word_look)
                                    .child(WordRoll::new().text(word).labels(status_words())),
                            )
                            .child(
                                StatusOrb::new()
                                    .tone(orb_tone_of(status))
                                    .size(StatusOrbSize::Sm),
                            )
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .sr_only()
                                            .at_container(px(448.0), |look| look.hidden()),
                                    )
                                    .child(word),
                            ),
                    )
                    .child(
                        Button::new()
                            .look(toggle_look)
                            .r#type("button")
                            .variant(ButtonVariant::Ghost)
                            .size(ButtonSize::IconSm)
                            .aria_expanded(is_open)
                            .aria_label(toggle_label)
                            .on_click({
                                let on_action = on_action.clone();
                                move |_| on_action.call(McpAction::Toggled(toggle_id.clone()))
                            })
                            .child(ChevronDownIcon::new().look(own_chevron_look)),
                    ),
            )
            .child(
                Fold::new()
                    .look(Look::new().pl_10())
                    .open(needs_attention)
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .flex()
                                    .flex_wrap()
                                    .items_center()
                                    .gap_x_3()
                                    .gap_y_2()
                                    .pt_2(),
                            )
                            .child(
                                html::inline()
                                    .look(
                                        Look::new()
                                            .min_w_0()
                                            .flex_1()
                                            .text_xs()
                                            .line_height(rems(1.0)),
                                    )
                                    .child(div().look(reason_look).child(format!("{word}. ")))
                                    .child(
                                        div()
                                            .look(Look::new().text_color(theme().muted_foreground))
                                            .child(
                                                Swap::new()
                                                    .swap_key(status_key_of(status))
                                                    .content(move || reason),
                                            ),
                                    ),
                            )
                            .child(
                                MorphButton::new()
                                    .look(pressed_quiet_of(is_reconnect_pressed))
                                    .r#type("button")
                                    .size(ButtonSize::Sm)
                                    .variant(ButtonVariant::Outline)
                                    .state(reconnect_state_of(status))
                                    .labels(reconnect_labels())
                                    .on_click(move |_| on_reconnect.call(reconnect_id.clone())),
                            ),
                    ),
            )
            .child(
                Fold::new()
                    .look(Look::new().pl_10())
                    .open(is_open)
                    .id(panel_id.clone())
                    .child(
                        div()
                            .look(Look::new().flex().flex_col().gap_1().pt_2())
                            .role(Role::List)
                            .aria_label(list_label)
                            .children(settings.map(|(tool, setting)| {
                                ToolRow::new(*tool, *setting)
                                    .key(tool.name)
                                    .server_id(server.id.clone())
                                    .on_action({
                                        let on_action = on_action.clone();
                                        move |event| on_action.call(event)
                                    })
                            })),
                    )
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .flex()
                                    .flex_wrap()
                                    .items_center()
                                    .gap_x_3()
                                    .gap_y_2()
                                    .pt_2(),
                            )
                            .child(
                                Button::new()
                                    .look(remove_look_of(is_removing))
                                    .r#type("button")
                                    .size(ButtonSize::Sm)
                                    .variant(remove_variant_of(is_removing))
                                    .on_click(remove_step)
                                    .child(Trash2Icon::new())
                                    .child(
                                        Swap::new()
                                            .swap_key(remove_label.clone())
                                            .content(move || remove_label.clone()),
                                    ),
                            )
                            .when(is_removing, |parent| {
                                parent
                                    .child(
                                        Button::new()
                                            .look(fade_in_look())
                                            .r#type("button")
                                            .size(ButtonSize::Sm)
                                            .variant(ButtonVariant::Ghost)
                                            .on_click(move |_| {
                                                on_action.call(McpAction::RemoveCancelled)
                                            })
                                            .child("Keep it"),
                                    )
                                    .child(div().look(lost_line_look()).child(lost_line))
                            }),
                    ),
            )
    }
}
