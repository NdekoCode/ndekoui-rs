//! When a popup skips its animation, as Base UI 1.9.0 tells its parts in
//! `data-instant`: a popup that opens on focus, closes from Escape or a
//! press on its trigger, or moves within a tooltip provider's group shows
//! and hides at once.
//!
//! Ported from Base UI 1.9.0, MIT License, Copyright (c) 2019 Material-UI
//! SAS. THIRD_PARTY_NOTICES.md holds the notice.

use crate::popup::OpenChangeReason;

/// Why a popup skips its animation, as Base UI's `instantType` names it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum InstantType {
    /// Another popup of the same group was open: this one follows it at
    /// once.
    Delay,
    /// The popup opened on focus.
    Focus,
    /// Escape or a press on the trigger closed the popup.
    Dismiss,
    /// The popup follows the pointer.
    TrackingCursor,
    /// A key press on the trigger opened or closed the popup.
    Click,
    /// The popup rests after a move from one trigger to another.
    TriggerChange,
}

impl InstantType {
    /// The value of `data-instant`.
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

/// The instant type once the popup opens (`next_open`) or closes for
/// `reason`, as Base UI's `applyPopupOpenChange` maps it: a focus opens at
/// once, Escape and a press on the trigger close at once, a hover animates,
/// and any other reason keeps `current`.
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

/// What a tooltip in a provider's group reads to skip its animation.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct GroupMoment {
    /// The instant type now.
    pub current: Option<InstantType>,
    /// The popup plays its exit animation.
    pub is_ending: bool,
    /// The reason of the popup's last open change.
    pub last_reason: Option<OpenChangeReason>,
    /// The group follows another popup, so this one opens at once.
    pub is_instant_phase: bool,
}

/// The layer a tooltip root puts over its instant type while its group
/// moves from one tooltip to the next, and takes off afterwards.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct GroupInstant {
    /// The instant type under the layer: `None` without a layer,
    /// `Some(None)` over no instant type.
    kept: Option<Option<InstantType>>,
}

impl GroupInstant {
    /// No layer.
    pub fn new() -> Self {
        Self::default()
    }

    /// The instant type for `moment`: `delay` while the tooltip opens in
    /// its group's instant phase, or closes because another opened (the
    /// reason `none`); once that ends, the instant type from before.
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

/// The instant type once a popover opens (`next_open`) or closes for
/// `reason`, as Base UI's `PopoverStore.setOpen` sets it: a press on the
/// trigger from the keyboard (`is_keyboard_click`) and Escape act at once,
/// so does a close when the focus leaves, and anything else animates.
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
