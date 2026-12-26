use leptos::prelude::*;
use leptos::tachys::reactive_graph::OwnedView;
use ndekoui_leptos::cn;
use ndekoui_leptos::motion::{
    CubicBezier, Length, PresenceMotion, PresenceRow, Target, Transition, use_presence,
    use_row_presence, use_swap,
};
use ndekoui_leptos::use_prefers_reduced_motion;

use crate::components::lib::motion_presets::EASE_OUT_STRONG;

const SIZE_SPRING: Transition = Transition::spring(0.32, 0.0);

const ARRIVE: Transition = Transition::tween(0.2, EASE_OUT_STRONG);

const LEAVE: Transition = Transition::tween(0.12, EASE_OUT_STRONG);

const ROW_PRESENCE: PresenceMotion = PresenceMotion {
    initial: Target {
        height: Some(Length::Px(0.0)),
        opacity: Some(0.0),
        ..Target::NONE
    },
    animate: Target {
        height: Some(Length::Auto),
        opacity: Some(1.0),
        opacity_transition: Some(ARRIVE),
        ..Target::NONE
    },
    exit: Target {
        height: Some(Length::Px(0.0)),
        opacity: Some(0.0),
        opacity_transition: Some(LEAVE),
        ..Target::NONE
    },
    transition: SIZE_SPRING,
    delay: 0.0,
    exit_transition: SIZE_SPRING,
    exit_delay: 0.0,
};

const FADE_HIDDEN: Target = Target {
    opacity: Some(0.0),
    ..Target::NONE
};

const FADE_SHOWN: Target = Target {
    opacity: Some(1.0),
    ..Target::NONE
};

const ROW_FADE: PresenceMotion = PresenceMotion {
    initial: FADE_HIDDEN,
    animate: FADE_SHOWN,
    exit: FADE_HIDDEN,
    transition: ARRIVE,
    delay: 0.0,
    exit_transition: LEAVE,
    exit_delay: 0.0,
};

const SWAP_TRANSITION: Transition = Transition::tween(0.15, CubicBezier::new(0.2, 0.0, 0.0, 1.0));

const SWAP_HIDDEN: Target = Target {
    opacity: Some(0.0),
    scale: Some(0.6),
    blur: Some(2.0),
    ..Target::NONE
};

const SWAP_PRESENCE: PresenceMotion = PresenceMotion {
    initial: SWAP_HIDDEN,
    animate: Target {
        opacity: Some(1.0),
        scale: Some(1.0),
        blur: Some(0.0),
        ..Target::NONE
    },
    exit: SWAP_HIDDEN,
    transition: SWAP_TRANSITION,
    delay: 0.0,
    exit_transition: SWAP_TRANSITION,
    exit_delay: 0.0,
};

const SWAP_FADE: PresenceMotion = PresenceMotion {
    initial: FADE_HIDDEN,
    animate: FADE_SHOWN,
    exit: FADE_HIDDEN,
    transition: SWAP_TRANSITION,
    delay: 0.0,
    exit_transition: SWAP_TRANSITION,
    exit_delay: 0.0,
};

const DOT_ARRIVE: Transition = Transition::tween(0.18, EASE_OUT_STRONG);

const DOT_LEAVE: Transition = Transition::tween(0.12, EASE_OUT_STRONG);

const DOT_HIDDEN: Target = Target {
    opacity: Some(0.0),
    scale: Some(0.4),
    ..Target::NONE
};

const DOT_PRESENCE: PresenceMotion = PresenceMotion {
    initial: DOT_HIDDEN,
    animate: Target {
        opacity: Some(1.0),
        scale: Some(1.0),
        ..Target::NONE
    },
    exit: DOT_HIDDEN,
    transition: DOT_ARRIVE,
    delay: 0.0,
    exit_transition: DOT_LEAVE,
    exit_delay: 0.0,
};

const DOT_FADE: PresenceMotion = PresenceMotion {
    initial: FADE_HIDDEN,
    animate: FADE_SHOWN,
    exit: FADE_HIDDEN,
    transition: DOT_ARRIVE,
    delay: 0.0,
    exit_transition: DOT_LEAVE,
    exit_delay: 0.0,
};

pub fn row_collapse_of(should_reduce_motion: bool) -> PresenceMotion {
    if should_reduce_motion {
        return ROW_FADE;
    }
    ROW_PRESENCE
}

fn swap_presence_of(should_reduce_motion: bool) -> PresenceMotion {
    if should_reduce_motion {
        return SWAP_FADE;
    }
    SWAP_PRESENCE
}

fn dot_presence_of(should_reduce_motion: bool) -> PresenceMotion {
    if should_reduce_motion {
        return DOT_FADE;
    }
    DOT_PRESENCE
}

fn follow_or_hold(content: &Owner, is_current: bool) {
    if is_current {
        content.resume();
        return;
    }
    content.pause();
}

#[component]
pub fn Swap(#[prop(into)] swap_key: Signal<String>, children: ChildrenFn) -> impl IntoView {
    let should_reduce_motion = use_prefers_reduced_motion();
    let motion = Signal::derive(move || swap_presence_of(should_reduce_motion.get()));
    let list = use_swap(swap_key, String::clone);
    view! {
        <For each=move || list.rows() key=|row| row.key.clone() let:row>
            <SwapRow
                row_key=row.key
                swap_key=swap_key
                presence=row.presence
                motion=motion
                content=children.clone()
            />
        </For>
    }
}

#[component]
fn SwapRow(
    row_key: String,
    swap_key: Signal<String>,
    presence: PresenceRow,
    motion: Signal<PresenceMotion>,
    content: ChildrenFn,
) -> impl IntoView {
    let presence = use_row_presence(presence, motion);
    let content_owner = Owner::new();
    let held_owner = content_owner.clone();
    ImmediateEffect::new_scoped(move || {
        let is_current = swap_key.with(|current| *current == row_key);
        follow_or_hold(&held_owner, is_current);
    });
    let content_view = content_owner.with(|| content());
    let drawn = OwnedView::new_with_owner(content_view, content_owner);
    view! {
        <span class="flex" style=move || presence.style() node_ref=presence.node()>
            {drawn}
        </span>
    }
}

#[component]
pub fn UnreadDot(#[prop(into)] is_unread: Signal<bool>, class: &'static str) -> impl IntoView {
    let should_reduce_motion = use_prefers_reduced_motion();
    let motion = Signal::derive(move || dot_presence_of(should_reduce_motion.get()));
    let dot = use_presence(is_unread, motion);
    let classes = cn(&["bg-primary block size-1.5 rounded-full", class]);
    view! {
        <Show when=move || dot.is_mounted()>
            <span
                aria-hidden="true"
                class=classes.clone()
                style=move || dot.style()
                node_ref=dot.node()
            ></span>
        </Show>
    }
}
