use crate::hover_intent::TriggerId;
use crate::popup::OpenChangeReason;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct TriggerFocus {
    pub trigger: TriggerId,
    pub is_visible: bool,
    pub from_enabled_trigger: bool,
    pub is_open: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FocusVerdict {
    Ignore,
    Open,
    OpenAfter(u32),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SettledBlur {
    pub left_page: bool,
    pub stays_inside: bool,
    pub onto_enabled_trigger: bool,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct FocusOpen {
    blocked: Option<TriggerId>,
}

impl FocusOpen {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn blocked(&self) -> Option<TriggerId> {
        self.blocked
    }

    pub fn window_blurred(&mut self, is_open: bool, focused_trigger: Option<TriggerId>) {
        if is_open {
            return;
        }
        let Some(trigger) = focused_trigger else {
            return;
        };
        self.blocked = Some(trigger);
    }

    pub fn open_changed(&mut self, reason: OpenChangeReason, trigger: Option<TriggerId>) {
        let is_press = reason == OpenChangeReason::TriggerPress;
        let is_escape = reason == OpenChangeReason::EscapeKey;
        let blocks = is_press || is_escape;
        if !blocks {
            return;
        }
        let Some(trigger) = trigger else {
            return;
        };
        self.blocked = Some(trigger);
    }

    pub fn pointer_left(&mut self) {
        self.blocked = None;
    }

    pub fn focused(&mut self, focus: TriggerFocus, delay: u32) -> FocusVerdict {
        if let Some(blocked) = self.blocked {
            let is_blocked_trigger = blocked == focus.trigger;
            if is_blocked_trigger {
                return FocusVerdict::Ignore;
            }
            self.blocked = None;
        }
        if !focus.is_visible {
            return FocusVerdict::Ignore;
        }
        let moves_open_popup = focus.is_open && focus.from_enabled_trigger;
        let has_no_delay = delay == 0;
        if moves_open_popup || has_no_delay {
            return FocusVerdict::Open;
        }
        FocusVerdict::OpenAfter(delay)
    }

    pub fn delay_ended(&self) -> bool {
        self.blocked.is_none()
    }

    pub fn blurred(&mut self) {
        self.blocked = None;
    }

    pub fn blur_settled(&self, blur: SettledBlur) -> bool {
        if blur.left_page {
            return false;
        }
        if blur.stays_inside {
            return false;
        }
        !blur.onto_enabled_trigger
    }
}
