//! Focus opening a popup, without a DOM: a popup that opens on hover, such
//! as a tooltip or a preview card, also opens while one of its triggers has
//! the keyboard focus, as Floating UI's `useFocus` decides it inside Base UI
//! 1.9.0.
//!
//! A flavour hands each focus event of a trigger to [`FocusOpen`] with the
//! facts it read from the page, and opens or closes the popup as the answer
//! says. After Escape or a press on the trigger closed the popup, the focus
//! still on that trigger opens nothing until the pointer leaves it or the
//! focus moves elsewhere.
//!
//! Ported from Base UI 1.9.0, MIT License, Copyright (c) 2019 Material-UI
//! SAS, whose floating-ui-react hooks come from Floating UI, MIT License,
//! Copyright (c) 2021-present Floating UI contributors.
//! THIRD_PARTY_NOTICES.md holds both notices.

use crate::hover_intent::TriggerId;
use crate::popup::OpenChangeReason;

/// What the page says about a trigger that took the focus.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct TriggerFocus {
    /// The trigger that took the focus.
    pub trigger: TriggerId,
    /// The focus came from the keyboard: the trigger matches
    /// `:focus-visible`, or, in Safari on macOS when the focus came from
    /// outside the page, the last input was a key or the trigger takes
    /// text.
    pub is_visible: bool,
    /// The focus came from another enabled trigger of the same popup.
    pub from_enabled_trigger: bool,
    /// The popup is open.
    pub is_open: bool,
}

/// What a focus on a trigger does.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FocusVerdict {
    /// Nothing.
    Ignore,
    /// Opens the popup now, with the reason `trigger-focus`.
    Open,
    /// Opens the popup after this many milliseconds, unless the trigger is
    /// blocked by then: the flavour asks [`FocusOpen::delay_ended`].
    OpenAfter(u32),
}

/// What the page says once a blur of the trigger has settled, a task after
/// the blur, so that a blur of the whole window has been seen.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SettledBlur {
    /// The focus left the page with the trigger still its active element.
    pub left_page: bool,
    /// The focus went into the popup or stayed inside the trigger, or
    /// reached the focus guard that moves it into the popup.
    pub stays_inside: bool,
    /// The focus went to an enabled trigger of the same popup, whose own
    /// focus decides.
    pub onto_enabled_trigger: bool,
}

/// Which trigger the focus may not open the popup from, as `useFocus`
/// keeps `blockFocusRef` and `blockedReferenceRef`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct FocusOpen {
    blocked: Option<TriggerId>,
}

impl FocusOpen {
    /// A focus part that blocks nothing.
    pub fn new() -> Self {
        Self::default()
    }

    /// The trigger the focus may not open the popup from.
    pub fn blocked(&self) -> Option<TriggerId> {
        self.blocked
    }

    /// The window lost the focus: `focused_trigger` is the popup's trigger
    /// when it holds the focus. A closed popup then stays closed when the
    /// person comes back to the window.
    pub fn window_blurred(&mut self, is_open: bool, focused_trigger: Option<TriggerId>) {
        if is_open {
            return;
        }
        let Some(trigger) = focused_trigger else {
            return;
        };
        self.blocked = Some(trigger);
    }

    /// The popup opened or closed for `reason`: closed by a press on its
    /// trigger or by Escape, the focus left on `trigger` opens nothing.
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

    /// The pointer left a trigger.
    pub fn pointer_left(&mut self) {
        self.blocked = None;
    }

    /// A trigger took the focus; the popup opens after `delay`
    /// milliseconds, 0 for at once.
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

    /// The open delay of a focus ended: whether the popup opens.
    pub fn delay_ended(&self) -> bool {
        self.blocked.is_none()
    }

    /// A trigger lost the focus. The flavour waits a task, then asks
    /// [`FocusOpen::blur_settled`].
    pub fn blurred(&mut self) {
        self.blocked = None;
    }

    /// A blur settled: whether the popup closes, with the reason
    /// `trigger-focus`.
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
