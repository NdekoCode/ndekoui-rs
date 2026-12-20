use dioxus::prelude::*;
use ndekoui_dioxus::effect::{on_cleanup, start_timeout, use_cleanup_effect};
use ndekoui_dioxus::motion::{
    ElementInView, InViewOptions, Reveal, Target, Transition, use_in_view_within, use_reveal,
};
use ndekoui_dioxus::use_prefers_reduced_motion;

/// The two looks of the element, out of view and in view.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct InViewVariants {
    pub hidden: Target,
    pub visible: Target,
}

impl InViewVariants {
    /// A fade.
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

/// What the elements inside an `InView` read to move with it, as motion
/// hands its variants down.
#[derive(Clone, Copy)]
pub struct InViewState {
    view: ElementInView,
    is_viewed: Signal<bool>,
}

impl InViewState {
    /// Whether the `InView` shows its visible look.
    pub fn is_visible(&self) -> bool {
        let is_viewed = self.is_viewed;
        self.view.is_in_view() || is_viewed()
    }
}

/// Moves its content from a hidden look to a visible one as it comes into
/// view, and back as it leaves, unless `once` or `view_options` keep it
/// visible. Under reduced motion only the fades and blurs are played.
#[component]
pub fn InView(
    /// The hidden and the visible look: a fade by default.
    #[props(default = InViewVariants::FADE)]
    variants: InViewVariants,
    /// How it moves between them. By default each property takes motion's
    /// own transition.
    transition: Option<Transition>,
    /// When it counts as in view: the area, its margin, the share that must
    /// show, and whether it is seen once for all.
    #[props(default)]
    view_options: InViewOptions,
    /// Stays visible once the move to the visible look has ended.
    #[props(default)]
    once: bool,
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
