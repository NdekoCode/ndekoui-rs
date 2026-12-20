use crate::hover_intent::OpenedWith;
use crate::orientation::Orientation;
use crate::popup::OpenChangeReason;

pub const DEFAULT_DELAY: u32 = 50;

pub const DEFAULT_CLOSE_DELAY: u32 = 50;

pub const PATIENT_CLICK_THRESHOLD: u32 = 500;

pub const TRIGGER_IDENTIFIER: &str = "data-base-ui-navigation-menu-trigger";

pub const OWNER_VISUALLY_HIDDEN_STYLE: &str =
    "clip-path: inset(50%); position: fixed; top: 0px; left: 0px;";

const ARROW_LEFT: &str = "ArrowLeft";
const ARROW_RIGHT: &str = "ArrowRight";
const ARROW_UP: &str = "ArrowUp";
const ARROW_DOWN: &str = "ArrowDown";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ActivationDirection {
    Left,
    Right,
    Up,
    Down,
}

impl ActivationDirection {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Left => "left",
            Self::Right => "right",
            Self::Up => "up",
            Self::Down => "down",
        }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct TriggerCorner {
    pub left: f64,
    pub top: f64,
}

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

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PressState {
    pub is_open: bool,
    pub is_active: bool,
    pub opened_with: Option<OpenedWith>,
    pub sticks: bool,
}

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
