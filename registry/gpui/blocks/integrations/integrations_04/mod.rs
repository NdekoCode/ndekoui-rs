pub mod data;
pub mod drift_rows;
pub mod glass;
pub mod session;
pub mod tool_pills;

use gpui::KeyDownEvent;
use ndekoui_gpui::control::prevent_default;
use ndekoui_gpui::effect::{on_cleanup, start_timeout, use_cleanup_effect};
use ndekoui_gpui::frames::use_box;
use ndekoui_gpui::html::{PointerEvent, WebKey};
use ndekoui_gpui::motion::use_travel_group;
use ndekoui_gpui::prelude::*;
use ndekoui_gpui::{html, page};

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

fn colour_layer_look() -> Look {
    Look::new()
        .pointer_events_none()
        .absolute()
        .top_0()
        .bottom_0()
        .left(relative(0.5))
        .w_24()
        .ml(rems(-3.0))
        .overflow_hidden()
        .rounded(rems(3.0))
        .transition(Moves::OPACITY, 200, Curve::Default)
        .transition_delay(200)
        .when_data("open=true", |look| {
            look.opacity(0.0)
                .transition_delay(0)
                .transition_duration(100)
        })
}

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

fn pill_selector_of(id: ToolId) -> Option<String> {
    let tool = tool_of(id)?;
    let selector = format!("[data-tool=\"{}\"]", tool.slug);
    Some(selector)
}

fn focus_later(selector: &str) {
    page::focus_on(selector);
}

pub struct Integrations04 {
    key: Key,
}

component!(Integrations04);
ndekoui_gpui::default_new!(Integrations04);

#[allow(dead_code)]
impl Integrations04 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Integrations04 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let session = use_session(
            window,
            cx,
            SessionConfig::new(reducer, initial(), resting(), script(), LOOP_AFTER_MS),
        );
        let glass = use_travel_group(window, cx);
        let is_hovering = use_signal(window, cx, || false);
        let is_connecting = use_memo(window, cx, {
            let session = session.clone();
            move || session.state().is_connecting
        });
        let reel = use_box(window, cx);
        let reel_width = reel
            .get()
            .map(|bounds| bounds.size.width)
            .unwrap_or_default();
        let half_window = window.rem_size() * 3.0;
        let reel_left = half_window - reel_width * 0.5;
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

        use_cleanup_effect(window, cx, {
            let session = session.clone();
            move || {
                if !is_connecting() {
                    return;
                }
                let timer = start_timeout(
                    {
                        let session = session.clone();
                        move || session.act(ToolsAction::Connected)
                    },
                    CONNECT_MS,
                );
                on_cleanup(move || timer.clear());
            }
        });

        let open_by_person = {
            let session = session.clone();
            move |id: ToolId| {
                session.act(ToolsAction::Opened { id });
                focus_later("[data-connect]");
            }
        };
        let close_by_person = {
            let session = session.clone();
            move |_: ()| {
                let closing = session.state().open_id;
                session.act(ToolsAction::Closed);
                let Some(closing) = closing else {
                    return;
                };
                let Some(selector) = pill_selector_of(closing) else {
                    return;
                };
                focus_later(&selector);
            }
        };
        let disconnect_open = {
            let session = session.clone();
            move |_: ()| {
                let Some(id) = session.state().open_id else {
                    return;
                };
                session.act(ToolsAction::Disconnected { id });
            }
        };
        let close_on_escape = {
            let close_by_person = close_by_person.clone();
            let session = session.clone();
            move |event: KeyDownEvent| {
                let is_escape = html::key_of(&event) == WebKey::Escape;
                let is_shown_open = session.state().open_id.is_some();
                let should_close = is_escape && is_shown_open;
                if !should_close {
                    return;
                }
                prevent_default();
                close_by_person(());
            }
        };
        let hold_while_hovering = {
            let is_hovering = is_hovering.clone();
            move |event: PointerEvent| {
                let is_mouse = event.pointer_type() == "mouse";
                if is_mouse {
                    is_hovering.set(true);
                }
            }
        };

        html::tag()
            .look(Look::new().container())
            .on_key_down(close_on_escape)
            .child(
                div()
                    .look(
                        Look::new()
                            .px_4()
                            .py_16()
                            .at_container(px(672.0), |look| look.px_6().py_24())
                            .at_container(px(1024.0), |look| look.px_8()),
                    )
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .mx_auto()
                                    .flex()
                                    .max_w(rems(56.0))
                                    .flex_col()
                                    .items_center()
                                    .gap_10(),
                            )
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .flex()
                                            .max_w(rems(36.0))
                                            .flex_col()
                                            .items_center()
                                            .gap_3()
                                            .text_center(),
                                    )
                                    .child(
                                        div()
                                            .look(
                                                Look::new()
                                                    .text_2xl()
                                                    .line_height(rems(2.0))
                                                    .font_weight(FontWeight::SEMIBOLD)
                                                    .balance()
                                                    .at_container(px(672.0), |look| {
                                                        look.text_3xl().line_height(rems(2.25))
                                                    }),
                                            )
                                            .child(SECTION.title),
                                    )
                                    .child(
                                        div()
                                            .look(
                                                Look::new()
                                                    .text_color(theme().muted_foreground)
                                                    .text_base()
                                                    .line_height(rems(1.5)),
                                            )
                                            .child(SECTION.description),
                                    ),
                            )
                            .child(
                                html::tag()
                                    .look(
                                        Look::new().group("reel").relative().h(rems(13.0)).w_full(),
                                    )
                                    .child(reel.probe())
                                    .on_pointer_enter(hold_while_hovering)
                                    .on_pointer_leave(move |_| is_hovering.set(false))
                                    .child(
                                        div()
                                            .look(
                                                Look::new()
                                                    .absolute()
                                                    .inset_0()
                                                    .mask_fade(
                                                        Edge::Left,
                                                        relative(0.0),
                                                        relative(0.15),
                                                    )
                                                    .mask_fade(
                                                        Edge::Right,
                                                        relative(0.0),
                                                        relative(0.15),
                                                    )
                                                    .motion_reduce(|look| look.no_mask()),
                                            )
                                            .child(
                                                DriftRows::new(
                                                    DriftLayer::Grey,
                                                    state.connected.clone(),
                                                )
                                                .is_held(is_held)
                                                .on_pick(open_by_person),
                                            ),
                                    )
                                    .child(
                                        div()
                                            .look(colour_layer_look())
                                            .data("open=true", is_open)
                                            .child(
                                                div()
                                                    .absolute()
                                                    .top_0()
                                                    .bottom_0()
                                                    .left(reel_left)
                                                    .w(reel_width)
                                                    .child(
                                                        DriftRows::new(
                                                            DriftLayer::Colour,
                                                            state.connected.clone(),
                                                        )
                                                        .is_held(is_held),
                                                    ),
                                            ),
                                    )
                                    .child(
                                        Glass::new(glass)
                                            .when_some(open_tool, |parent, tool| parent.tool(tool))
                                            .is_connected(is_open_connected)
                                            .is_connecting(state.is_connecting)
                                            .is_connect_pressed(is_connect_pressed)
                                            .on_connect({
                                                let session = session.clone();
                                                move |_| session.act(ToolsAction::ConnectStarted)
                                            })
                                            .on_disconnect(disconnect_open)
                                            .on_close(close_by_person),
                                    ),
                            )
                            .child(
                                div()
                                    .look(Look::new().flex().flex_col().items_center().gap_3())
                                    .child(
                                        div()
                                            .look(
                                                Look::new()
                                                    .text_color(theme().muted_foreground)
                                                    .flex()
                                                    .items_baseline()
                                                    .gap_1()
                                                    .text_xs()
                                                    .line_height(rems(1.0))
                                                    .tabular(),
                                            )
                                            .child(MotionNumber::new().value(count_value))
                                            .child(div().child(count_line)),
                                    )
                                    .child(
                                        ToolPills::new(state.connected.clone())
                                            .when_some(open_id, |parent, open_id| {
                                                parent.open_id(open_id)
                                            })
                                            .when_some(session.pressed(), |parent, pressed| {
                                                parent.pressed(pressed)
                                            })
                                            .on_pick(open_by_person),
                                    )
                                    .child(
                                        ReplayButton::new()
                                            .is_shown(can_replay)
                                            .on_replay({
                                                let session = session.clone();
                                                move |_| session.restart()
                                            })
                                            .label("Replay"),
                                    ),
                            ),
                    ),
            )
            .child(LiveRegion::new().message(message))
            .child(session.probe())
    }
}
