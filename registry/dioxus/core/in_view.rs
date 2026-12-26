use dioxus::prelude::*;
use ndekoui_dioxus::effect::{on_cleanup, start_timeout, use_cleanup_effect};
use ndekoui_dioxus::motion::{
    ElementInView, InViewOptions, Reveal, Target, Transition, use_in_view_within, use_reveal,
};
use ndekoui_dioxus::use_prefers_reduced_motion;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct InViewVariants {
    pub hidden: Target,
    pub visible: Target,
}

impl InViewVariants {
    pub const FADE: Self = Self {
        hidden: Target {
            opacity: Some(0.0),
            ..Target::NONE
        },
        visible: Target {
            opacity: Some(1.0),
            ..Target::NONE
        },
    };
}

#[derive(Clone, Copy)]
pub struct InViewState {
    view: ElementInView,
    is_viewed: Signal<bool>,
}

impl InViewState {
    pub fn is_visible(&self) -> bool {
        let is_viewed = self.is_viewed;
        self.view.is_in_view() || is_viewed()
    }
}

#[component]
pub fn InView(
    #[props(default = InViewVariants::FADE)] variants: InViewVariants,
    transition: Option<Transition>,
    #[props(default)] view_options: InViewOptions,
    #[props(default)] once: bool,
    children: Element,
) -> Element {
    let should_reduce_motion = use_prefers_reduced_motion();
    let view = use_in_view_within(view_options);
    let mut is_viewed = use_signal(|| false);
    let state = use_context_provider(|| InViewState { view, is_viewed });
    let reveal = Reveal {
        hidden: variants.hidden,
        visible: variants.visible,
        transition,
        delay: 0.0,
        skips_movement: should_reduce_motion(),
    };
    let style = use_reveal(&reveal, state.is_visible());
    let duration = reveal.milliseconds().ceil() as u64;
    use_cleanup_effect(move || {
        let is_arriving = view.is_in_view();
        if !once || !is_arriving {
            return;
        }
        let timer = start_timeout(move || is_viewed.set(true), duration);
        on_cleanup(move || timer.clear());
    });

    rsx! {
        div {
            "data-ndekoui-script": view.mark(),
            onmounted: move |event| view.on_mounted(event),
            style,
            {children}
        }
    }
}
