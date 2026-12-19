use leptos::prelude::*;
use ndekoui_leptos::icons::CookieIcon;
use ndekoui_leptos::motion::{PresenceMotion, Target, Transition, use_presence};
use ndekoui_leptos::use_prefers_reduced_motion;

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

/// The classes of a banner button the demonstration presses as `control`.
fn pressed_class_of(
    pressed: Signal<Option<&'static str>>,
    control: &'static str,
) -> Signal<String> {
    Signal::derive(move || {
        let is_pressed = pressed.get() == Some(control);
        pressed_quiet_of(is_pressed).to_string()
    })
}

/// It never covers the page: no backdrop, the article under it still scrolls and reads.
#[component]
pub fn ConsentBanner(
    #[prop(into)] is_shown: Signal<bool>,
    #[prop(into)] pressed: Signal<Option<&'static str>>,
    #[prop(into)] on_reject_all: Callback<()>,
    #[prop(into)] on_accept_all: Callback<()>,
    #[prop(into)] on_customize: Callback<()>,
) -> impl IntoView {
    let should_reduce_motion = use_prefers_reduced_motion();
    let motion = Signal::derive(move || banner_presence_of(should_reduce_motion.get()));
    let presence = use_presence(is_shown, motion);
    let reject_class = pressed_class_of(pressed, "reject");
    let accept_class = pressed_class_of(pressed, "accept");
    let customize_class = pressed_class_of(pressed, "customize");
    let lead = format!("Cookies on {SITE_NAME}.");
    let lead = StoredValue::new(lead);
    view! {
        <Show when=move || presence.is_mounted()>
            <div
                role="region"
                aria-label="Cookie choices"
                class=BANNER
                style=move || presence.style()
                node_ref=presence.node()
            >
                <p class="min-w-0 flex-1 text-[13px] text-pretty">
                    <span class="font-medium">{lead.get_value()}</span>
                    " We use the ones the site needs to work. With your yes, we also count visits and remember your reading preferences."
                </p>
                <div class="flex flex-wrap items-center gap-2">
                    <Button
                        r#type="button"
                        variant=ButtonVariant::Outline
                        size=ButtonSize::Sm
                        attr:data-reject-all="true"
                        on_click=move |_| on_reject_all.run(())
                        class=reject_class
                    >
                        "Reject all"
                    </Button>
                    <Button
                        r#type="button"
                        variant=ButtonVariant::Outline
                        size=ButtonSize::Sm
                        on_click=move |_| on_accept_all.run(())
                        class=accept_class
                    >
                        "Accept all"
                    </Button>
                    <Button
                        r#type="button"
                        variant=ButtonVariant::Ghost
                        size=ButtonSize::Sm
                        attr:data-customize="true"
                        on_click=move |_| on_customize.run(())
                        class=customize_class
                    >
                        "Customize"
                    </Button>
                </div>
            </div>
        </Show>
    }
}

/// What the banner leaves behind once a choice is saved: the way back to it.
#[component]
pub fn SettingsLink(
    #[prop(into)] is_shown: Signal<bool>,
    #[prop(into)] is_pressed: Signal<bool>,
    #[prop(into)] on_open: Callback<()>,
) -> impl IntoView {
    let presence = use_presence(is_shown, fade_presence());
    let link_class = Signal::derive(move || pressed_quiet_of(is_pressed.get()).to_string());
    view! {
        <Show when=move || presence.is_mounted()>
            <div
                class="pointer-events-auto"
                style=move || presence.style()
                node_ref=presence.node()
            >
                <Button
                    r#type="button"
                    variant=ButtonVariant::Ghost
                    size=ButtonSize::Sm
                    attr:data-cookie-settings="true"
                    on_click=move |_| on_open.run(())
                    class=link_class
                >
                    <CookieIcon />
                    "Cookie settings"
                </Button>
            </div>
        </Show>
    }
}
