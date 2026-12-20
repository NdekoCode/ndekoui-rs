use crate::transition_status::{TransitionOptions, TransitionStatus};

const AUTO: &str = "auto";
const UNTIL_FOUND: &str = "until-found";
const NO_ANIMATION: &str = "none";
const LIST_SEPARATOR: char = ',';

pub const PANEL_TRANSITION: TransitionOptions = TransitionOptions {
    enable_idle_state: true,
    defer_ending_state: true,
    animate_initial_open: false,
};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum PanelMotion {
    #[default]
    None,
    Transition,
    Animation,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct PanelMotionStyle<'a> {
    pub animation_name: &'a str,
    pub animation_duration: &'a str,
    pub transition_duration: &'a str,
}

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

fn has_non_zero_duration(durations: &str) -> bool {
    let mut parts = durations.split(LIST_SEPARATOR);
    parts.any(is_non_zero_duration)
}

fn is_non_zero_duration(part: &str) -> bool {
    let duration = part.trim();
    let number = duration.trim_end_matches(char::is_alphabetic);
    let seconds = number.parse::<f64>();
    seconds.is_ok_and(|value| value > 0.0)
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct PanelSize {
    pub height: i32,
    pub width: i32,
}

impl PanelSize {
    pub fn has_room(self) -> bool {
        let is_tall = self.height > 0;
        let is_wide = self.width > 0;
        is_tall || is_wide
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SizeVariables {
    pub height: &'static str,
    pub width: &'static str,
}

pub const PANEL_VARIABLES: SizeVariables = SizeVariables {
    height: "--collapsible-panel-height",
    width: "--collapsible-panel-width",
};

pub fn size_variable(side: Option<i32>) -> String {
    let Some(pixels) = side else {
        return AUTO.to_string();
    };
    format!("{pixels}px")
}

pub fn hidden_value(hidden_until_found: bool, is_hidden: bool) -> Option<&'static str> {
    if !is_hidden {
        return None;
    }
    if hidden_until_found {
        return Some(UNTIL_FOUND);
    }
    Some("")
}

pub fn registered_id(id: Option<String>) -> Option<String> {
    id.filter(|own| !own.is_empty())
}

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

pub fn is_panel_hidden(is_open: bool, is_mounted: bool) -> bool {
    !is_open && !is_mounted
}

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

pub fn keeps_hidden_starting_style(
    hidden_until_found: bool,
    is_hidden: bool,
    motion: PanelMotion,
) -> bool {
    let is_hidden_until_found = hidden_until_found && is_hidden;
    let is_animated = motion == PanelMotion::Animation;
    is_hidden_until_found && !is_animated
}

pub fn panel_status(
    forces_idle: bool,
    status: Option<TransitionStatus>,
) -> Option<TransitionStatus> {
    if forces_idle {
        return Some(TransitionStatus::Idle);
    }
    status
}

pub fn stops_forcing_idle(forces_idle: bool, status: Option<TransitionStatus>) -> bool {
    let is_starting = status == Some(TransitionStatus::Starting);
    forces_idle && !is_starting
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct PanelPassInput {
    pub is_open: bool,
    pub is_mounted: bool,
    pub status: Option<TransitionStatus>,
    pub motion: PanelMotion,
    pub prevents_mount_animation: bool,
    pub skips_next_open: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PanelPass {
    Stays,
    KeepsMeasure,
    OpensAtOnce,
    OpensWithTransition { skips_motion: bool },
    OpensWithAnimation { skips_motion: bool },
    ClosesAtOnce,
    MeasuresForClose,
    LeavesAtOnce,
    MeasuresEnding,
}

impl PanelPass {
    pub fn is_opening(self) -> bool {
        matches!(
            self,
            Self::OpensAtOnce | Self::OpensWithTransition { .. } | Self::OpensWithAnimation { .. }
        )
    }
}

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

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub enum PartIdState {
    #[default]
    Initial,
    Registered(String),
    Gone,
}

impl PartIdState {
    pub fn id_of(&self, generated: &str) -> Option<String> {
        match self {
            Self::Initial => Some(generated.to_string()),
            Self::Registered(id) => Some(id.clone()),
            Self::Gone => None,
        }
    }

    pub fn entered(&self, id: Option<&str>) -> Self {
        if let Some(own_id) = id {
            return Self::Registered(own_id.to_string());
        }
        if *self == Self::Gone {
            return Self::Initial;
        }
        self.clone()
    }

    pub fn left(&self, id: Option<&str>) -> Self {
        let is_its_own = self.is_registered_as(id);
        if is_its_own {
            return Self::Gone;
        }
        self.clone()
    }

    fn is_registered_as(&self, id: Option<&str>) -> bool {
        match (self, id) {
            (Self::Initial, None) => true,
            (Self::Registered(current), Some(own_id)) => current == own_id,
            _ => false,
        }
    }
}
