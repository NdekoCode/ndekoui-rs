use gpui::{KeyDownEvent, Role};
use ndekoui_gpui::control::prevent_default;
use ndekoui_gpui::html;
use ndekoui_gpui::icons::LoaderCircleIcon;
use ndekoui_gpui::motion::{
    CubicBezier, PresenceMode, PresenceMotion, PresenceRow, SpringOptions, Target, Transition,
    use_presence_list, use_row_presence,
};
use ndekoui_gpui::prelude::*;

use crate::components::lib::demonstration::pressed_quiet_of;
use crate::components::ui::animated_size::{AnimatedSize, AnimatedSizeAs, SizeAxis};
use crate::components::ui::brand_tile::{BrandTile, BrandTileSize};
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::chat_motion::{Fold, Swap};

use super::data::{EMAIL, LinkStatus, Provider, ProviderId};
use super::session::SecurityState;
use super::settings_frame::surface_look;

const SPINNER: &str = "spinner";

const SCALE_SPRING: Transition = Transition::Spring(SpringOptions::physical(550.0, 30.0, 1.0));

const OPACITY_EASE: CubicBezier = CubicBezier::new(0.25, 0.1, 0.35, 1.0);

const OPACITY_TWEEN: Transition = Transition::tween(0.3, OPACITY_EASE);

const SPINNER_HIDDEN: Target = Target {
    opacity: Some(0.0),
    scale: Some(0.6),
    opacity_transition: Some(OPACITY_TWEEN),
    ..Target::NONE
};

const SPINNER_SHOWN: Target = Target {
    opacity: Some(1.0),
    scale: Some(1.0),
    opacity_transition: Some(OPACITY_TWEEN),
    ..Target::NONE
};

const FADED: Target = Target {
    opacity: Some(0.0),
    ..Target::NONE
};

const SHOWN: Target = Target {
    opacity: Some(1.0),
    ..Target::NONE
};

const SPINNER_IN: PresenceMotion = PresenceMotion {
    initial: SPINNER_HIDDEN,
    animate: SPINNER_SHOWN,
    exit: SPINNER_HIDDEN,
    transition: SCALE_SPRING,
    delay: 0.0,
    exit_transition: SCALE_SPRING,
    exit_delay: 0.0,
};

const SPINNER_FADE: PresenceMotion = PresenceMotion {
    initial: FADED,
    animate: SHOWN,
    exit: FADED,
    transition: OPACITY_TWEEN,
    delay: 0.0,
    exit_transition: OPACITY_TWEEN,
    exit_delay: 0.0,
};

fn spinner_motion_of(should_reduce_motion: bool) -> PresenceMotion {
    if should_reduce_motion {
        return SPINNER_FADE;
    }
    SPINNER_IN
}

fn spinners_of(is_connecting: bool) -> Vec<&'static str> {
    if !is_connecting {
        return Vec::new();
    }
    vec![SPINNER]
}

fn spinner_key_of(key: &&'static str) -> &'static str {
    key
}

fn status_line_of(provider: &Provider) -> String {
    if provider.status == LinkStatus::Connected {
        return format!(
            "Signed in as {} since {}",
            provider.account, provider.connected_since
        );
    }
    if provider.status == LinkStatus::Connecting {
        return format!("Waiting for {} to send you back", provider.name);
    }
    "Not connected".to_string()
}

fn action_label_of(status: LinkStatus) -> String {
    let label = match status {
        LinkStatus::Connected => "Disconnect",
        LinkStatus::Connecting => "Connecting",
        LinkStatus::Disconnected => "Connect",
    };
    label.to_string()
}

fn press_key_of(provider: &Provider) -> String {
    let id = provider.id.value();
    if provider.status == LinkStatus::Connected {
        return format!("disconnect-{id}");
    }
    format!("connect-{id}")
}

struct Spinner {
    key: Key,
    presence: PresenceRow,
    motion: PresenceMotion,
}

component!(Spinner);

impl Spinner {
    #[track_caller]
    pub fn new(presence: PresenceRow, motion: PresenceMotion) -> Self {
        Self {
            key: Key::here(),
            presence,
            motion,
        }
    }
}

impl RenderOnce for Spinner {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            presence, motion, ..
        } = self;

        let presence = use_row_presence(window, cx, presence, motion);
        div()
            .look(cn([Look::new().flex(), presence.look()]))
            .child(LoaderCircleIcon::new().look(Look::new().animate(Animation::Spin)))
            .carried(presence)
    }
}

struct ProviderAction {
    key: Key,
    provider: Provider,
    pressed: Option<&'static str>,
    on_press: EventHandler<Provider>,
}

component!(ProviderAction);

impl ProviderAction {
    #[track_caller]
    pub fn new(provider: Provider) -> Self {
        Self {
            key: Key::here(),
            provider,
            pressed: None,
            on_press: Callback::new(|_| {}),
        }
    }

    pub fn pressed(mut self, pressed: Option<&'static str>) -> Self {
        self.pressed = pressed;
        self
    }

    pub fn on_press(mut self, on_press: impl Fn(Provider) + 'static) -> Self {
        self.on_press = Callback::new(on_press);
        self
    }
}

impl RenderOnce for ProviderAction {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            provider,
            pressed,
            on_press,
            ..
        } = self;

        let should_reduce_motion = use_prefers_reduced_motion(window, cx);
        let motion = spinner_motion_of(should_reduce_motion());
        let label = action_label_of(provider.status);
        let is_connecting = provider.status == LinkStatus::Connecting;
        let spinners = spinners_of(is_connecting);
        let list = use_presence_list(
            window,
            cx,
            &spinners,
            spinner_key_of,
            PresenceMode::PopLayout,
        );
        let rows = list.rows();
        let press_key = press_key_of(&provider);
        let is_pressed = pressed == Some(press_key.as_str());
        let button_look = cn([
            Look::new().when_data("disabled", |look| look.opacity(1.0)),
            pressed_quiet_of(is_pressed),
        ]);
        Button::new()
            .look(button_look)
            .r#type("button")
            .size(ButtonSize::Sm)
            .variant(ButtonVariant::Outline)
            .data(format!("provider-action={}", provider.id.value()), true)
            .disabled(is_connecting)
            .focusable_when_disabled(true)
            .on_click(move |_| on_press.call(provider))
            .child(
                AnimatedSize::new()
                    .r#as(AnimatedSizeAs::Span)
                    .axis(SizeAxis::Width)
                    .content_look(Look::new().relative().flex().items_center().gap_1p5())
                    .children(
                        rows.into_iter()
                            .map(|row| Spinner::new(row.presence, motion).key(row.key)),
                    )
                    .child(
                        Swap::new()
                            .swap_key(label.clone())
                            .content(move || label.clone()),
                    ),
            )
    }
}

struct LastWayConfirm {
    key: Key,
    id: ProviderId,
    name: &'static str,
    pressed: Option<&'static str>,
    on_keep: EventHandler<()>,
    on_confirm: EventHandler<ProviderId>,
}

component!(LastWayConfirm);

impl LastWayConfirm {
    #[track_caller]
    pub fn new(id: ProviderId) -> Self {
        Self {
            key: Key::here(),
            id,
            name: "",
            pressed: None,
            on_keep: Callback::new(|_| {}),
            on_confirm: Callback::new(|_| {}),
        }
    }

    pub fn name(mut self, name: &'static str) -> Self {
        self.name = name;
        self
    }

    pub fn pressed(mut self, pressed: Option<&'static str>) -> Self {
        self.pressed = pressed;
        self
    }

    pub fn on_keep(mut self, on_keep: impl Fn(()) + 'static) -> Self {
        self.on_keep = Callback::new(on_keep);
        self
    }

    pub fn on_confirm(mut self, on_confirm: impl Fn(ProviderId) + 'static) -> Self {
        self.on_confirm = Callback::new(on_confirm);
        self
    }
}

impl RenderOnce for LastWayConfirm {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self {
            id,
            name,
            pressed,
            on_keep,
            on_confirm,
            ..
        } = self;

        let keep_key = format!("keep-{}", id.value());
        let is_keep_pressed = pressed == Some(keep_key.as_str());
        let keep_look = pressed_quiet_of(is_keep_pressed);
        let keep_on_escape = {
            let on_keep = on_keep.clone();
            move |event: KeyDownEvent| {
                let key = html::key_of(&event).to_string();
                if key != "Escape" {
                    return;
                }
                prevent_default();
                on_keep.call(());
            }
        };
        html::tag()
            .look(
                Look::new()
                    .bg(theme().warning.opacity(0.1))
                    .mx_4()
                    .mb_3()
                    .flex()
                    .flex_col()
                    .gap_3()
                    .rounded(theme().radius_lg)
                    .p_3(),
            )
            .role(Role::Group)
            .aria_label(format!("Disconnect {name}"))
            .on_key_down(keep_on_escape)
            .child(
                html::inline()
                    .look(Look::new().text_size(px(13.0)))
                    .child(
                        div()
                            .look(Look::new().font_weight(FontWeight::MEDIUM))
                            .child(format!("{name} is your only way to sign in.")),
                    )
                    .child(format!(
                        " Disconnect it and you sign in with a link sent to {EMAIL} instead."
                    )),
            )
            .child(
                div()
                    .look(Look::new().flex().flex_wrap().justify_end().gap_2())
                    .child(
                        Button::new()
                            .look(keep_look)
                            .r#type("button")
                            .variant(ButtonVariant::Ghost)
                            .size(ButtonSize::Sm)
                            .data(format!("keep={}", id.value()), true)
                            .on_click(move |_| on_keep.call(()))
                            .child(format!("Keep {name}")),
                    )
                    .child(
                        Button::new()
                            .r#type("button")
                            .variant(ButtonVariant::Destructive)
                            .size(ButtonSize::Sm)
                            .on_click(move |_| on_confirm.call(id))
                            .child("Disconnect anyway"),
                    ),
            )
    }
}

struct ProviderRow {
    key: Key,
    provider: Provider,
    is_confirming: bool,
    pressed: Option<&'static str>,
    on_press: EventHandler<Provider>,
    on_keep: EventHandler<()>,
    on_confirm: EventHandler<ProviderId>,
}

component!(ProviderRow);

impl ProviderRow {
    #[track_caller]
    pub fn new(provider: Provider) -> Self {
        Self {
            key: Key::here(),
            provider,
            is_confirming: false,
            pressed: None,
            on_press: Callback::new(|_| {}),
            on_keep: Callback::new(|_| {}),
            on_confirm: Callback::new(|_| {}),
        }
    }

    pub fn is_confirming(mut self, is_confirming: bool) -> Self {
        self.is_confirming = is_confirming;
        self
    }

    pub fn pressed(mut self, pressed: Option<&'static str>) -> Self {
        self.pressed = pressed;
        self
    }

    pub fn on_press(mut self, on_press: impl Fn(Provider) + 'static) -> Self {
        self.on_press = Callback::new(on_press);
        self
    }

    pub fn on_keep(mut self, on_keep: impl Fn(()) + 'static) -> Self {
        self.on_keep = Callback::new(on_keep);
        self
    }

    pub fn on_confirm(mut self, on_confirm: impl Fn(ProviderId) + 'static) -> Self {
        self.on_confirm = Callback::new(on_confirm);
        self
    }
}

impl RenderOnce for ProviderRow {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self {
            provider,
            is_confirming,
            pressed,
            on_press,
            on_keep,
            on_confirm,
            ..
        } = self;

        let status_line = status_line_of(&provider);
        div()
            .look(Look::new().flex().flex_col())
            .child(
                div()
                    .look(
                        Look::new()
                            .flex()
                            .flex_wrap()
                            .items_center()
                            .gap_x_3()
                            .gap_y_2()
                            .px_4()
                            .py_3(),
                    )
                    .child(
                        BrandTile::new()
                            .brand(provider.brand)
                            .size(BrandTileSize::Xl),
                    )
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .flex()
                                    .min_w_0()
                                    .flex_1()
                                    .flex_basis(rems(11.0))
                                    .flex_col()
                                    .gap_0p5(),
                            )
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .text_size(px(13.0))
                                            .font_weight(FontWeight::MEDIUM),
                                    )
                                    .child(provider.name),
                            )
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .text_color(theme().muted_foreground)
                                            .flex()
                                            .min_w_0()
                                            .text_xs()
                                            .line_height(rems(1.0)),
                                    )
                                    .child(
                                        Swap::new()
                                            .look(Look::new().min_w_0())
                                            .swap_key(status_line.clone())
                                            .content(move || status_line.clone()),
                                    ),
                            ),
                    )
                    .child(
                        ProviderAction::new(provider)
                            .pressed(pressed)
                            .on_press(move |event| on_press.call(event)),
                    ),
            )
            .child(
                Fold::new().open(is_confirming).child(
                    LastWayConfirm::new(provider.id)
                        .name(provider.name)
                        .pressed(pressed)
                        .on_keep(move |event| on_keep.call(event))
                        .on_confirm(move |event| on_confirm.call(event)),
                ),
            )
    }
}

pub struct SignInWays {
    key: Key,
    state: SecurityState,
    pressed: Option<&'static str>,
    on_connect: EventHandler<ProviderId>,
    on_disconnect: EventHandler<ProviderId>,
    on_confirm_disconnect: EventHandler<ProviderId>,
    on_keep: EventHandler<()>,
}

component!(SignInWays);

#[allow(dead_code)]
impl SignInWays {
    #[track_caller]
    pub fn new(state: SecurityState) -> Self {
        Self {
            key: Key::here(),
            state,
            pressed: None,
            on_connect: Callback::new(|_| {}),
            on_disconnect: Callback::new(|_| {}),
            on_confirm_disconnect: Callback::new(|_| {}),
            on_keep: Callback::new(|_| {}),
        }
    }

    pub fn pressed(mut self, pressed: Option<&'static str>) -> Self {
        self.pressed = pressed;
        self
    }

    pub fn on_connect(mut self, on_connect: impl Fn(ProviderId) + 'static) -> Self {
        self.on_connect = Callback::new(on_connect);
        self
    }

    pub fn on_disconnect(mut self, on_disconnect: impl Fn(ProviderId) + 'static) -> Self {
        self.on_disconnect = Callback::new(on_disconnect);
        self
    }

    pub fn on_confirm_disconnect(
        mut self,
        on_confirm_disconnect: impl Fn(ProviderId) + 'static,
    ) -> Self {
        self.on_confirm_disconnect = Callback::new(on_confirm_disconnect);
        self
    }

    pub fn on_keep(mut self, on_keep: impl Fn(()) + 'static) -> Self {
        self.on_keep = Callback::new(on_keep);
        self
    }
}

impl RenderOnce for SignInWays {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self {
            state,
            pressed,
            on_connect,
            on_disconnect,
            on_confirm_disconnect,
            on_keep,
            ..
        } = self;

        let press = move |provider: Provider| {
            if provider.status == LinkStatus::Connected {
                on_disconnect.call(provider.id);
                return;
            }
            on_connect.call(provider.id);
        };
        let list_look = cn([
            surface_look(),
            Look::new()
                .children_look(|look| {
                    look.not_last(|look| {
                        look.border_b(theme().hairline).border_color(theme().border)
                    })
                })
                .flex()
                .flex_col(),
        ]);
        let confirming_id = state.confirming_id;
        div()
            .look(list_look)
            .role(Role::List)
            .children(state.providers.into_iter().map(|provider| {
                ProviderRow::new(provider)
                    .key(provider.name)
                    .is_confirming(confirming_id == Some(provider.id))
                    .pressed(pressed)
                    .on_press(press.clone())
                    .on_keep({
                        let on_keep = on_keep.clone();
                        move |event| on_keep.call(event)
                    })
                    .on_confirm({
                        let on_confirm_disconnect = on_confirm_disconnect.clone();
                        move |event| on_confirm_disconnect.call(event)
                    })
            }))
    }
}
