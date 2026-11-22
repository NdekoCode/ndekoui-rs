use leptos::prelude::*;
use ndekoui_leptos::icons::ChevronDownIcon;
use ndekoui_leptos::motion::{
    CubicBezier, PresenceMotion, PresenceRow, Target, Transition, use_row_presence, use_swap,
};
use ndekoui_leptos::use_prefers_reduced_motion;

use crate::components::ui::animated_size::{AnimatedSize, AnimatedSizeAs, SizeAxis};
use crate::components::ui::button::{Button, ButtonVariant};

const SWAP_TRANSITION: Transition = Transition::tween(0.15, CubicBezier::new(0.2, 0.0, 0.0, 1.0));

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
    exit_transition: SWAP_TRANSITION,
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
    exit_transition: SWAP_TRANSITION,
    exit_delay: 0.0,
};

fn label_variants_of(should_reduce_motion: bool) -> PresenceMotion {
    if should_reduce_motion {
        return FADE_VARIANTS;
    }
    LABEL_VARIANTS
}

fn toggle_label_of(is_expanded: bool) -> &'static str {
    if is_expanded {
        return "Show less";
    }
    "Show more"
}

/// Switches between show more and show less, and turns its chevron.
#[component]
pub fn Button49() -> impl IntoView {
    let is_expanded = RwSignal::new(false);
    let should_reduce_motion = use_prefers_reduced_motion();
    let label_variants = move || label_variants_of(should_reduce_motion.get());
    let label = move || toggle_label_of(is_expanded.get());
    let swap = use_swap(Signal::derive(label), |label: &&'static str| *label);
    let swap_motion = Signal::derive(label_variants);
    let toggle_expanded = move |_| is_expanded.update(|current| *current = !*current);
    view! {
        <Button
            variant=ButtonVariant::Ghost
            class="gap-1"
            on_click=toggle_expanded
            attr:aria-expanded=move || is_expanded.get().to_string()
        >
            <AnimatedSize
                axis=SizeAxis::Width
                r#as=AnimatedSizeAs::Span
                content_class="relative flex"
            >
                <For each=move || swap.rows() key=|row| row.key let:row>
                    <SwapRow label=row.item presence=row.presence motion=swap_motion />
                </For>
            </AnimatedSize>
            <ChevronDownIcon
                class="-me-1 transition-[rotate] duration-200 ease-(--ease-out-strong) group-aria-expanded/button:rotate-180"
            />
        </Button>
    }
}

/// One value of the swap, entering and leaving its place.
#[component]
fn SwapRow(
    label: &'static str,
    presence: PresenceRow,
    motion: Signal<PresenceMotion>,
) -> impl IntoView {
    let presence = use_row_presence(presence, motion);
    view! {
        <span class="flex" style=move || presence.style() node_ref=presence.node()>{label}</span>
    }
}
