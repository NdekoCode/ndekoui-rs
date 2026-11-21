//! The panel of Base UI 1.9.0's collapsible, without a DOM: how its motion
//! is read from its computed style, what each pass of `useCollapsiblePanel`'s
//! layout effect does as the panel opens and closes, and which size it
//! draws meanwhile, through `--collapsible-panel-height` and
//! `--collapsible-panel-width`.
//!
//! Each flavour's collapsible part reads the page, hands it to these rules,
//! and applies what they return. The panel's entry and exit follow
//! `transition_status`, with Base UI's idle step and deferred ending.

use crate::transition_status::{TransitionOptions, TransitionStatus};

const AUTO: &str = "auto";
const UNTIL_FOUND: &str = "until-found";
const NO_ANIMATION: &str = "none";
const LIST_SEPARATOR: char = ',';

/// The options the collapsible walks its panel's entry and exit with, as
/// `useCollapsibleRoot` passes them to `useTransitionStatus`: the idle step,
/// and an ending look a frame late, so the panel is measured first.
pub const PANEL_TRANSITION: TransitionOptions = TransitionOptions {
    enable_idle_state: true,
    defer_ending_state: true,
    animate_initial_open: false,
};

/// How a panel moves when it opens or closes, as `getAnimationType` reads
/// it from the panel's computed style.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum PanelMotion {
    /// No transition and no keyframe animation: the panel opens and closes
    /// at once.
    #[default]
    None,
    /// A CSS transition, such as ndekoui's height transition.
    Transition,
    /// A CSS keyframe animation.
    Animation,
}

/// The panel's computed style that `getAnimationType` reads.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct PanelMotionStyle<'a> {
    /// `animation-name`, such as `none` or `slide-down, fade`.
    pub animation_name: &'a str,
    /// `animation-duration`, such as `0s` or `0.2s, 0.1s`.
    pub animation_duration: &'a str,
    /// `transition-duration`, such as `0.2s`.
    pub transition_duration: &'a str,
}

/// How the panel moves, from its computed style. `suppresses_animation` is
/// whether the part holds back the keyframe animation of a panel open from
/// the start, which still counts as one. A panel with both a transition and
/// an animation moves by its transition, as Base UI warns.
pub fn panel_motion_of(style: PanelMotionStyle<'_>, suppresses_animation: bool) -> PanelMotion {
    let has_named_animation = has_animation_name(style.animation_name);
    let may_animate = has_named_animation || suppresses_animation;
    let animation_runs = has_non_zero_duration(style.animation_duration);
    let has_animation = may_animate && animation_runs;
    let has_transition = has_non_zero_duration(style.transition_duration);
    if has_transition {
        return PanelMotion::Transition;
    }
    if has_animation {
        return PanelMotion::Animation;
    }
    PanelMotion::None
}

fn has_animation_name(names: &str) -> bool {
    let mut parts = names.split(LIST_SEPARATOR);
    parts.any(is_animation_name)
}

fn is_animation_name(part: &str) -> bool {
    let name = part.trim();
    let is_empty = name.is_empty();
    let is_none = name == NO_ANIMATION;
    !is_empty && !is_none
}

/// Whether a computed list of durations, such as `0s, 0.2s`, holds one
/// above zero.
fn has_non_zero_duration(durations: &str) -> bool {
    let mut parts = durations.split(LIST_SEPARATOR);
    parts.any(is_non_zero_duration)
}

/// Whether one computed duration, which the browser writes in seconds,
/// is above zero.
fn is_non_zero_duration(part: &str) -> bool {
    let duration = part.trim();
    let number = duration.trim_end_matches(char::is_alphabetic);
    let seconds = number.parse::<f64>();
    seconds.is_ok_and(|value| value > 0.0)
}

/// The panel's scroll size, as `getDimensions` measures it.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct PanelSize {
    /// `scrollHeight`.
    pub height: i32,
    /// `scrollWidth`.
    pub width: i32,
}

impl PanelSize {
    /// Whether the panel takes room on either side.
    pub fn has_room(self) -> bool {
        let is_tall = self.height > 0;
        let is_wide = self.width > 0;
        is_tall || is_wide
    }
}

/// The CSS variables a panel writes its size into, for its classes to
/// read.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SizeVariables {
    /// The variable of the height.
    pub height: &'static str,
    /// The variable of the width.
    pub width: &'static str,
}

/// A collapsible panel's size variables.
pub const PANEL_VARIABLES: SizeVariables = SizeVariables {
    height: "--collapsible-panel-height",
    width: "--collapsible-panel-width",
};

/// The value of a size variable: the measured side in pixels, or `auto`
/// while the panel has no measure.
pub fn size_variable(side: Option<i32>) -> String {
    let Some(pixels) = side else {
        return AUTO.to_string();
    };
    format!("{pixels}px")
}

/// The panel's `hidden`: `until-found` on a hidden panel that find-in-page
/// may open, a plain `hidden` on another hidden panel, and none while the
/// panel shows.
pub fn hidden_value(hidden_until_found: bool, is_hidden: bool) -> Option<&'static str> {
    if !is_hidden {
        return None;
    }
    if hidden_until_found {
        return Some(UNTIL_FOUND);
    }
    Some("")
}

/// The `id` a part registers with its root: its own, unless empty, as
/// `idProp || undefined` reads it.
pub fn registered_id(id: Option<String>) -> Option<String> {
    id.filter(|own| !own.is_empty())
}

/// The size the panel draws: the measured one, except for a keyframe panel
/// that closes after its measure was cleared, which starts from the last
/// size measured.
pub fn drawn_size(
    is_open: bool,
    is_mounted: bool,
    motion: PanelMotion,
    measured: Option<PanelSize>,
    last_measured: Option<PanelSize>,
) -> Option<PanelSize> {
    let is_closing = !is_open && is_mounted;
    let is_animated = motion == PanelMotion::Animation;
    let has_no_measure = measured.is_none();
    let is_closing_animation = is_closing && is_animated;
    let reuses_last = is_closing_animation && has_no_measure;
    if reuses_last {
        return last_measured;
    }
    measured
}

/// Whether the panel carries `hidden`: closed, and out of the page's flow
/// once its exit is over.
pub fn is_panel_hidden(is_open: bool, is_mounted: bool) -> bool {
    !is_open && !is_mounted
}

/// Whether the panel is drawn at all: kept in the page, kept for
/// find-in-page, or shown or leaving.
pub fn renders_panel(
    keep_mounted: bool,
    hidden_until_found: bool,
    is_mounted: bool,
    is_open: bool,
) -> bool {
    let is_kept = keep_mounted || hidden_until_found;
    let is_present = is_mounted || is_open;
    is_kept || is_present
}

/// Whether a panel hidden until found keeps its starting look while closed,
/// so it stays collapsed, unless it moves by a keyframe animation.
pub fn keeps_hidden_starting_style(
    hidden_until_found: bool,
    is_hidden: bool,
    motion: PanelMotion,
) -> bool {
    let is_hidden_until_found = hidden_until_found && is_hidden;
    let is_animated = motion == PanelMotion::Animation;
    is_hidden_until_found && !is_animated
}

/// The panel's own step: `Idle` while the part opens it at once, else the
/// collapsible's.
pub fn panel_status(
    forces_idle: bool,
    status: Option<TransitionStatus>,
) -> Option<TransitionStatus> {
    if forces_idle {
        return Some(TransitionStatus::Idle);
    }
    status
}

/// Whether the part stops forcing the panel's idle step: once the
/// collapsible's own step has left its entry.
pub fn stops_forcing_idle(forces_idle: bool, status: Option<TransitionStatus>) -> bool {
    let is_starting = status == Some(TransitionStatus::Starting);
    forces_idle && !is_starting
}

/// What the panel's layout effect reads on each pass.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct PanelPassInput {
    /// Whether the collapsible is open.
    pub is_open: bool,
    /// Whether the panel is in the page, shown or leaving.
    pub is_mounted: bool,
    /// The collapsible's step.
    pub status: Option<TransitionStatus>,
    /// How the panel moves.
    pub motion: PanelMotion,
    /// Whether the panel was open from the start and has not closed since,
    /// so its keyframe animation is held back.
    pub prevents_mount_animation: bool,
    /// Whether this opening comes from find-in-page, which reveals the panel
    /// without its motion.
    pub skips_next_open: bool,
}

/// What a pass of the panel's layout effect does.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PanelPass {
    /// Nothing changes.
    Stays,
    /// A keyframe panel open from the start keeps its measure for its first
    /// close, without drawing it.
    KeepsMeasure,
    /// The panel opens without motion: it is measured, and draws its rest
    /// look at once.
    OpensAtOnce,
    /// The panel opens by its transition: it is measured with its alignment
    /// reset until the next frame. When `skips_motion`, its transition lasts
    /// no time until it next closes, and it draws its rest look at once.
    OpensWithTransition {
        /// Whether find-in-page opened it.
        skips_motion: bool,
    },
    /// The panel opens by its keyframe animation: it is measured with no
    /// animation for that moment. When `skips_motion`, its animation lasts
    /// no time until it next closes, and it draws its rest look at once.
    OpensWithAnimation {
        /// Whether find-in-page opened it.
        skips_motion: bool,
    },
    /// The panel closes without motion: its measure is cleared and it leaves
    /// the page.
    ClosesAtOnce,
    /// The panel starts closing: it is measured, so its close starts from
    /// pixels.
    MeasuresForClose,
    /// The panel already draws its ending look without motion: it leaves the
    /// page.
    LeavesAtOnce,
    /// The panel already draws its ending look: it is measured, and leaves
    /// at once when it takes no room; a keyframe panel has its animation
    /// started again.
    MeasuresEnding,
}

impl PanelPass {
    /// Whether this pass opens the panel, which uses up a find-in-page
    /// reveal.
    pub fn is_opening(self) -> bool {
        matches!(
            self,
            Self::OpensAtOnce | Self::OpensWithTransition { .. } | Self::OpensWithAnimation { .. }
        )
    }
}

/// What a pass of the panel's layout effect does, as `useCollapsiblePanel`
/// decides it.
pub fn panel_pass(input: PanelPassInput) -> PanelPass {
    let status = input.status;
    let is_idle = status == Some(TransitionStatus::Idle);
    let is_starting = status == Some(TransitionStatus::Starting);
    let is_ending = status == Some(TransitionStatus::Ending);
    let is_still = input.motion == PanelMotion::None;
    let is_animated = input.motion == PanelMotion::Animation;
    let is_open_at_rest = input.is_open && is_idle;
    let holds_back_animation = input.prevents_mount_animation && is_animated;
    let keeps_measure = is_open_at_rest && holds_back_animation;
    if keeps_measure {
        return PanelPass::KeepsMeasure;
    }
    let is_opening = input.is_open && is_starting;
    if is_opening {
        return opening_pass(input.motion, input.skips_next_open);
    }
    let is_idle_or_starting = is_idle || is_starting;
    let is_leaving = !input.is_open && input.is_mounted;
    let starts_closing = is_leaving && is_idle_or_starting;
    if starts_closing {
        return closing_pass(is_still);
    }
    if !is_ending {
        return PanelPass::Stays;
    }
    if is_still {
        return PanelPass::LeavesAtOnce;
    }
    PanelPass::MeasuresEnding
}

fn opening_pass(motion: PanelMotion, skips_motion: bool) -> PanelPass {
    match motion {
        PanelMotion::None => PanelPass::OpensAtOnce,
        PanelMotion::Transition => PanelPass::OpensWithTransition { skips_motion },
        PanelMotion::Animation => PanelPass::OpensWithAnimation { skips_motion },
    }
}

fn closing_pass(is_still: bool) -> PanelPass {
    if is_still {
        return PanelPass::ClosesAtOnce;
    }
    PanelPass::MeasuresForClose
}

/// The `id` a part registers with its root, as Base UI keeps it: the
/// generated one until the part registers, the part's own `id` once it
/// does, and none once the part has left the page. A collapsible's panel
/// registers the id its trigger's `aria-controls` names, and an accordion
/// item's trigger the id its panel's `aria-labelledby` names.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub enum PartIdState {
    /// No part has registered yet: the generated id stands.
    #[default]
    Initial,
    /// A part with an `id` of its own has registered it.
    Registered(String),
    /// The part has left the page.
    Gone,
}

impl PartIdState {
    /// The id the other parts name, given the generated one.
    pub fn id_of(&self, generated: &str) -> Option<String> {
        match self {
            Self::Initial => Some(generated.to_string()),
            Self::Registered(id) => Some(id.clone()),
            Self::Gone => None,
        }
    }

    /// The state once a part with `id`, or with none, enters the page.
    pub fn entered(&self, id: Option<&str>) -> Self {
        if let Some(own_id) = id {
            return Self::Registered(own_id.to_string());
        }
        if *self == Self::Gone {
            return Self::Initial;
        }
        self.clone()
    }

    /// The state once the part with `id`, or with none, leaves the page:
    /// gone, unless another part has registered since.
    pub fn left(&self, id: Option<&str>) -> Self {
        let is_its_own = self.is_registered_as(id);
        if is_its_own {
            return Self::Gone;
        }
        self.clone()
    }

    /// Whether the state holds what a part with `id` registered.
    fn is_registered_as(&self, id: Option<&str>) -> bool {
        match (self, id) {
            (Self::Initial, None) => true,
            (Self::Registered(current), Some(own_id)) => current == own_id,
            _ => false,
        }
    }
}
