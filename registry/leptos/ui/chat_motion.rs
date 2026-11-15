// Adapted from prompt-kit (MIT, Copyright (c) 2025 Julien Thibeaut).
use leptos::prelude::*;
use leptos::tachys::reactive_graph::OwnedView;
use ndekoui_leptos::cn;
use ndekoui_leptos::motion::{
    CubicBezier, PresenceMotion, PresenceRow, Target, Transition, use_row_presence, use_swap,
};
use ndekoui_leptos::use_prefers_reduced_motion;

use crate::components::ui::animated_size::AnimatedSize;

const SWAP_TRANSITION: Transition = Transition::tween(0.15, CubicBezier::new(0.2, 0.0, 0.0, 1.0));

const SWAP_HIDDEN: Target = Target {
    opacity: Some(0.0),
    scale: Some(0.6),
    blur: Some(2.0),
    ..Target::NONE
};

const SWAP_SHOWN: Target = Target {
    opacity: Some(1.0),
    scale: Some(1.0),
    blur: Some(0.0),
    ..Target::NONE
};

const FADE_HIDDEN: Target = Target {
    opacity: Some(0.0),
    ..Target::NONE
};

const FADE_SHOWN: Target = Target {
    opacity: Some(1.0),
    ..Target::NONE
};

const SWAP_PRESENCE: PresenceMotion = PresenceMotion {
    initial: SWAP_HIDDEN,
    animate: SWAP_SHOWN,
    exit: SWAP_HIDDEN,
    transition: SWAP_TRANSITION,
    delay: 0.0,
    exit_transition: SWAP_TRANSITION,
    exit_delay: 0.0,
};

const FADE_PRESENCE: PresenceMotion = PresenceMotion {
    initial: FADE_HIDDEN,
    animate: FADE_SHOWN,
    exit: FADE_HIDDEN,
    transition: SWAP_TRANSITION,
    delay: 0.0,
    exit_transition: SWAP_TRANSITION,
    exit_delay: 0.0,
};

const SWAP: &str = "relative inline-flex items-center";

const SWAP_CONTENT: &str = "inline-flex items-center";

const FOLD: &str = "transition-opacity ease-(--ease-out-strong)";

const FOLD_OPEN: &str = "opacity-100 duration-200";

const FOLD_CLOSED: &str = "h-0 opacity-0 duration-100";

fn swap_presence_of(should_reduce_motion: bool) -> PresenceMotion {
    if should_reduce_motion {
        return FADE_PRESENCE;
    }
    SWAP_PRESENCE
}

fn fold_state_of(open: bool) -> &'static str {
    if open {
        return FOLD_OPEN;
    }
    FOLD_CLOSED
}

/// Lets the content of a swapped row follow its signals while its key is
/// the current one, and holds it still once the key changes.
fn follow_or_hold(content: &Owner, is_current: bool) {
    if is_current {
        content.resume();
        return;
    }
    content.pause();
}

/// Swaps its content for the new one each time `swap_key` changes: the old
/// content shrinks, blurs and fades out of the flow while the new one grows
/// in at its place, or both only fade with reduced motion. The leaving
/// content keeps what it showed, as the React item keeps the last element
/// of a key. Attributes added with `attr:` land on the outer `span`.
#[component]
pub fn Swap(
    /// Changing the key swaps the old content for the new one.
    #[prop(into)]
    swap_key: Signal<String>,
    #[prop(into, optional)] class: MaybeProp<String>,
    children: ChildrenFn,
) -> impl IntoView {
    let should_reduce_motion = use_prefers_reduced_motion();
    let motion = Signal::derive(move || swap_presence_of(should_reduce_motion.get()));
    let list = use_swap(swap_key, String::clone);
    let classes = move || {
        let caller_class = class.get();
        let caller_classes = caller_class.unwrap_or_default();
        cn(&[SWAP, &caller_classes])
    };

    view! {
        <span data-slot="swap" class=classes>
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
        <span class=SWAP_CONTENT style=move || presence.style() node_ref=presence.node()>
            {drawn}
        </span>
    }
}

/// Grows open and folds closed, its box following the content's height.
/// Closed, the content keeps its place at zero height and the resizing box
/// clips it, so it folds instead of vanishing. Attributes added with `attr:`
/// land on the resizing box.
#[component]
pub fn Fold(
    #[prop(into)] open: Signal<bool>,
    #[prop(into, optional)] id: MaybeProp<String>,
    #[prop(into, optional)] class: MaybeProp<String>,
    /// Classes of the folding content.
    #[prop(into, optional)]
    content_class: MaybeProp<String>,
    children: Children,
) -> impl IntoView {
    let fold_class = move || {
        let state = fold_state_of(open.get());
        let caller_class = content_class.get();
        let caller_classes = caller_class.unwrap_or_default();
        cn(&[FOLD, state, &caller_classes])
    };
    let is_open = move || open.get().to_string();
    let is_closed = move || !open.get();

    view! {
        <AnimatedSize class=class>
            <div
                id=move || id.get()
                data-slot="fold"
                data-open=is_open
                inert=is_closed
                class=fold_class
            >
                {children()}
            </div>
        </AnimatedSize>
    }
}
