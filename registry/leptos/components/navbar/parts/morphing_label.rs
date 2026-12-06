//! A label that swaps with a blur as its value changes, its width
//! following the new label.

use leptos::prelude::*;
use ndekoui_leptos::motion::{
    CubicBezier, PresenceMotion, PresenceRow, Target, Transition, use_row_presence, use_swap,
};
use ndekoui_leptos::{cn, use_prefers_reduced_motion};

use crate::components::ui::animated_size::{AnimatedSize, AnimatedSizeAs, SizeAxis};

const LABEL: &str = "flex whitespace-nowrap";

const SWAP_TRANSITION: Transition = Transition::tween(0.15, CubicBezier::new(0.2, 0.0, 0.0, 1.0));

const EXIT_TRANSITION: Transition = Transition::tween(0.1, CubicBezier::new(0.2, 0.0, 0.0, 1.0));

const LABEL_VARIANTS: PresenceMotion = PresenceMotion {
    initial: Target {
        opacity: Some(0.0),
        blur: Some(2.0),
        ..Target::NONE
    },
    animate: Target {
        opacity: Some(1.0),
        blur: Some(0.0),
        ..Target::NONE
    },
    exit: Target {
        opacity: Some(0.0),
        blur: Some(2.0),
        ..Target::NONE
    },
    transition: SWAP_TRANSITION,
    delay: 0.0,
    exit_transition: EXIT_TRANSITION,
    exit_delay: 0.0,
};

const FADE_VARIANTS: PresenceMotion = PresenceMotion {
    initial: Target {
        opacity: Some(0.0),
        ..Target::NONE
    },
    animate: Target {
        opacity: Some(1.0),
        ..Target::NONE
    },
    exit: Target {
        opacity: Some(0.0),
        ..Target::NONE
    },
    transition: SWAP_TRANSITION,
    delay: 0.0,
    exit_transition: EXIT_TRANSITION,
    exit_delay: 0.0,
};

fn label_variants_of(should_reduce_motion: bool) -> PresenceMotion {
    if should_reduce_motion {
        return FADE_VARIANTS;
    }
    LABEL_VARIANTS
}

/// Draws `children` for `value`; a new value swaps the label with a blur
/// while the width follows it.
#[component]
pub fn MorphingLabel(
    #[prop(into)] value: Signal<String>,
    #[prop(into, optional)] class: MaybeProp<String>,
    children: ChildrenFn,
) -> impl IntoView {
    let should_reduce_motion = use_prefers_reduced_motion();
    let label_variants = Signal::derive(move || label_variants_of(should_reduce_motion.get()));
    let swap = use_swap(value, |value: &String| value.clone());
    let classes = Signal::derive(move || {
        let caller_classes = class.get().unwrap_or_default();
        cn(&[LABEL, &caller_classes])
    });
    let children = StoredValue::new(children);
    view! {
        <AnimatedSize axis=SizeAxis::Width r#as=AnimatedSizeAs::Span content_class="relative flex">
            <For each=move || swap.rows() key=|row| row.key.clone() let:row>
                <MorphingRow
                    presence=row.presence
                    motion=label_variants
                    class=classes
                    children=children
                />
            </For>
        </AnimatedSize>
    }
}

/// One value of the label, entering and leaving its place.
#[component]
fn MorphingRow(
    presence: PresenceRow,
    motion: Signal<PresenceMotion>,
    class: Signal<String>,
    children: StoredValue<ChildrenFn>,
) -> impl IntoView {
    let presence = use_row_presence(presence, motion);
    view! {
        <span class=class style=move || presence.style() node_ref=presence.node()>
            {children.with_value(|children| children())}
        </span>
    }
}
