use leptos::context::Provider;
use leptos::prelude::*;
use ndekoui_leptos::effect::start_timeout;
use ndekoui_leptos::motion::{
    ElementNode, InViewOptions, Reveal, Target, Transition, use_in_view_within, use_reveal,
};
use ndekoui_leptos::use_prefers_reduced_motion;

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

#[allow(dead_code, reason = "an app reads it only where elements move along")]
#[derive(Clone, Copy)]
pub struct InViewState {
    pub is_visible: Signal<bool>,
}

#[component]
pub fn InView(
    children: Children,
    #[prop(default = InViewVariants::FADE)] variants: InViewVariants,
    #[prop(optional)] transition: Option<Transition>,
    #[prop(optional)] view_options: InViewOptions,
    #[prop(optional)] once: bool,
) -> impl IntoView {
    let node = ElementNode::new();
    let should_reduce_motion = use_prefers_reduced_motion();
    let is_in_view = use_in_view_within(node, view_options);
    let is_viewed = RwSignal::new(false);
    let is_visible = Signal::derive(move || is_in_view.get() || is_viewed.get());
    let reveal = Signal::derive(move || Reveal {
        hidden: variants.hidden,
        visible: variants.visible,
        transition,
        delay: 0.0,
        skips_movement: should_reduce_motion.get(),
    });
    let style = use_reveal(reveal, is_visible);
    Effect::new(move |_| {
        let is_arriving = is_in_view.get();
        if !once || !is_arriving {
            return;
        }
        let duration = reveal.get_untracked().milliseconds();
        let whole_milliseconds = duration.ceil() as u64;
        let timer = start_timeout(move || is_viewed.set(true), whole_milliseconds);
        on_cleanup(move || timer.clear());
    });

    view! {
        <div node_ref=node style=style>
            <Provider value=InViewState { is_visible }>{children()}</Provider>
        </div>
    }
}
