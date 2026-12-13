//! A label that becomes another, its width following.

use leptos::prelude::*;
use leptos::tachys::reactive_graph::OwnedView;
use ndekoui_leptos::motion::{
    CubicBezier, PresenceMotion, PresenceRow, Target, Transition, use_row_presence, use_swap,
};
use ndekoui_leptos::use_prefers_reduced_motion;

use crate::components::ui::animated_size::{AnimatedSize, AnimatedSizeAs, SizeAxis};

const ARRIVE: Transition = Transition::tween(0.15, CubicBezier::new(0.2, 0.0, 0.0, 1.0));

const LEAVE: Transition = Transition::tween(0.1, CubicBezier::new(0.2, 0.0, 0.0, 1.0));

const BLUR_HIDDEN: Target = Target {
    opacity: Some(0.0),
    blur: Some(2.0),
    ..Target::NONE
};

const BLUR_VARIANTS: PresenceMotion = PresenceMotion {
    initial: BLUR_HIDDEN,
    animate: Target {
        opacity: Some(1.0),
        blur: Some(0.0),
        ..Target::NONE
    },
    exit: BLUR_HIDDEN,
    transition: ARRIVE,
    delay: 0.0,
    exit_transition: LEAVE,
    exit_delay: 0.0,
};

const FADE_HIDDEN: Target = Target {
    opacity: Some(0.0),
    ..Target::NONE
};

const FADE_VARIANTS: PresenceMotion = PresenceMotion {
    initial: FADE_HIDDEN,
    animate: Target {
        opacity: Some(1.0),
        ..Target::NONE
    },
    exit: FADE_HIDDEN,
    transition: ARRIVE,
    delay: 0.0,
    exit_transition: LEAVE,
    exit_delay: 0.0,
};

fn variants_of(should_reduce_motion: bool) -> PresenceMotion {
    if should_reduce_motion {
        return FADE_VARIANTS;
    }
    BLUR_VARIANTS
}

/// Lets a row's content follow its signals while its key is the current
/// one, and holds it still once the key changes.
fn follow_or_hold(content: &Owner, is_current: bool) {
    if is_current {
        content.resume();
        return;
    }
    content.pause();
}

/// A label that becomes another: the text crossfades through a light blur
/// while its width follows. The leaving text keeps what it read.
#[component]
pub fn MorphLabel(
    /// Changes when the label becomes another one.
    #[prop(into)]
    value: Signal<String>,
    children: ChildrenFn,
) -> impl IntoView {
    let should_reduce_motion = use_prefers_reduced_motion();
    let motion = Signal::derive(move || variants_of(should_reduce_motion.get()));
    let list = use_swap(value, String::clone);
    view! {
        <AnimatedSize axis=SizeAxis::Width r#as=AnimatedSizeAs::Span content_class="relative flex">
            <For each=move || list.rows() key=|row| row.key.clone() let:row>
                <LabelRow
                    row_key=row.key
                    value=value
                    presence=row.presence
                    motion=motion
                    content=children.clone()
                />
            </For>
        </AnimatedSize>
    }
}

/// One value of the label, entering, at rest or leaving.
#[component]
fn LabelRow(
    row_key: String,
    value: Signal<String>,
    presence: PresenceRow,
    motion: Signal<PresenceMotion>,
    content: ChildrenFn,
) -> impl IntoView {
    let presence = use_row_presence(presence, motion);
    let content_owner = Owner::new();
    let held_owner = content_owner.clone();
    // Runs as soon as the value changes, before the content's own effects,
    // so the leaving label never reads the next value.
    ImmediateEffect::new_scoped(move || {
        let is_current = value.with(|current| *current == row_key);
        follow_or_hold(&held_owner, is_current);
    });
    let content_view = content_owner.with(|| content());
    let drawn = OwnedView::new_with_owner(content_view, content_owner);
    view! {
        <span
            class="flex whitespace-nowrap"
            style=move || presence.style()
            node_ref=presence.node()
        >
            {drawn}
        </span>
    }
}
