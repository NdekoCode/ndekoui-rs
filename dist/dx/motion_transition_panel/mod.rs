use dioxus::prelude::*;
use ndekoui_dioxus::motion::{
    CubicBezier, PresenceMotion, PresenceRow, Target, Transition, use_row_presence, use_swap,
    without_moves,
};
use ndekoui_dioxus::{cn, use_prefers_reduced_motion};

/// How the panels move when their caller gives no transition.
const DEFAULT_TRANSITION: Transition =
    Transition::tween(0.3, CubicBezier::new(0.25, 0.1, 0.35, 1.0));

/// The looks of a panel as it comes, rests and goes.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct TransitionPanelVariants {
    pub enter: Target,
    pub center: Target,
    pub exit: Target,
}

/// No look: the next panel takes the place of the last one at once.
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

/// Shows one panel at a time: the next one enters while the last one
/// leaves, taken out of the flow.
#[component]
pub fn TransitionPanel(
    /// The place of the panel to show.
    active_index: usize,
    /// Draws the panel at a place.
    panel: Callback<usize, Element>,
    #[props(into)] class: Option<String>,
    /// How the panels enter and leave.
    #[props(default = DEFAULT_TRANSITION)]
    transition: Transition,
    /// The looks of a panel as it comes, rests and goes. They may change
    /// between two panels, such as with the direction of the change.
    #[props(default)]
    variants: TransitionPanelVariants,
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

/// One panel, entering and leaving.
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
