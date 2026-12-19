use leptos::prelude::*;
use ndekoui_leptos::icons::{CheckIcon, LoaderCircleIcon};
use ndekoui_leptos::motion::{
    CubicBezier, PresenceMode, PresenceMotion, PresenceRow, Target, Transition, use_presence_list,
    use_row_presence, use_swap,
};
use ndekoui_leptos::use_prefers_reduced_motion;

use crate::components::ui::animated_size::{AnimatedSize, AnimatedSizeAs, SizeAxis};
use crate::components::ui::button::Button;

/// Where a save stands.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum SaveStatus {
    Idle,
    Saving,
    Saved,
}

const SWAP_TRANSITION: Transition = Transition::tween(0.15, CubicBezier::new(0.2, 0.0, 0.0, 1.0));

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
    transition: SWAP_TRANSITION,
    delay: 0.0,
    exit_transition: SWAP_TRANSITION,
    exit_delay: 0.0,
};

pub fn swap_variants_of(should_reduce_motion: bool) -> PresenceMotion {
    if should_reduce_motion {
        return FADE_VARIANTS;
    }
    SWAP_VARIANTS
}

fn label_of(status: SaveStatus, idle_label: &'static str) -> &'static str {
    if status == SaveStatus::Saving {
        return "Saving";
    }
    if status == SaveStatus::Saved {
        return "Saved";
    }
    idle_label
}

/// While saving, the pill keeps its full colour: it is working, not
/// unavailable.
fn busy_class_of(is_busy: bool) -> &'static str {
    if is_busy {
        return "data-disabled:opacity-100 disabled:opacity-100";
    }
    ""
}

/// The glyph a status shows, as the one row of its swap, or no row.
fn glyphs_of(status: SaveStatus) -> Vec<SaveStatus> {
    if status == SaveStatus::Idle {
        return Vec::new();
    }
    vec![status]
}

fn glyph_view_of(status: SaveStatus) -> AnyView {
    if status == SaveStatus::Saving {
        return view! { <LoaderCircleIcon class="animate-spin" /> }.into_any();
    }
    view! { <CheckIcon /> }.into_any()
}

/// One status's glyph, entering and leaving its place.
#[component]
fn GlyphRow(
    status: SaveStatus,
    presence: PresenceRow,
    motion: Signal<PresenceMotion>,
) -> impl IntoView {
    let presence = use_row_presence(presence, motion);
    let glyph = glyph_view_of(status);
    view! {
        <span class="flex" style=move || presence.style() node_ref=presence.node()>
            {glyph}
        </span>
    }
}

/// One status's label, entering and leaving its place.
#[component]
fn LabelRow(
    label: &'static str,
    presence: PresenceRow,
    motion: Signal<PresenceMotion>,
) -> impl IntoView {
    let presence = use_row_presence(presence, motion);
    view! {
        <span style=move || presence.style() node_ref=presence.node()>
            {label}
        </span>
    }
}

/// The label becomes its next state and the pill resizes to it.
#[component]
pub fn SaveButton(
    #[prop(into)] status: Signal<SaveStatus>,
    idle_label: &'static str,
    #[prop(into)] disabled: Signal<bool>,
    #[prop(into)] on_save: Callback<()>,
) -> impl IntoView {
    let should_reduce_motion = use_prefers_reduced_motion();
    let variants = Signal::derive(move || swap_variants_of(should_reduce_motion.get()));
    let is_busy = Memo::new(move |_| status.get() != SaveStatus::Idle);
    let is_disabled = Signal::derive(move || disabled.get() || is_busy.get());
    let busy_class = Signal::derive(move || busy_class_of(is_busy.get()).to_string());
    let glyph_rows = Signal::derive(move || glyphs_of(status.get()));
    let glyphs = use_presence_list(
        glyph_rows,
        |glyph: &SaveStatus| *glyph,
        PresenceMode::PopLayout,
    );
    let label = Signal::derive(move || label_of(status.get(), idle_label));
    let labels = use_swap(label, |label: &&'static str| *label);
    view! {
        <Button
            disabled=is_disabled
            focusable_when_disabled=true
            on_click=move |_| on_save.run(())
            class=busy_class
        >
            <AnimatedSize
                r#as=AnimatedSizeAs::Span
                axis=SizeAxis::Width
                content_class="relative flex items-center gap-1.5"
            >
                <For each=move || glyphs.rows() key=|row| row.key let:row>
                    <GlyphRow status=row.item presence=row.presence motion=variants />
                </For>
                <For each=move || labels.rows() key=|row| row.key let:row>
                    <LabelRow label=row.item presence=row.presence motion=variants />
                </For>
            </AnimatedSize>
        </Button>
    }
}
