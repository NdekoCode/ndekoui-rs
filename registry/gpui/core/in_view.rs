use ndekoui_gpui::effect::{on_cleanup, start_timeout, use_cleanup_effect};
use ndekoui_gpui::motion::{
    ElementInView, InViewOptions, Reveal, Target, Transition, use_in_view_within, use_reveal,
};
use ndekoui_gpui::prelude::*;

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

/// Read by the children with `use_context::<InViewState>(window, cx)`.
#[derive(Clone, Copy)]
pub struct InViewState {
    view: ElementInView,
    is_viewed: Signal<bool>,
}

impl InViewState {
    pub fn is_visible(&self) -> bool {
        self.view.is_in_view() || self.is_viewed.get()
    }
}

pub struct InView {
    key: Key,
    variants: InViewVariants,
    transition: Option<Transition>,
    view_options: InViewOptions,
    once: bool,
    children: Vec<AnyElement>,
}

component!(InView);
ndekoui_gpui::default_new!(InView);

impl InView {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            variants: InViewVariants::FADE,
            transition: None,
            view_options: InViewOptions::default(),
            once: false,
            children: Vec::new(),
        }
    }

    pub fn variants(mut self, variants: InViewVariants) -> Self {
        self.variants = variants;
        self
    }

    pub fn transition(mut self, transition: Transition) -> Self {
        self.transition = Some(transition);
        self
    }

    pub fn view_options(mut self, view_options: InViewOptions) -> Self {
        self.view_options = view_options;
        self
    }

    pub fn once(mut self, once: bool) -> Self {
        self.once = once;
        self
    }
}

impl ParentElement for InView {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

impl RenderOnce for InView {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let should_reduce_motion = use_prefers_reduced_motion(cx);
        let view = use_in_view_within(window, cx, self.view_options);
        let is_viewed = use_signal(window, cx, || false);
        let state = InViewState { view, is_viewed };
        let reveal = Reveal {
            hidden: self.variants.hidden,
            visible: self.variants.visible,
            transition: self.transition,
            delay: 0.0,
            skips_movement: should_reduce_motion,
        };
        let look = use_reveal(window, cx, &reveal, state.is_visible());
        let duration = reveal.milliseconds().ceil() as u64;
        let once = self.once;
        use_cleanup_effect(window, cx, move || {
            let is_arriving = view.is_in_view();
            if !once || !is_arriving {
                return;
            }
            let timer = start_timeout(move || is_viewed.set(true), duration);
            on_cleanup(move || timer.clear());
        });
        let content = div().look(look).children(self.children);
        let watched = div().relative().child(content).child(view.probe());
        provide(state, watched)
    }
}
