// Adapted from prompt-kit (MIT, Copyright (c) 2025 Julien Thibeaut).
use leptos::prelude::*;
use ndekoui_leptos::cn;
use ndekoui_leptos::icons::ChevronDownIcon;
use ndekoui_leptos::motion::{CubicBezier, PresenceMotion, Target, Transition, use_presence};
use ndekoui_leptos::use_prefers_reduced_motion;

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

/// The button rises in and sinks out; with reduced motion it only fades.
fn presence_of(should_reduce_motion: bool) -> PresenceMotion {
    if should_reduce_motion {
        return FADE_PRESENCE;
    }
    RISE_PRESENCE
}

/// A round button that appears once the reader scrolls up a
/// `ChatContainerRoot`, and springs the list back down to its newest
/// message. Attributes added with `attr:` land on the element that appears
/// and leaves.
#[component]
pub fn ScrollButton(
    #[prop(into, default = ButtonVariant::Outline.into())] variant: Signal<ButtonVariant>,
    #[prop(into, default = ButtonSize::Icon.into())] size: Signal<ButtonSize>,
    /// What the button does, for screen readers.
    #[prop(into, default = String::from(LABEL).into())]
    label: Signal<String>,
    /// Classes of the element that appears and leaves, to place it over the
    /// list.
    #[prop(into, optional)]
    wrapper_class: MaybeProp<String>,
    #[prop(into, optional)] class: MaybeProp<String>,
) -> impl IntoView {
    let stick = use_chat_container();
    let should_reduce_motion = use_prefers_reduced_motion();
    let motion = Signal::derive(move || presence_of(should_reduce_motion.get()));
    let is_visible = Signal::derive(move || !stick.is_at_bottom());
    let presence = use_presence(is_visible, motion);
    let wrapper_classes = move || {
        let caller_class = wrapper_class.get();
        let caller_classes = caller_class.unwrap_or_default();
        cn(&[WRAPPER, &caller_classes])
    };
    let classes = Signal::derive(move || {
        let caller_class = class.get();
        let caller_classes = caller_class.unwrap_or_default();
        cn(&[BUTTON, &caller_classes])
    });
    let scroll_down = move |_| stick.scroll_to_bottom();

    view! {
        <Show when=move || presence.is_mounted()>
            <div
                data-slot="scroll-button"
                class=wrapper_classes
                style=move || presence.style()
                node_ref=presence.node()
            >
                <Button
                    r#type="button"
                    variant=variant
                    size=size
                    attr:aria-label=label
                    on_click=scroll_down
                    class=classes
                >
                    <ChevronDownIcon />
                </Button>
            </div>
        </Show>
    }
}
