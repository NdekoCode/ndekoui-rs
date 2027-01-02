use gpui::{Empty, Role};
use ndekoui_gpui::html;
use ndekoui_gpui::icons::CookieIcon;
use ndekoui_gpui::motion::{PresenceMotion, Target, Transition, use_presence};
use ndekoui_gpui::prelude::*;

use crate::components::lib::demonstration::pressed_quiet_of;
use crate::components::lib::motion_presets::{EASE_OUT_STRONG, fade_presence};
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};

use super::data::SITE_NAME;

fn banner_look() -> Look {
    Look::new()
        .surface_raised()
        .flex()
        .w_full()
        .max_w(rems(42.0))
        .flex_col()
        .gap_3()
        .rounded(theme().radius_xl)
        .p_4()
        .at_container(px(672.0), |look| look.flex_row().items_center().gap_6())
}

const BANNER_PRESENCE: PresenceMotion = PresenceMotion {
    initial: Target {
        opacity: Some(0.0),
        y: Some(12.0),
        ..Target::NONE
    },
    animate: Target {
        opacity: Some(1.0),
        y: Some(0.0),
        ..Target::NONE
    },
    exit: Target {
        opacity: Some(0.0),
        y: Some(8.0),
        ..Target::NONE
    },
    transition: Transition::tween(0.25, EASE_OUT_STRONG),
    delay: 0.0,
    exit_transition: Transition::tween(0.2, EASE_OUT_STRONG),
    exit_delay: 0.0,
};

fn banner_presence_of(should_reduce_motion: bool) -> PresenceMotion {
    if should_reduce_motion {
        return fade_presence();
    }
    BANNER_PRESENCE
}

pub struct ConsentBanner {
    key: Key,
    is_shown: bool,
    pressed: Option<&'static str>,
    on_reject_all: EventHandler<()>,
    on_accept_all: EventHandler<()>,
    on_customize: EventHandler<()>,
}

component!(ConsentBanner);
ndekoui_gpui::default_new!(ConsentBanner);

#[allow(dead_code)]
impl ConsentBanner {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            is_shown: false,
            pressed: None,
            on_reject_all: Callback::new(|_| {}),
            on_accept_all: Callback::new(|_| {}),
            on_customize: Callback::new(|_| {}),
        }
    }

    pub fn is_shown(mut self, is_shown: bool) -> Self {
        self.is_shown = is_shown;
        self
    }

    pub fn pressed(mut self, pressed: &'static str) -> Self {
        self.pressed = Some(pressed);
        self
    }

    pub fn on_reject_all(mut self, on_reject_all: impl Fn(()) + 'static) -> Self {
        self.on_reject_all = Callback::new(on_reject_all);
        self
    }

    pub fn on_accept_all(mut self, on_accept_all: impl Fn(()) + 'static) -> Self {
        self.on_accept_all = Callback::new(on_accept_all);
        self
    }

    pub fn on_customize(mut self, on_customize: impl Fn(()) + 'static) -> Self {
        self.on_customize = Callback::new(on_customize);
        self
    }
}

impl RenderOnce for ConsentBanner {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            is_shown,
            pressed,
            on_reject_all,
            on_accept_all,
            on_customize,
            ..
        } = self;

        let should_reduce_motion = use_prefers_reduced_motion(window, cx);
        let motion = banner_presence_of(should_reduce_motion());
        let presence = use_presence(window, cx, is_shown, motion);
        let is_reject_pressed = pressed == Some("reject");
        let is_accept_pressed = pressed == Some("accept");
        let is_customize_pressed = pressed == Some("customize");
        let reject_look = pressed_quiet_of(is_reject_pressed);
        let accept_look = pressed_quiet_of(is_accept_pressed);
        let customize_look = pressed_quiet_of(is_customize_pressed);
        if presence.is_mounted() {
            div()
                .look(cn([banner_look(), presence.look()]))
                .role(Role::Region)
                .aria_label("Cookie choices")
                .child(
                    html::inline()
                        .look(Look::new().min_w_0().flex_1().text_size(px(13.0)))
                        .child(
                            div()
                                .look(Look::new().font_weight(FontWeight::MEDIUM))
                                .child(format!("Cookies on {SITE_NAME}.")),
                        )
                        .child(
                            " We use the ones the site needs to work. With your yes, we also count visits and remember your reading preferences.",
                        ),
                )
                .child(
                    div()
                        .look(Look::new().flex().flex_wrap().items_center().gap_2())
                        .child(
                            Button::new()
                                .look(reject_look)
                                .r#type("button")
                                .variant(ButtonVariant::Outline)
                                .size(ButtonSize::Sm)
                                .on_click(move |_| on_reject_all.call(()))
                                .child("Reject all"),
                        )
                        .child(
                            Button::new()
                                .look(accept_look)
                                .r#type("button")
                                .variant(ButtonVariant::Outline)
                                .size(ButtonSize::Sm)
                                .on_click(move |_| on_accept_all.call(()))
                                .child("Accept all"),
                        )
                        .child(
                            Button::new()
                                .look(customize_look)
                                .r#type("button")
                                .variant(ButtonVariant::Ghost)
                                .size(ButtonSize::Sm)
                                .data("customize", true)
                                .on_click(move |_| on_customize.call(()))
                                .child("Customize"),
                        ),
                )
                .carried(presence)
                .into_any_element()
        } else {
            Empty.into_any_element()
        }
    }
}

pub struct SettingsLink {
    key: Key,
    is_shown: bool,
    is_pressed: bool,
    on_open: EventHandler<()>,
}

component!(SettingsLink);
ndekoui_gpui::default_new!(SettingsLink);

#[allow(dead_code)]
impl SettingsLink {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            is_shown: false,
            is_pressed: false,
            on_open: Callback::new(|_| {}),
        }
    }

    pub fn is_shown(mut self, is_shown: bool) -> Self {
        self.is_shown = is_shown;
        self
    }

    pub fn is_pressed(mut self, is_pressed: bool) -> Self {
        self.is_pressed = is_pressed;
        self
    }

    pub fn on_open(mut self, on_open: impl Fn(()) + 'static) -> Self {
        self.on_open = Callback::new(on_open);
        self
    }
}

impl RenderOnce for SettingsLink {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            is_shown,
            is_pressed,
            on_open,
            ..
        } = self;

        let presence = use_presence(window, cx, is_shown, fade_presence());
        if presence.is_mounted() {
            div()
                .look(cn([Look::new(), presence.look()]))
                .child(
                    Button::new()
                        .look(pressed_quiet_of(is_pressed))
                        .r#type("button")
                        .variant(ButtonVariant::Ghost)
                        .size(ButtonSize::Sm)
                        .data("cookie-settings", true)
                        .on_click(move |_| on_open.call(()))
                        .child(CookieIcon::new())
                        .child("Cookie settings"),
                )
                .carried(presence)
                .into_any_element()
        } else {
            Empty.into_any_element()
        }
    }
}
