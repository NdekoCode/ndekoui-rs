use dioxus::prelude::*;
use ndekoui_dioxus::icons::CookieIcon;
use ndekoui_dioxus::motion::{PresenceMotion, Target, Transition, use_presence};
use ndekoui_dioxus::use_prefers_reduced_motion;

use crate::components::lib::demonstration::pressed_quiet_of;
use crate::components::lib::motion_presets::{EASE_OUT_STRONG, fade_presence};
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};

use super::data::SITE_NAME;

const BANNER: &str = "surface-raised pointer-events-auto flex w-full max-w-2xl flex-col gap-3 rounded-xl p-4 @2xl:flex-row @2xl:items-center @2xl:gap-6";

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

/// It never covers the page: no backdrop, the article under it still scrolls and reads.
#[component]
pub fn ConsentBanner(
    is_shown: bool,
    pressed: Option<&'static str>,
    on_reject_all: EventHandler<()>,
    on_accept_all: EventHandler<()>,
    on_customize: EventHandler<()>,
) -> Element {
    let should_reduce_motion = use_prefers_reduced_motion();
    let motion = banner_presence_of(should_reduce_motion());
    let presence = use_presence(is_shown, motion);
    let is_reject_pressed = pressed == Some("reject");
    let is_accept_pressed = pressed == Some("accept");
    let is_customize_pressed = pressed == Some("customize");
    let reject_class = pressed_quiet_of(is_reject_pressed);
    let accept_class = pressed_quiet_of(is_accept_pressed);
    let customize_class = pressed_quiet_of(is_customize_pressed);
    rsx! {
        if presence.is_mounted() {
            div {
                role: "region",
                aria_label: "Cookie choices",
                class: BANNER,
                style: presence.style(),
                "data-ndekoui-presence": presence.mark(),
                onmounted: move |event| presence.on_mounted(event),
                p { class: "min-w-0 flex-1 text-[13px] text-pretty",
                    span { class: "font-medium", "Cookies on {SITE_NAME}." }
                    " We use the ones the site needs to work. With your yes, we also count visits and remember your reading preferences."
                }
                div { class: "flex flex-wrap items-center gap-2",
                    Button {
                        r#type: "button",
                        variant: ButtonVariant::Outline,
                        size: ButtonSize::Sm,
                        "data-reject-all": "true",
                        onclick: move |_| on_reject_all.call(()),
                        class: reject_class,
                        "Reject all"
                    }
                    Button {
                        r#type: "button",
                        variant: ButtonVariant::Outline,
                        size: ButtonSize::Sm,
                        onclick: move |_| on_accept_all.call(()),
                        class: accept_class,
                        "Accept all"
                    }
                    Button {
                        r#type: "button",
                        variant: ButtonVariant::Ghost,
                        size: ButtonSize::Sm,
                        "data-customize": "true",
                        onclick: move |_| on_customize.call(()),
                        class: customize_class,
                        "Customize"
                    }
                }
            }
        }
    }
}

/// What the banner leaves behind once a choice is saved: the way back to it.
#[component]
pub fn SettingsLink(is_shown: bool, is_pressed: bool, on_open: EventHandler<()>) -> Element {
    let presence = use_presence(is_shown, fade_presence());
    rsx! {
        if presence.is_mounted() {
            div {
                class: "pointer-events-auto",
                style: presence.style(),
                "data-ndekoui-presence": presence.mark(),
                onmounted: move |event| presence.on_mounted(event),
                Button {
                    r#type: "button",
                    variant: ButtonVariant::Ghost,
                    size: ButtonSize::Sm,
                    "data-cookie-settings": "true",
                    onclick: move |_| on_open.call(()),
                    class: pressed_quiet_of(is_pressed),
                    CookieIcon {}
                    "Cookie settings"
                }
            }
        }
    }
}
