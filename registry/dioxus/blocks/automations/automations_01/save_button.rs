use dioxus::prelude::*;
use ndekoui_dioxus::icons::{CheckIcon, LoaderCircleIcon};
use ndekoui_dioxus::motion::{
    CubicBezier, PresenceMode, PresenceMotion, PresenceRow, Target, Transition, use_presence_list,
    use_row_presence, use_swap,
};
use ndekoui_dioxus::use_prefers_reduced_motion;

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

fn glyph_view_of(status: SaveStatus) -> Element {
    if status == SaveStatus::Saving {
        return rsx! {
            LoaderCircleIcon { class: "animate-spin" }
        };
    }
    rsx! {
        CheckIcon {}
    }
}

/// One status's glyph, entering and leaving its place.
#[component]
fn GlyphRow(status: SaveStatus, presence: PresenceRow, motion: PresenceMotion) -> Element {
    let presence = use_row_presence(presence, motion);
    let glyph = glyph_view_of(status);
    rsx! {
        span {
            class: "flex",
            style: presence.style(),
            "data-ndekoui-pop": presence.pop_id(),
            "data-ndekoui-presence": presence.mark(),
            onmounted: move |event| presence.on_mounted(event),
            {glyph}
        }
    }
}

/// One status's label, entering and leaving its place.
#[component]
fn LabelRow(label: &'static str, presence: PresenceRow, motion: PresenceMotion) -> Element {
    let presence = use_row_presence(presence, motion);
    rsx! {
        span {
            style: presence.style(),
            "data-ndekoui-pop": presence.pop_id(),
            "data-ndekoui-presence": presence.mark(),
            onmounted: move |event| presence.on_mounted(event),
            "{label}"
        }
    }
}

/// The label becomes its next state and the pill resizes to it.
#[component]
pub fn SaveButton(
    status: SaveStatus,
    idle_label: &'static str,
    disabled: bool,
    on_save: EventHandler<()>,
) -> Element {
    let should_reduce_motion = use_prefers_reduced_motion();
    let variants = swap_variants_of(should_reduce_motion());
    let is_busy = status != SaveStatus::Idle;
    let is_disabled = disabled || is_busy;
    let busy_class = busy_class_of(is_busy);
    let glyph_rows = glyphs_of(status);
    let glyphs = use_presence_list(
        &glyph_rows,
        |glyph: &SaveStatus| *glyph,
        PresenceMode::PopLayout,
    );
    let glyph_list = glyphs.rows();
    let label = label_of(status, idle_label);
    let labels = use_swap(&label, |label: &&'static str| *label);
    let label_list = labels.rows();
    rsx! {
        Button {
            disabled: is_disabled,
            focusable_when_disabled: true,
            onclick: move |_| on_save.call(()),
            class: busy_class,
            AnimatedSize {
                r#as: AnimatedSizeAs::Span,
                axis: SizeAxis::Width,
                content_class: "relative flex items-center gap-1.5",
                for row in glyph_list {
                    GlyphRow {
                        key: "{row.key:?}",
                        status: row.item,
                        presence: row.presence,
                        motion: variants,
                    }
                }
                for row in label_list {
                    LabelRow {
                        key: "{row.key}",
                        label: row.item,
                        presence: row.presence,
                        motion: variants,
                    }
                }
            }
        }
    }
}
