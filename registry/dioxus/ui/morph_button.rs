use dioxus::prelude::*;
use ndekoui_dioxus::cn;
use ndekoui_dioxus::icons::{CheckIcon, LoaderCircleIcon};
use ndekoui_dioxus::motion::{
    CubicBezier, PresenceMode, PresenceMotion, PresenceRow, Target, Transition, use_presence_list,
    use_row_presence, use_swap,
};
use ndekoui_dioxus::use_prefers_reduced_motion;

use crate::components::ui::animated_size::{AnimatedSize, AnimatedSizeAs, SizeAxis};
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};

/// What a morph button is doing: waiting for a press, working on it, or
/// done with it.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum MorphState {
    #[default]
    Idle,
    Busy,
    Done,
}

/// The label a morph button shows in each of its states.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct MorphLabels {
    /// The label of the idle state: the action, "Publish version".
    pub idle: String,
    /// The label while the work runs: "Publishing".
    pub busy: String,
    /// The label once the work is done: "Published".
    pub done: String,
}

impl MorphLabels {
    /// The labels of the idle, busy and done states.
    pub fn new(idle: impl Into<String>, busy: impl Into<String>, done: impl Into<String>) -> Self {
        Self {
            idle: idle.into(),
            busy: busy.into(),
            done: done.into(),
        }
    }

    /// The label of `state`.
    pub fn of(&self, state: MorphState) -> String {
        let label = match state {
            MorphState::Idle => &self.idle,
            MorphState::Busy => &self.busy,
            MorphState::Done => &self.done,
        };
        label.clone()
    }
}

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

const SWAP: PresenceMotion = PresenceMotion {
    initial: SWAP_HIDDEN,
    animate: SWAP_SHOWN,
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

const FADE_SHOWN: Target = Target {
    opacity: Some(1.0),
    ..Target::NONE
};

const FADE: PresenceMotion = PresenceMotion {
    initial: FADE_HIDDEN,
    animate: FADE_SHOWN,
    exit: FADE_HIDDEN,
    transition: SWAP_TRANSITION,
    delay: 0.0,
    exit_transition: SWAP_TRANSITION,
    exit_delay: 0.0,
};

/// The leaving glyph or label shrinks and blurs as the next grows in; with
/// reduced motion they only fade.
fn swap_motion_of(should_reduce_motion: bool) -> PresenceMotion {
    if should_reduce_motion {
        return FADE;
    }
    SWAP
}

/// The icon beside the label: a spinner while busy, a check once done, and
/// the caller's icon, if any, while idle.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Glyph {
    Idle,
    Busy,
    Done,
}

fn glyphs_of(state: MorphState, has_idle_icon: bool) -> Vec<Glyph> {
    match state {
        MorphState::Busy => vec![Glyph::Busy],
        MorphState::Done => vec![Glyph::Done],
        MorphState::Idle => idle_glyphs_of(has_idle_icon),
    }
}

fn idle_glyphs_of(has_idle_icon: bool) -> Vec<Glyph> {
    if has_idle_icon {
        return vec![Glyph::Idle];
    }
    Vec::new()
}

fn glyph_key_of(glyph: &Glyph) -> &'static str {
    match glyph {
        Glyph::Idle => "idle",
        Glyph::Busy => "busy",
        Glyph::Done => "done",
    }
}

fn icon_of(glyph: Glyph, idle_icon: Option<Element>) -> Element {
    match glyph {
        Glyph::Busy => rsx! {
            LoaderCircleIcon { class: "animate-spin" }
        },
        Glyph::Done => rsx! {
            CheckIcon {}
        },
        Glyph::Idle => idle_icon_view_of(idle_icon),
    }
}

fn idle_icon_view_of(idle_icon: Option<Element>) -> Element {
    let Some(idle_icon) = idle_icon else {
        return rsx! {};
    };
    idle_icon
}

/// While busy or done, the pill keeps its full colour: it is working, not
/// unavailable.
fn busy_class_of(is_busy: bool) -> &'static str {
    if is_busy {
        return "data-disabled:opacity-100 disabled:opacity-100";
    }
    ""
}

/// A button whose label becomes its result: the press starts the work, a
/// spinner and the busy label show while it runs, then a check and the done
/// label. The button keeps focus but takes no press until it is idle again,
/// and its width follows the label.
#[component]
pub fn MorphButton(
    /// Where the work stands.
    state: MorphState,
    /// The label of each state.
    labels: MorphLabels,
    /// The icon beside the idle label.
    idle_icon: Option<Element>,
    #[props(default)] variant: ButtonVariant,
    #[props(default)] size: ButtonSize,
    #[props(default)] disabled: bool,
    #[props(into)] r#type: Option<String>,
    #[props(into)] class: Option<String>,
    onclick: Option<EventHandler<MouseEvent>>,
    #[props(extends = GlobalAttributes)] attributes: Vec<Attribute>,
) -> Element {
    let has_idle_icon = idle_icon.is_some();
    let is_busy = state != MorphState::Idle;
    let is_disabled = disabled || is_busy;
    let busy_classes = busy_class_of(is_busy);
    let caller_classes = class.unwrap_or_default();
    let classes = cn(&[busy_classes, &caller_classes]);
    let glyph_items = glyphs_of(state, has_idle_icon);
    let glyphs = use_presence_list(&glyph_items, glyph_key_of, PresenceMode::PopLayout);
    let glyph_rows = glyphs.rows();
    let label = labels.of(state);
    let labels_in_place = use_swap(&label, String::clone);
    let label_rows = labels_in_place.rows();

    rsx! {
        Button {
            variant,
            size,
            r#type,
            disabled: is_disabled,
            focusable_when_disabled: true,
            class: classes,
            onclick,
            attributes,
            AnimatedSize {
                r#as: AnimatedSizeAs::Span,
                axis: SizeAxis::Width,
                content_class: "relative flex items-center gap-1.5",
                for row in glyph_rows {
                    MorphGlyph {
                        key: "{row.key}",
                        glyph: row.item,
                        idle_icon: idle_icon.clone(),
                        presence: row.presence,
                    }
                }
                for row in label_rows {
                    MorphLabel {
                        key: "{row.key}",
                        label: row.item,
                        presence: row.presence,
                    }
                }
            }
        }
    }
}

/// The glyph of one state, entering and leaving its place.
#[component]
fn MorphGlyph(glyph: Glyph, idle_icon: Option<Element>, presence: PresenceRow) -> Element {
    let should_reduce_motion = use_prefers_reduced_motion();
    let motion = swap_motion_of(should_reduce_motion());
    let presence = use_row_presence(presence, motion);
    let icon = icon_of(glyph, idle_icon);

    rsx! {
        span {
            class: "flex",
            style: presence.style(),
            "data-ndekoui-pop": presence.pop_id(),
            "data-ndekoui-presence": presence.mark(),
            onmounted: move |event| presence.on_mounted(event),
            {icon}
        }
    }
}

/// The label of one state, entering and leaving its place.
#[component]
fn MorphLabel(label: String, presence: PresenceRow) -> Element {
    let should_reduce_motion = use_prefers_reduced_motion();
    let motion = swap_motion_of(should_reduce_motion());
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
