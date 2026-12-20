use leptos::prelude::*;
use ndekoui_leptos::motion::{
    CubicBezier, PresenceMotion, PresenceRow, Target, Transition, use_row_presence, use_swap,
    without_moves,
};
use ndekoui_leptos::{cn, use_prefers_reduced_motion};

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
    #[prop(into)]
    active_index: Signal<usize>,
    /// Draws the panel at a place.
    #[prop(into)]
    panel: Callback<usize, AnyView>,
    #[prop(into, optional)] class: MaybeProp<String>,
    /// How the panels enter and leave.
    #[prop(into, default = Signal::stored(DEFAULT_TRANSITION))]
    transition: Signal<Transition>,
    /// The looks of a panel as it comes, rests and goes. They may follow a
    /// signal, such as the direction of the change.
    #[prop(into, optional)]
    variants: Signal<TransitionPanelVariants>,
) -> impl IntoView {
    let should_reduce_motion = use_prefers_reduced_motion();
    let motion = Signal::derive(move || {
        let reduces_motion = should_reduce_motion.get();
        panel_motion(variants.get(), transition.get(), reduces_motion)
    });
    let swap = use_swap(active_index, key_of_index);
    let root_class = move || {
        let caller_class = class.get().unwrap_or_default();
        cn(&["relative", &caller_class])
    };

    view! {
        <div class=root_class>
            <For each=move || swap.rows() key=|row| row.key let:row>
                <MovingPanel presence=row.presence motion=motion>
                    {panel.run(row.item)}
                </MovingPanel>
            </For>
        </div>
    }
}

/// One panel, entering and leaving.
#[component]
fn MovingPanel(
    presence: PresenceRow,
    motion: Signal<PresenceMotion>,
    children: Children,
) -> impl IntoView {
    let presence = use_row_presence(presence, motion);

    view! {
        <div style=move || presence.style() node_ref=presence.node()>
            {children()}
        </div>
    }
}
