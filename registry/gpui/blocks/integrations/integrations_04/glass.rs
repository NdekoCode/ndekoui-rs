use gpui::Role;
use ndekoui_gpui::icons::XIcon;
use ndekoui_gpui::motion::{
    CubicBezier, PresenceMode, PresenceMotion, PresenceRow, Target, Transition, TravelGroup,
    use_entering_presence_list, use_row_presence, use_travel,
};
use ndekoui_gpui::prelude::*;

use crate::components::lib::demonstration::pressed_solid_of;
use crate::components::lib::motion_presets::spring_of;
use crate::components::ui::brand_tile::{BrandTile, BrandTileSize};
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::morph_button::{MorphButton, MorphLabels, MorphState};

use super::data::{Tool, ToolId, name_of};

fn window_style_look() -> Look {
    Look::new().rounded(px(48.0))
}

fn panel_style_look() -> Look {
    Look::new().rounded(px(18.0))
}

fn window_look() -> Look {
    Look::new()
        .ring(theme().hairline, theme().foreground.opacity(0.15))
        .h_full()
        .w_24()
        .shadow_css(&[BoxShadow::new(px(0.0), px(10.0), black().opacity(0.28))
            .blur_radius(px(28.0))
            .spread_radius(px(-14.0))])
}

fn panel_look() -> Look {
    Look::new()
        .bg(theme().card)
        .ring(theme().hairline, theme().foreground.opacity(0.15))
        .h_full()
        .w_full()
        .max_w_96()
        .shadow_css(&[BoxShadow::new(px(0.0), px(10.0), black().opacity(0.28))
            .blur_radius(px(28.0))
            .spread_radius(px(-14.0))])
        .dark(|look| look.bg(theme().popover))
}

const EASE_OUT: CubicBezier = CubicBezier::new(0.0, 0.0, 0.58, 1.0);

const FADED: Target = Target {
    opacity: Some(0.0),
    ..Target::NONE
};

const OPAQUE: Target = Target {
    opacity: Some(1.0),
    ..Target::NONE
};

const CONTENT_ARRIVAL: PresenceMotion = PresenceMotion {
    initial: FADED,
    animate: OPAQUE,
    exit: OPAQUE,
    transition: Transition::tween(0.18, EASE_OUT),
    delay: 0.12,
    exit_transition: Transition::Instant,
    exit_delay: 0.0,
};

const CONTENT_REST: PresenceMotion = PresenceMotion {
    initial: OPAQUE,
    animate: OPAQUE,
    exit: OPAQUE,
    transition: Transition::Instant,
    delay: 0.0,
    exit_transition: Transition::Instant,
    exit_delay: 0.0,
};

fn content_arrival_of(should_reduce_motion: bool) -> PresenceMotion {
    if should_reduce_motion {
        return CONTENT_REST;
    }
    CONTENT_ARRIVAL
}

fn morph_state_of(is_connected: bool, is_connecting: bool) -> MorphState {
    if is_connected {
        return MorphState::Done;
    }
    if is_connecting {
        return MorphState::Busy;
    }
    MorphState::Idle
}

struct WindowFrame {
    key: Key,
    group: TravelGroup,
}

component!(WindowFrame);

impl WindowFrame {
    #[track_caller]
    pub fn new(group: TravelGroup) -> Self {
        Self {
            key: Key::here(),
            group,
        }
    }
}

impl RenderOnce for WindowFrame {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self { group, .. } = self;

        let should_reduce_motion = use_prefers_reduced_motion(window, cx);
        let travel = use_travel(window, cx, group, spring_of(should_reduce_motion()));
        div()
            .look(cn([window_style_look(), window_look()]))
            .carried(travel)
    }
}

struct PanelContent {
    key: Key,
    presence: PresenceRow,
    motion: PresenceMotion,
    tool: &'static Tool,
    is_connected: bool,
    is_connecting: bool,
    is_connect_pressed: bool,
    on_connect: EventHandler<()>,
    on_disconnect: EventHandler<()>,
    on_close: EventHandler<()>,
}

component!(PanelContent);

impl PanelContent {
    #[track_caller]
    pub fn new(presence: PresenceRow, motion: PresenceMotion, tool: &'static Tool) -> Self {
        Self {
            key: Key::here(),
            presence,
            motion,
            tool,
            is_connected: false,
            is_connecting: false,
            is_connect_pressed: false,
            on_connect: Callback::new(|_| {}),
            on_disconnect: Callback::new(|_| {}),
            on_close: Callback::new(|_| {}),
        }
    }

    pub fn is_connected(mut self, is_connected: bool) -> Self {
        self.is_connected = is_connected;
        self
    }

    pub fn is_connecting(mut self, is_connecting: bool) -> Self {
        self.is_connecting = is_connecting;
        self
    }

    pub fn is_connect_pressed(mut self, is_connect_pressed: bool) -> Self {
        self.is_connect_pressed = is_connect_pressed;
        self
    }

    pub fn on_connect(mut self, on_connect: impl Fn(()) + 'static) -> Self {
        self.on_connect = Callback::new(on_connect);
        self
    }

    pub fn on_disconnect(mut self, on_disconnect: impl Fn(()) + 'static) -> Self {
        self.on_disconnect = Callback::new(on_disconnect);
        self
    }

    pub fn on_close(mut self, on_close: impl Fn(()) + 'static) -> Self {
        self.on_close = Callback::new(on_close);
        self
    }
}

impl RenderOnce for PanelContent {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            presence,
            motion,
            tool,
            is_connected,
            is_connecting,
            is_connect_pressed,
            on_connect,
            on_disconnect,
            on_close,
            ..
        } = self;

        let presence = use_row_presence(window, cx, presence, motion);
        let name = name_of(tool);
        let close_label = format!("Close {name}");
        let morph_state = morph_state_of(is_connected, is_connecting);
        let connect_look = pressed_solid_of(is_connect_pressed);
        let labels = MorphLabels::new("Connect", "Connecting", "Connected");
        div()
            .look(cn([
                Look::new().flex().h_full().flex_col().gap_3().p_4(),
                presence.look(),
            ]))
            .child(
                div()
                    .look(Look::new().flex().items_center().gap_3())
                    .child(BrandTile::new().brand(tool.id).size(BrandTileSize::Xxl))
                    .child(
                        div()
                            .look(Look::new().flex().min_w_0().flex_1().flex_col())
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .truncate()
                                            .text_sm()
                                            .line_height(rems(1.25))
                                            .font_weight(FontWeight::MEDIUM),
                                    )
                                    .child(name),
                            )
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .text_color(theme().muted_foreground)
                                            .text_xs()
                                            .line_height(rems(1.0)),
                                    )
                                    .child(tool.kind),
                            ),
                    )
                    .child(
                        Button::new()
                            .look(
                                Look::new()
                                    .text_color(theme().muted_foreground)
                                    .self_start(),
                            )
                            .r#type("button")
                            .variant(ButtonVariant::Ghost)
                            .size(ButtonSize::IconSm)
                            .aria_label(close_label)
                            .on_click(move |_| on_close.call(()))
                            .child(XIcon::new()),
                    ),
            )
            .child(
                div()
                    .look(
                        Look::new()
                            .text_color(theme().muted_foreground)
                            .text_size(px(13.0)),
                    )
                    .child(tool.summary),
            )
            .child(
                div()
                    .look(Look::new().mt_auto().flex().items_center().gap_2())
                    .child(
                        MorphButton::new()
                            .look(connect_look)
                            .r#type("button")
                            .data("connect", true)
                            .state(morph_state)
                            .labels(labels)
                            .on_click(move |_| on_connect.call(())),
                    )
                    .when(is_connected, |parent| {
                        parent.child(
                            Button::new()
                                .r#type("button")
                                .variant(ButtonVariant::Ghost)
                                .size(ButtonSize::Sm)
                                .on_click(move |_| on_disconnect.call(()))
                                .child("Disconnect"),
                        )
                    }),
            )
            .carried(presence)
    }
}

struct PanelFrame {
    key: Key,
    group: TravelGroup,
    tool: &'static Tool,
    is_connected: bool,
    is_connecting: bool,
    is_connect_pressed: bool,
    on_connect: EventHandler<()>,
    on_disconnect: EventHandler<()>,
    on_close: EventHandler<()>,
}

component!(PanelFrame);

impl PanelFrame {
    #[track_caller]
    pub fn new(group: TravelGroup, tool: &'static Tool) -> Self {
        Self {
            key: Key::here(),
            group,
            tool,
            is_connected: false,
            is_connecting: false,
            is_connect_pressed: false,
            on_connect: Callback::new(|_| {}),
            on_disconnect: Callback::new(|_| {}),
            on_close: Callback::new(|_| {}),
        }
    }

    pub fn is_connected(mut self, is_connected: bool) -> Self {
        self.is_connected = is_connected;
        self
    }

    pub fn is_connecting(mut self, is_connecting: bool) -> Self {
        self.is_connecting = is_connecting;
        self
    }

    pub fn is_connect_pressed(mut self, is_connect_pressed: bool) -> Self {
        self.is_connect_pressed = is_connect_pressed;
        self
    }

    pub fn on_connect(mut self, on_connect: impl Fn(()) + 'static) -> Self {
        self.on_connect = Callback::new(on_connect);
        self
    }

    pub fn on_disconnect(mut self, on_disconnect: impl Fn(()) + 'static) -> Self {
        self.on_disconnect = Callback::new(on_disconnect);
        self
    }

    pub fn on_close(mut self, on_close: impl Fn(()) + 'static) -> Self {
        self.on_close = Callback::new(on_close);
        self
    }
}

impl RenderOnce for PanelFrame {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            group,
            tool,
            is_connected,
            is_connecting,
            is_connect_pressed,
            on_connect,
            on_disconnect,
            on_close,
            ..
        } = self;

        let should_reduce_motion = use_prefers_reduced_motion(window, cx);
        let reduce = should_reduce_motion();
        let travel = use_travel(window, cx, group, spring_of(reduce));
        let arrival = content_arrival_of(reduce);
        let shown = vec![tool.id];
        let arrivals =
            use_entering_presence_list(window, cx, &shown, |id: &ToolId| *id, PresenceMode::Sync);
        let rows = arrivals.rows();
        let label = format!("Connect {}", name_of(tool));
        div()
            .look(cn([panel_style_look(), panel_look()]))
            .role(Role::Dialog)
            .aria_label(label)
            .children(rows.into_iter().map(|row| {
                PanelContent::new(row.presence, arrival, tool)
                    .key(format!("{:?}", row.key))
                    .is_connected(is_connected)
                    .is_connecting(is_connecting)
                    .is_connect_pressed(is_connect_pressed)
                    .on_connect({
                        let on_connect = on_connect.clone();
                        move |event| on_connect.call(event)
                    })
                    .on_disconnect({
                        let on_disconnect = on_disconnect.clone();
                        move |event| on_disconnect.call(event)
                    })
                    .on_close({
                        let on_close = on_close.clone();
                        move |event| on_close.call(event)
                    })
            }))
            .carried(travel)
    }
}

pub struct Glass {
    key: Key,
    group: TravelGroup,
    tool: Option<&'static Tool>,
    is_connected: bool,
    is_connecting: bool,
    is_connect_pressed: bool,
    on_connect: EventHandler<()>,
    on_disconnect: EventHandler<()>,
    on_close: EventHandler<()>,
}

component!(Glass);

#[allow(dead_code)]
impl Glass {
    #[track_caller]
    pub fn new(group: TravelGroup) -> Self {
        Self {
            key: Key::here(),
            group,
            tool: None,
            is_connected: false,
            is_connecting: false,
            is_connect_pressed: false,
            on_connect: Callback::new(|_| {}),
            on_disconnect: Callback::new(|_| {}),
            on_close: Callback::new(|_| {}),
        }
    }

    pub fn tool(mut self, tool: &'static Tool) -> Self {
        self.tool = Some(tool);
        self
    }

    pub fn is_connected(mut self, is_connected: bool) -> Self {
        self.is_connected = is_connected;
        self
    }

    pub fn is_connecting(mut self, is_connecting: bool) -> Self {
        self.is_connecting = is_connecting;
        self
    }

    pub fn is_connect_pressed(mut self, is_connect_pressed: bool) -> Self {
        self.is_connect_pressed = is_connect_pressed;
        self
    }

    pub fn on_connect(mut self, on_connect: impl Fn(()) + 'static) -> Self {
        self.on_connect = Callback::new(on_connect);
        self
    }

    pub fn on_disconnect(mut self, on_disconnect: impl Fn(()) + 'static) -> Self {
        self.on_disconnect = Callback::new(on_disconnect);
        self
    }

    pub fn on_close(mut self, on_close: impl Fn(()) + 'static) -> Self {
        self.on_close = Callback::new(on_close);
        self
    }
}

impl RenderOnce for Glass {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self {
            group,
            tool,
            is_connected,
            is_connecting,
            is_connect_pressed,
            on_connect,
            on_disconnect,
            on_close,
            ..
        } = self;

        div()
            .look(
                Look::new()
                    .pointer_events_none()
                    .absolute()
                    .inset_0()
                    .flex()
                    .justify_center(),
            )
            .map(|parent| {
                if let Some(open) = tool {
                    return parent.child(
                        PanelFrame::new(group, open)
                            .key(open.slug)
                            .is_connected(is_connected)
                            .is_connecting(is_connecting)
                            .is_connect_pressed(is_connect_pressed)
                            .on_connect(move |event| on_connect.call(event))
                            .on_disconnect(move |event| on_disconnect.call(event))
                            .on_close(move |event| on_close.call(event)),
                    );
                }
                parent.child(WindowFrame::new(group))
            })
    }
}
