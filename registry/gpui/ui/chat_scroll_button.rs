use gpui::{BoxShadow, black};
use ndekoui_gpui::icons::ChevronDownIcon;
use ndekoui_gpui::motion::{CubicBezier, PresenceMotion, Target, Transition, use_presence};
use ndekoui_gpui::prelude::*;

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

const LABEL: &str = "Scroll to the latest message";

fn button() -> Look {
    let shade = black().opacity(0.06);
    let far = BoxShadow::new(px(0.0), px(4.0), shade)
        .blur_radius(px(6.0))
        .spread_radius(px(-1.0));
    let near = BoxShadow::new(px(0.0), px(2.0), shade)
        .blur_radius(px(4.0))
        .spread_radius(px(-2.0));
    Look::new().shadow_css(&[far, near])
}

fn presence_of(should_reduce_motion: bool) -> PresenceMotion {
    if should_reduce_motion {
        return FADE_PRESENCE;
    }
    RISE_PRESENCE
}

pub struct ScrollButton {
    key: Key,
    variant: ButtonVariant,
    size: ButtonSize,
    label: SharedString,
    wrapper_look: Look,
    look: Look,
}

component!(ScrollButton);
ndekoui_gpui::default_new!(ScrollButton);

impl ScrollButton {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            variant: ButtonVariant::Outline,
            size: ButtonSize::Icon,
            label: SharedString::from(LABEL),
            wrapper_look: Look::new(),
            look: Look::new(),
        }
    }

    pub fn variant(mut self, variant: ButtonVariant) -> Self {
        self.variant = variant;
        self
    }

    pub fn size(mut self, size: ButtonSize) -> Self {
        self.size = size;
        self
    }

    pub fn label(mut self, label: impl Into<SharedString>) -> Self {
        self.label = label.into();
        self
    }

    pub fn wrapper_look(mut self, wrapper_look: Look) -> Self {
        self.wrapper_look = wrapper_look;
        self
    }

    pub fn look(mut self, look: Look) -> Self {
        self.look = look;
        self
    }
}

impl RenderOnce for ScrollButton {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let stick = use_chat_container(window, cx);
        let should_reduce_motion = use_prefers_reduced_motion(cx);
        let motion = presence_of(should_reduce_motion);
        let is_visible = !stick.is_at_bottom();
        let presence = use_presence(window, cx, is_visible, motion);
        if !presence.is_mounted() {
            return div().into_any_element();
        }
        let button = Button::new()
            .variant(self.variant)
            .size(self.size)
            .aria_label(self.label)
            .look(cn([button(), self.look]))
            .on_click(move |_| stick.scroll_to_bottom())
            .child(ChevronDownIcon::new());
        let wrapper = Look::new().flex();
        div()
            .look(cn([wrapper, self.wrapper_look, presence.look()]))
            .child(button)
            .child(presence.probe())
            .into_any_element()
    }
}
