use crate::popup::OpenChangeReason;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum InstantType {
    Delay,
    Focus,
    Dismiss,
    TrackingCursor,
    Click,
    TriggerChange,
}

impl InstantType {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Delay => "delay",
            Self::Focus => "focus",
            Self::Dismiss => "dismiss",
            Self::TrackingCursor => "tracking-cursor",
            Self::Click => "click",
            Self::TriggerChange => "trigger-change",
        }
    }
}

pub fn after_open_change(
    current: Option<InstantType>,
    next_open: bool,
    reason: OpenChangeReason,
) -> Option<InstantType> {
    let is_focus = reason == OpenChangeReason::TriggerFocus;
    let is_focus_open = next_open && is_focus;
    if is_focus_open {
        return Some(InstantType::Focus);
    }
    let is_press = reason == OpenChangeReason::TriggerPress;
    let is_escape = reason == OpenChangeReason::EscapeKey;
    let is_dismissal = is_press || is_escape;
    let is_dismiss_close = !next_open && is_dismissal;
    if is_dismiss_close {
        return Some(InstantType::Dismiss);
    }
    let is_hover = reason == OpenChangeReason::TriggerHover;
    if is_hover {
        return None;
    }
    current
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct GroupMoment {
    pub current: Option<InstantType>,
    pub is_ending: bool,
    pub last_reason: Option<OpenChangeReason>,
    pub is_instant_phase: bool,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct GroupInstant {
    kept: Option<Option<InstantType>>,
}

impl GroupInstant {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn follow(&mut self, moment: GroupMoment) -> Option<InstantType> {
        let closes_for_another = moment.last_reason == Some(OpenChangeReason::None);
        let ends_for_another = moment.is_ending && closes_for_another;
        let opens_in_phase = !moment.is_ending && moment.is_instant_phase;
        let is_layered = ends_for_another || opens_in_phase;
        if is_layered {
            let is_delay = moment.current == Some(InstantType::Delay);
            if !is_delay {
                self.kept = Some(moment.current);
            }
            return Some(InstantType::Delay);
        }
        let Some(kept) = self.kept.take() else {
            return moment.current;
        };
        kept
    }
}

pub fn popover_after_open_change(
    next_open: bool,
    reason: OpenChangeReason,
    is_keyboard_click: bool,
) -> Option<InstantType> {
    let is_press = reason == OpenChangeReason::TriggerPress;
    let is_key_press = is_press && is_keyboard_click;
    if is_key_press {
        return Some(InstantType::Click);
    }
    let is_escape = reason == OpenChangeReason::EscapeKey;
    let is_escape_close = !next_open && is_escape;
    if is_escape_close {
        return Some(InstantType::Dismiss);
    }
    let is_focus_out = reason == OpenChangeReason::FocusOut;
    if is_focus_out {
        return Some(InstantType::Focus);
    }
    None
}
