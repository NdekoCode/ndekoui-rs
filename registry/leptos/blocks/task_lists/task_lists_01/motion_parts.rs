use leptos::prelude::*;
use leptos::tachys::reactive_graph::OwnedView;
use ndekoui_leptos::motion::{
    CubicBezier, Length, PresenceMotion, PresenceRow, Target, Transition, use_row_presence,
    use_swap,
};
use ndekoui_leptos::{cn, use_prefers_reduced_motion};

const EASE_OUT_STRONG: CubicBezier = CubicBezier::new(0.23, 1.0, 0.32, 1.0);

const ENTER: Transition = Transition::tween(0.2, EASE_OUT_STRONG);

const EXIT: Transition = Transition::tween(0.15, EASE_OUT_STRONG);

const HEIGHT_HIDDEN: Target = Target {
    height: Some(Length::Px(0.0)),
    opacity: Some(0.0),
    ..Target::NONE
};

const HEIGHT_PRESENCE: PresenceMotion = PresenceMotion {
    initial: HEIGHT_HIDDEN,
    animate: Target {
        height: Some(Length::Auto),
        opacity: Some(1.0),
        ..Target::NONE
    },
    exit: HEIGHT_HIDDEN,
    transition: ENTER,
    delay: 0.0,
    exit_transition: EXIT,
    exit_delay: 0.0,
};

const FADE_HIDDEN: Target = Target {
    opacity: Some(0.0),
    ..Target::NONE
};

const FADE_PRESENCE: PresenceMotion = PresenceMotion {
    initial: FADE_HIDDEN,
    animate: Target {
        opacity: Some(1.0),
        ..Target::NONE
    },
    exit: FADE_HIDDEN,
    transition: ENTER,
    delay: 0.0,
    exit_transition: EXIT,
    exit_delay: 0.0,
};

/// Rows that arrive or leave a list: their height opens and closes so the
/// rows after them slide.
pub fn height_presence_of(should_reduce_motion: bool) -> PresenceMotion {
    if should_reduce_motion {
        return FADE_PRESENCE;
    }
    HEIGHT_PRESENCE
}

/// A pane or a group that fades in and out in place.
pub fn fade_presence() -> PresenceMotion {
    FADE_PRESENCE
}

const SWAP_TRANSITION: Transition = Transition::tween(0.15, EASE_OUT_STRONG);

const SWAP_HIDDEN: Target = Target {
    opacity: Some(0.0),
    scale: Some(0.6),
    blur: Some(2.0),
    ..Target::NONE
};

const SWAP_VARIANTS: PresenceMotion = PresenceMotion {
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

const FADE_VARIANTS: PresenceMotion = PresenceMotion {
    initial: FADE_HIDDEN,
    animate: Target {
        opacity: Some(1.0),
        ..Target::NONE
    },
    exit: FADE_HIDDEN,
    transition: SWAP_TRANSITION,
    delay: 0.0,
    exit_transition: SWAP_TRANSITION,
    exit_delay: 0.0,
};

fn swap_variants_of(should_reduce_motion: bool) -> PresenceMotion {
    if should_reduce_motion {
        return FADE_VARIANTS;
    }
    SWAP_VARIANTS
}

/// Lets a key's content follow its signals while the key is the current
/// one, and holds it still once the key changes.
pub fn follow_or_hold(content: &Owner, is_current: bool) {
    if is_current {
        content.resume();
        return;
    }
    content.pause();
}

/// An icon or a short label that becomes another one in place.
#[component]
pub fn Swap(
    #[prop(into)] swap_key: Signal<String>,
    #[prop(into, optional)] class: MaybeProp<String>,
    children: ChildrenFn,
) -> impl IntoView {
    let should_reduce_motion = use_prefers_reduced_motion();
    let motion = Signal::derive(move || swap_variants_of(should_reduce_motion.get()));
    let list = use_swap(swap_key, String::clone);
    let classes = move || {
        let caller_class = class.get();
        let caller_classes = caller_class.unwrap_or_default();
        cn(&["relative inline-flex", &caller_classes])
    };
    view! {
        <span class=classes>
            <For each=move || list.rows() key=|row| row.key.clone() let:row>
                <SwapRow
                    row_key=row.key
                    swap_key=swap_key
                    presence=row.presence
                    motion=motion
                    content=children.clone()
                />
            </For>
        </span>
    }
}

/// One key's content, entering, at rest or leaving.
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
    // Runs as soon as the key changes, before the content's own effects,
    // so the leaving content never draws the next key's state.
    ImmediateEffect::new_scoped(move || {
        let is_current = swap_key.with(|current| *current == row_key);
        follow_or_hold(&held_owner, is_current);
    });
    // The content draws under its own owner, so its effects hold with it.
    let content_view = content_owner.with(|| content());
    let drawn = OwnedView::new_with_owner(content_view, content_owner);
    view! {
        <span class="inline-flex" style=move || presence.style() node_ref=presence.node()>
            {drawn}
        </span>
    }
}
