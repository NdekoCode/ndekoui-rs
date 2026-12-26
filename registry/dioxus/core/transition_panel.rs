use dioxus::prelude::*;
use ndekoui_dioxus::motion::{
    CubicBezier, PresenceMotion, PresenceRow, Target, Transition, use_row_presence, use_swap,
    without_moves,
};
use ndekoui_dioxus::{cn, use_prefers_reduced_motion};

const DEFAULT_TRANSITION: Transition =
    Transition::tween(0.3, CubicBezier::new(0.25, 0.1, 0.35, 1.0));

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct TransitionPanelVariants {
    pub enter: Target,
    pub center: Target,
    pub exit: Target,
}

impl Default for TransitionPanelVariants {
    fn default() -> Self {
        Self {
            enter: Target::NONE,
            center: Target::NONE,
            exit: Target::NONE,
        }
    }
}

fn panel_motion(
    variants: TransitionPanelVariants,
    transition: Transition,
    should_reduce_motion: bool,
) -> PresenceMotion {
    let motion = PresenceMotion {
        initial: variants.enter,
        animate: variants.center,
        exit: variants.exit,
        transition,
        delay: 0.0,
        exit_transition: transition,
        exit_delay: 0.0,
    };
    if should_reduce_motion {
        return without_moves(motion);
    }
    motion
}

fn key_of_index(index: &usize) -> usize {
    *index
}

#[component]
pub fn TransitionPanel(
    active_index: usize,
    panel: Callback<usize, Element>,
    #[props(into)] class: Option<String>,
    #[props(default = DEFAULT_TRANSITION)] transition: Transition,
    #[props(default)] variants: TransitionPanelVariants,
) -> Element {
    let should_reduce_motion = use_prefers_reduced_motion();
    let motion = panel_motion(variants, transition, should_reduce_motion());
    let swap = use_swap(&active_index, key_of_index);
    let rows = swap.rows();
    let caller_class = class.unwrap_or_default();
    let root_class = cn(&["relative", &caller_class]);

    rsx! {
        div { class: root_class,
            for row in rows {
                MovingPanel { key: "{row.key}", presence: row.presence, motion, {panel.call(row.item)} }
            }
        }
    }
}

#[component]
fn MovingPanel(presence: PresenceRow, motion: PresenceMotion, children: Element) -> Element {
    let presence = use_row_presence(presence, motion);

    rsx! {
        div {
            style: presence.style(),
            "data-ndekoui-pop": presence.pop_id(),
            "data-ndekoui-presence": presence.mark(),
            onmounted: move |event| presence.on_mounted(event),
            {children}
        }
    }
}
