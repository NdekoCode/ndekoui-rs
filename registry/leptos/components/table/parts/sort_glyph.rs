use leptos::prelude::*;
use ndekoui_leptos::icons::{ChevronDownIcon, ChevronUpIcon, ChevronsUpDownIcon};
use ndekoui_leptos::motion::{
    CubicBezier, PresenceMotion, PresenceRow, Target, Transition, use_row_presence, use_swap,
};
use ndekoui_leptos::use_prefers_reduced_motion;

/// The order a sorted column puts its rows in.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum SortDirection {
    Ascending,
    Descending,
}

const SWAP_TRANSITION: Transition = Transition::tween(0.15, CubicBezier::new(0.2, 0.0, 0.0, 1.0));

const GLYPH_VARIANTS: PresenceMotion = PresenceMotion {
    initial: Target {
        opacity: Some(0.0),
        scale: Some(0.6),
        blur: Some(2.0),
        ..Target::NONE
    },
    animate: Target {
        opacity: Some(1.0),
        scale: Some(1.0),
        blur: Some(0.0),
        ..Target::NONE
    },
    exit: Target {
        opacity: Some(0.0),
        scale: Some(0.6),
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

fn glyph_variants_of(should_reduce_motion: bool) -> PresenceMotion {
    if should_reduce_motion {
        return FADE_VARIANTS;
    }
    GLYPH_VARIANTS
}

fn glyph_key_of(direction: Option<SortDirection>) -> &'static str {
    match direction {
        Some(SortDirection::Ascending) => "asc",
        Some(SortDirection::Descending) => "desc",
        None => "none",
    }
}

fn glyph_icon(key: &str) -> AnyView {
    match key {
        "asc" => view! { <ChevronUpIcon class="text-foreground size-3.5" /> }.into_any(),
        "desc" => view! { <ChevronDownIcon class="text-foreground size-3.5" /> }.into_any(),
        _ => view! { <ChevronsUpDownIcon class="size-3.5 opacity-40" /> }.into_any(),
    }
}

/// The `aria-sort` of a sortable column head.
pub fn aria_sort_of(direction: Option<SortDirection>) -> &'static str {
    match direction {
        Some(SortDirection::Ascending) => "ascending",
        Some(SortDirection::Descending) => "descending",
        None => "none",
    }
}

/// The direction a click on a column head gives: the column's first
/// direction when it is not sorted, then the other one, then no sort when
/// `can_remove` allows it.
pub fn next_sort_of(
    current: Option<SortDirection>,
    first: SortDirection,
    can_remove: bool,
) -> Option<SortDirection> {
    let Some(direction) = current else {
        return Some(first);
    };
    let is_second = direction != first;
    if is_second && can_remove {
        return None;
    }
    if direction == SortDirection::Descending {
        return Some(SortDirection::Ascending);
    }
    Some(SortDirection::Descending)
}

/// The chevrons of a sortable column head, swapped as its direction changes.
#[component]
pub fn SortGlyph(#[prop(into)] direction: Signal<Option<SortDirection>>) -> impl IntoView {
    let should_reduce_motion = use_prefers_reduced_motion();
    let variants = move || glyph_variants_of(should_reduce_motion.get());
    let key = move || glyph_key_of(direction.get());
    let swap = use_swap(Signal::derive(key), |key: &&'static str| *key);
    let motion = Signal::derive(variants);
    view! {
        <span aria-hidden="true" class="relative inline-flex size-3.5">
            <For each=move || swap.rows() key=|row| row.key let:row>
                <GlyphRow glyph=row.item presence=row.presence motion=motion />
            </For>
        </span>
    }
}

/// One glyph of the swap, entering and leaving its place.
#[component]
fn GlyphRow(
    glyph: &'static str,
    presence: PresenceRow,
    motion: Signal<PresenceMotion>,
) -> impl IntoView {
    let presence = use_row_presence(presence, motion);
    view! {
        <span class="inline-flex" style=move || presence.style() node_ref=presence.node()>
            {glyph_icon(glyph)}
        </span>
    }
}
