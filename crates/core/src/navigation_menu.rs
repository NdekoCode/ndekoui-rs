//! The rules of Base UI 1.9.0's Navigation Menu that read no page: which
//! way the content slides when the menu moves to another trigger, which key
//! opens a trigger's content, whether a press on a trigger opens or closes
//! the menu, and when the focus goes back to the trigger as it closes.
//!
//! Ported from Base UI 1.9.0, MIT License, Copyright (c) 2019 Material-UI
//! SAS. THIRD_PARTY_NOTICES.md holds the notice.

use crate::hover_intent::OpenedWith;
use crate::orientation::Orientation;
use crate::popup::OpenChangeReason;

/// Milliseconds the pointer rests on a trigger before its content opens, as
/// Base UI's `delay` default.
pub const DEFAULT_DELAY: u32 = 50;

/// Milliseconds from the pointer leaving the menu to its closing, as Base
/// UI's `closeDelay` default.
pub const DEFAULT_CLOSE_DELAY: u32 = 50;

/// Milliseconds after a hover opens the menu during which a press on the
/// same trigger keeps it open, as Base UI's `PATIENT_CLICK_THRESHOLD`.
pub const PATIENT_CLICK_THRESHOLD: u32 = 500;

/// The attribute every trigger carries, so a press on one never counts as
/// a press outside the menu.
pub const TRIGGER_IDENTIFIER: &str = "data-base-ui-navigation-menu-trigger";

/// The style of the hidden element that owns the viewport next to the
/// active trigger, as Base UI's `ownerVisuallyHidden`.
pub const OWNER_VISUALLY_HIDDEN_STYLE: &str =
    "clip-path: inset(50%); position: fixed; top: 0px; left: 0px;";

const ARROW_LEFT: &str = "ArrowLeft";
const ARROW_RIGHT: &str = "ArrowRight";
const ARROW_UP: &str = "ArrowUp";
const ARROW_DOWN: &str = "ArrowDown";

/// Which way the menu moved from one trigger to the next, as Base UI's
/// `data-activation-direction`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ActivationDirection {
    /// To a trigger on the left.
    Left,
    /// To a trigger on the right.
    Right,
    /// To a trigger above.
    Up,
    /// To a trigger below.
    Down,
}

impl ActivationDirection {
    /// The value of `data-activation-direction`.
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Left => "left",
            Self::Right => "right",
            Self::Up => "up",
            Self::Down => "down",
        }
    }
}

/// Where a trigger's box starts in the viewport.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct TriggerCorner {
    /// The left edge, in pixels.
    pub left: f64,
    /// The top edge, in pixels.
    pub top: f64,
}

/// The way the menu moves from the trigger at `previous` to the one at
/// `next`, along the list, or `None` when they stand level, as Base UI's
/// trigger works it out on activation.
pub fn activation_direction(
    orientation: Orientation,
    previous: TriggerCorner,
    next: TriggerCorner,
) -> Option<ActivationDirection> {
    match orientation {
        Orientation::Horizontal => horizontal_direction(previous.left, next.left),
        Orientation::Vertical => vertical_direction(previous.top, next.top),
    }
}

fn horizontal_direction(previous: f64, next: f64) -> Option<ActivationDirection> {
    let is_level = next == previous;
    if is_level {
        return None;
    }
    let is_moving_right = next > previous;
    if is_moving_right {
        return Some(ActivationDirection::Right);
    }
    Some(ActivationDirection::Left)
}

fn vertical_direction(previous: f64, next: f64) -> Option<ActivationDirection> {
    let is_level = next == previous;
    if is_level {
        return None;
    }
    let is_moving_down = next > previous;
    if is_moving_down {
        return Some(ActivationDirection::Down);
    }
    Some(ActivationDirection::Up)
}

/// Whether `key` on a trigger of a top-level list opens its content: the
/// arrow that points into the content, as Base UI's trigger reads it.
pub fn opens_on_key(orientation: Orientation, key: &str, is_rtl: bool) -> bool {
    match orientation {
        Orientation::Horizontal => key == ARROW_DOWN,
        Orientation::Vertical => {
            let open_key = vertical_open_key(is_rtl);
            key == open_key
        }
    }
}

fn vertical_open_key(is_rtl: bool) -> &'static str {
    if is_rtl {
        return ARROW_LEFT;
    }
    ARROW_RIGHT
}

/// Whether the list stops `key` from reaching the page: the arrows along
/// it, which move between its triggers.
pub fn list_stops_key(orientation: Orientation, key: &str) -> bool {
    match orientation {
        Orientation::Horizontal => {
            let is_left = key == ARROW_LEFT;
            let is_right = key == ARROW_RIGHT;
            is_left || is_right
        }
        Orientation::Vertical => {
            let is_up = key == ARROW_UP;
            let is_down = key == ARROW_DOWN;
            is_up || is_down
        }
    }
}

/// The menu as a press on one of its triggers finds it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PressState {
    /// The menu is open, on any trigger.
    pub is_open: bool,
    /// The menu is open on the pressed trigger.
    pub is_active: bool,
    /// What opened the menu on this trigger, if it is still known.
    pub opened_with: Option<OpenedWith>,
    /// A hover opened the menu less than [`PATIENT_CLICK_THRESHOLD`] ago.
    pub sticks: bool,
}

/// Whether a press on a trigger leaves the menu open, as Base UI's
/// `useClick` decides with `toggle` on the active trigger: a closed menu or
/// another trigger's content opens; the active trigger's content stays open
/// when a hover opened it a moment ago, and closes otherwise.
pub fn press_opens(state: PressState) -> bool {
    if !state.is_open {
        return true;
    }
    if !state.is_active {
        return true;
    }
    let Some(opened_with) = state.opened_with else {
        return false;
    };
    if !state.sticks {
        return false;
    }
    let is_press = opened_with == OpenedWith::Press;
    let is_key = opened_with == OpenedWith::Key;
    let is_click_like = is_press || is_key;
    !is_click_like
}

/// Whether the focus goes back to the trigger as the menu closes for
/// `reason`: not after a hover, a press outside or the focus leaving.
pub fn returns_focus(reason: Option<OpenChangeReason>) -> bool {
    let Some(reason) = reason else {
        return true;
    };
    let is_hover = reason == OpenChangeReason::TriggerHover;
    let is_outside = reason == OpenChangeReason::OutsidePress;
    let is_focus_out = reason == OpenChangeReason::FocusOut;
    let is_blocked = is_hover || is_outside || is_focus_out;
    !is_blocked
}

#[cfg(test)]
mod tests {
    use super::*;

    fn corner(left: f64, top: f64) -> TriggerCorner {
        TriggerCorner { left, top }
    }

    #[test]
    fn horizontal_moves_follow_the_left_edge() {
        let first = corner(10.0, 0.0);
        let second = corner(90.0, 0.0);
        let right = activation_direction(Orientation::Horizontal, first, second);
        assert_eq!(right, Some(ActivationDirection::Right));
        let left = activation_direction(Orientation::Horizontal, second, first);
        assert_eq!(left, Some(ActivationDirection::Left));
        let level = activation_direction(Orientation::Horizontal, first, corner(10.0, 40.0));
        assert_eq!(level, None);
    }

    #[test]
    fn vertical_moves_follow_the_top_edge() {
        let first = corner(0.0, 10.0);
        let second = corner(0.0, 50.0);
        let down = activation_direction(Orientation::Vertical, first, second);
        assert_eq!(down, Some(ActivationDirection::Down));
        let up = activation_direction(Orientation::Vertical, second, first);
        assert_eq!(up, Some(ActivationDirection::Up));
        assert_eq!(ActivationDirection::Up.as_str(), "up");
    }

    #[test]
    fn the_arrow_into_the_content_opens_it() {
        assert!(opens_on_key(Orientation::Horizontal, ARROW_DOWN, false));
        assert!(!opens_on_key(Orientation::Horizontal, ARROW_RIGHT, false));
        assert!(opens_on_key(Orientation::Vertical, ARROW_RIGHT, false));
        assert!(opens_on_key(Orientation::Vertical, ARROW_LEFT, true));
        assert!(!opens_on_key(Orientation::Vertical, ARROW_DOWN, false));
    }

    #[test]
    fn the_list_stops_the_arrows_along_it() {
        assert!(list_stops_key(Orientation::Horizontal, ARROW_LEFT));
        assert!(!list_stops_key(Orientation::Horizontal, ARROW_DOWN));
        assert!(list_stops_key(Orientation::Vertical, ARROW_DOWN));
        assert!(!list_stops_key(Orientation::Vertical, "Home"));
    }

    #[test]
    fn a_press_opens_a_closed_menu_or_another_trigger() {
        let closed = PressState {
            is_open: false,
            is_active: false,
            opened_with: None,
            sticks: false,
        };
        assert!(press_opens(closed));
        let elsewhere = PressState {
            is_open: true,
            ..closed
        };
        assert!(press_opens(elsewhere));
    }

    #[test]
    fn a_patient_press_closes_what_a_hover_opened() {
        let hovered = PressState {
            is_open: true,
            is_active: true,
            opened_with: Some(OpenedWith::Hover),
            sticks: true,
        };
        assert!(press_opens(hovered));
        let later = PressState {
            sticks: false,
            ..hovered
        };
        assert!(!press_opens(later));
        let pressed = PressState {
            opened_with: Some(OpenedWith::Press),
            ..hovered
        };
        assert!(!press_opens(pressed));
        let unknown = PressState {
            opened_with: None,
            ..hovered
        };
        assert!(!press_opens(unknown));
    }

    #[test]
    fn the_focus_returns_unless_the_user_left() {
        assert!(returns_focus(None));
        assert!(returns_focus(Some(OpenChangeReason::EscapeKey)));
        assert!(returns_focus(Some(OpenChangeReason::LinkPress)));
        assert!(!returns_focus(Some(OpenChangeReason::TriggerHover)));
        assert!(!returns_focus(Some(OpenChangeReason::OutsidePress)));
        assert!(!returns_focus(Some(OpenChangeReason::FocusOut)));
    }
}
