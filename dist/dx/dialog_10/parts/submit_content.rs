//! The inside of a dialog's submit button: an icon that comes in for the
//! states that have one, and a label that becomes the next one while it
//! slides to its new place, as the dialogs' `layout` label does. The label
//! slides its position only; motion's `layout` also eases its width.

use dioxus::prelude::*;
use ndekoui_dioxus::icons::{CheckIcon, LoaderCircleIcon};
use ndekoui_dioxus::motion::{
    CubicBezier, PresenceMode, PresenceMotion, PresenceRow, Target, Transition, use_layout_slide,
    use_presence_list, use_row_presence, use_swap,
};
use ndekoui_dioxus::use_prefers_reduced_motion;

const SWAP_TRANSITION: Transition = Transition::tween(0.15, CubicBezier::new(0.2, 0.0, 0.0, 1.0));

const SHIFT_TRANSITION: Transition = Transition::spring(0.3, 0.0);

const ICON_HIDDEN: Target = Target {
    opacity: Some(0.0),
    scale: Some(0.6),
    blur: Some(2.0),
    ..Target::NONE
};

const ICON_VARIANTS: PresenceMotion = PresenceMotion {
    initial: ICON_HIDDEN,
    animate: Target {
        opacity: Some(1.0),
        scale: Some(1.0),
        blur: Some(0.0),
        ..Target::NONE
    },
    exit: ICON_HIDDEN,
    transition: SWAP_TRANSITION,
    delay: 0.0,
    exit_transition: SWAP_TRANSITION,
    exit_delay: 0.0,
};

const LABEL_HIDDEN: Target = Target {
    opacity: Some(0.0),
    blur: Some(2.0),
    ..Target::NONE
};

const LABEL_VARIANTS: PresenceMotion = PresenceMotion {
    initial: LABEL_HIDDEN,
    animate: Target {
        opacity: Some(1.0),
        blur: Some(0.0),
        ..Target::NONE
    },
    exit: LABEL_HIDDEN,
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

/// The icon a submit state shows before its label.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SubmitIcon {
    /// A spinning circle, while the form is sent.
    Loader,
    /// A check mark, once it is sent.
    Check,
}

/// What the submit button shows in one state: the key of the state, its
/// icon if it has one, and its label.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SubmitView {
    pub key: &'static str,
    pub icon: Option<SubmitIcon>,
    pub label: String,
}

fn icon_variants_of(should_reduce_motion: bool) -> PresenceMotion {
    if should_reduce_motion {
        return FADE_VARIANTS;
    }
    ICON_VARIANTS
}

fn label_variants_of(should_reduce_motion: bool) -> PresenceMotion {
    if should_reduce_motion {
        return FADE_VARIANTS;
    }
    LABEL_VARIANTS
}

/// The icon of a view as the one row of a swap, or no row.
fn icon_rows_of(view: &SubmitView) -> Vec<(&'static str, SubmitIcon)> {
    let Some(icon) = view.icon else {
        return Vec::new();
    };
    vec![(view.key, icon)]
}

/// The icon and the label of the submit button. The label slides to its
/// new place when an icon comes in or the label changes width.
#[component]
pub fn SubmitContent(view: SubmitView) -> Element {
    let should_reduce_motion = use_prefers_reduced_motion();
    let reduce = should_reduce_motion();
    let icon_motion = icon_variants_of(reduce);
    let label_motion = label_variants_of(reduce);
    let slide = use_layout_slide();
    // Measures the label before the swaps below change the page.
    slide.follow(view.key, &SHIFT_TRANSITION, reduce);
    let icon_rows = icon_rows_of(&view);
    let icons = use_presence_list(
        &icon_rows,
        |row: &(&'static str, SubmitIcon)| row.0,
        PresenceMode::PopLayout,
    );
    let icon_list = icons.rows();
    let labels = use_swap(&view, |view: &SubmitView| view.key);
    let label_list = labels.rows();
    rsx! {
        for row in icon_list {
            IconRow {
                key: "{row.key}",
                icon: row.item.1,
                presence: row.presence,
                motion: icon_motion,
            }
        }
        span {
            class: "relative flex",
            aria_live: "polite",
            "data-ndekoui-slide-item": slide.mark(),
            onmounted: move |event| slide.on_mounted(event),
            for row in label_list {
                LabelRow {
                    key: "{row.key}",
                    label: row.item.label,
                    presence: row.presence,
                    motion: label_motion,
                }
            }
        }
    }
}

/// One state's icon, entering and leaving its place.
#[component]
fn IconRow(icon: SubmitIcon, presence: PresenceRow, motion: PresenceMotion) -> Element {
    let presence = use_row_presence(presence, motion);
    let glyph = match icon {
        SubmitIcon::Loader => rsx! {
            LoaderCircleIcon { class: "animate-spin" }
        },
        SubmitIcon::Check => rsx! {
            CheckIcon {}
        },
    };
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

/// One state's label, entering and leaving its place.
#[component]
fn LabelRow(label: String, presence: PresenceRow, motion: PresenceMotion) -> Element {
    let presence = use_row_presence(presence, motion);
    rsx! {
        span {
            class: "flex",
            style: presence.style(),
            "data-ndekoui-pop": presence.pop_id(),
            "data-ndekoui-presence": presence.mark(),
            onmounted: move |event| presence.on_mounted(event),
            "{label}"
        }
    }
}
