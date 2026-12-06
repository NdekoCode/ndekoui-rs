use leptos::prelude::*;
use ndekoui_leptos::cn;
use ndekoui_leptos::motion::{CubicBezier, PresenceMotion, Target, Transition, use_presence};
use ndekoui_leptos::use_prefers_reduced_motion;

const EASE_OUT_STRONG: CubicBezier = CubicBezier::new(0.23, 1.0, 0.32, 1.0);

const ARRIVE: Transition = Transition::tween(0.18, EASE_OUT_STRONG);

const LEAVE: Transition = Transition::tween(0.12, EASE_OUT_STRONG);

const DOT: &str = "bg-primary block size-1.5 rounded-full";

fn hidden_scale_of(should_reduce_motion: bool) -> f64 {
    if should_reduce_motion {
        return 1.0;
    }
    0.4
}

fn dot_motion_of(should_reduce_motion: bool) -> PresenceMotion {
    let hidden_scale = hidden_scale_of(should_reduce_motion);
    let hidden = Target {
        opacity: Some(0.0),
        scale: Some(hidden_scale),
        ..Target::NONE
    };
    let shown = Target {
        opacity: Some(1.0),
        scale: Some(1.0),
        ..Target::NONE
    };
    PresenceMotion {
        initial: hidden,
        animate: shown,
        exit: hidden,
        transition: ARRIVE,
        delay: 0.0,
        exit_transition: LEAVE,
        exit_delay: 0.0,
    }
}

/// The primary dot of an unread notification. It shrinks away when the
/// notification is read.
#[component]
pub fn UnreadDot(
    #[prop(into)] is_unread: Signal<bool>,
    #[prop(into, optional)] class: MaybeProp<String>,
) -> impl IntoView {
    let should_reduce_motion = use_prefers_reduced_motion();
    let motion = Signal::derive(move || dot_motion_of(should_reduce_motion.get()));
    let presence = use_presence(is_unread, motion);
    let classes = move || {
        let caller_class = class.get();
        let caller_classes = caller_class.unwrap_or_default();
        cn(&[DOT, &caller_classes])
    };
    view! {
        <Show when=move || presence.is_mounted()>
            <span
                aria-hidden="true"
                class=classes
                style=move || presence.style()
                node_ref=presence.node()
            ></span>
        </Show>
    }
}
