use dioxus::prelude::*;
use ndekoui_dioxus::cn;
use ndekoui_dioxus::icons::ChevronDownIcon;
use ndekoui_dioxus::motion::{CubicBezier, PresenceMotion, Target, Transition, use_presence};
use ndekoui_dioxus::use_prefers_reduced_motion;

use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::chat_container::use_chat_container;

const EASE: CubicBezier = CubicBezier::new(0.23, 1.0, 0.32, 1.0);

const ENTER: Transition = Transition::tween(0.2, EASE);

const EXIT: Transition = Transition::tween(0.12, EASE);

const RISE_HIDDEN: Target = Target {
    opacity: Some(0.0),
    y: Some(8.0),
    scale: Some(0.95),
    ..Target::NONE
};

const RISE_SHOWN: Target = Target {
    opacity: Some(1.0),
    y: Some(0.0),
    scale: Some(1.0),
    ..Target::NONE
};

const FADE_HIDDEN: Target = Target {
    opacity: Some(0.0),
    ..Target::NONE
};

const FADE_SHOWN: Target = Target {
    opacity: Some(1.0),
    ..Target::NONE
};

const RISE_PRESENCE: PresenceMotion = PresenceMotion {
    initial: RISE_HIDDEN,
    animate: RISE_SHOWN,
    exit: RISE_HIDDEN,
    transition: ENTER,
    delay: 0.0,
    exit_transition: EXIT,
    exit_delay: 0.0,
};

const FADE_PRESENCE: PresenceMotion = PresenceMotion {
    initial: FADE_HIDDEN,
    animate: FADE_SHOWN,
    exit: FADE_HIDDEN,
    transition: ENTER,
    delay: 0.0,
    exit_transition: EXIT,
    exit_delay: 0.0,
};

const WRAPPER: &str = "z-10 inline-flex";

const BUTTON: &str = "shadow-md shadow-black/6";

const LABEL: &str = "Scroll to the latest message";

fn presence_of(should_reduce_motion: bool) -> PresenceMotion {
    if should_reduce_motion {
        return FADE_PRESENCE;
    }
    RISE_PRESENCE
}

#[component]
pub fn ScrollButton(
    #[props(default = ButtonVariant::Outline)] variant: ButtonVariant,
    #[props(default = ButtonSize::Icon)] size: ButtonSize,
    #[props(into, default = String::from(LABEL))] label: String,
    #[props(into)] wrapper_class: Option<String>,
    #[props(into)] class: Option<String>,
    #[props(extends = GlobalAttributes)] attributes: Vec<Attribute>,
) -> Element {
    let stick = use_chat_container();
    let should_reduce_motion = use_prefers_reduced_motion();
    let motion = presence_of(should_reduce_motion());
    let is_visible = !stick.is_at_bottom();
    let presence = use_presence(is_visible, motion);
    let caller_wrapper_classes = wrapper_class.unwrap_or_default();
    let wrapper_classes = cn(&[WRAPPER, &caller_wrapper_classes]);
    let caller_classes = class.unwrap_or_default();
    let classes = cn(&[BUTTON, &caller_classes]);

    rsx! {
        if presence.is_mounted() {
            div {
                "data-slot": "scroll-button",
                class: wrapper_classes,
                style: presence.style(),
                "data-ndekoui-presence": presence.mark(),
                onmounted: move |event| presence.on_mounted(event),
                Button {
                    r#type: "button",
                    variant,
                    size,
                    onclick: move |_| stick.scroll_to_bottom(),
                    class: classes,
                    attributes,
                    aria_label: label,
                    ChevronDownIcon {}
                }
            }
        }
    }
}
