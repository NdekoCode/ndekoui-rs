//! Focus opening a popup, as Floating UI's `useFocus` decides it inside
//! Base UI 1.9.0.

use ndekoui_core::focus_open::{FocusOpen, FocusVerdict, SettledBlur, TriggerFocus};
use ndekoui_core::popup::OpenChangeReason;

fn keyboard_focus(trigger: u32) -> TriggerFocus {
    TriggerFocus {
        trigger,
        is_visible: true,
        from_enabled_trigger: false,
        is_open: false,
    }
}

const SETTLED_OUTSIDE: SettledBlur = SettledBlur {
    left_page: false,
    stays_inside: false,
    onto_enabled_trigger: false,
};

#[test]
fn a_keyboard_focus_opens_at_once_without_a_delay() {
    let mut focus = FocusOpen::new();
    let verdict = focus.focused(keyboard_focus(1), 0);
    assert_eq!(verdict, FocusVerdict::Open);
}

#[test]
fn a_pointer_focus_opens_nothing() {
    let mut focus = FocusOpen::new();
    let pointer_focus = TriggerFocus {
        is_visible: false,
        ..keyboard_focus(1)
    };
    let verdict = focus.focused(pointer_focus, 0);
    assert_eq!(verdict, FocusVerdict::Ignore);
}

#[test]
fn a_delay_waits_unless_the_focus_moves_an_open_popup() {
    let mut focus = FocusOpen::new();
    let verdict = focus.focused(keyboard_focus(1), 300);
    assert_eq!(verdict, FocusVerdict::OpenAfter(300));
    let moving_focus = TriggerFocus {
        from_enabled_trigger: true,
        is_open: true,
        ..keyboard_focus(2)
    };
    let verdict = focus.focused(moving_focus, 300);
    assert_eq!(verdict, FocusVerdict::Open);
    let closed_moving_focus = TriggerFocus {
        is_open: false,
        ..moving_focus
    };
    let verdict = focus.focused(closed_moving_focus, 300);
    assert_eq!(verdict, FocusVerdict::OpenAfter(300));
}

#[test]
fn escape_and_a_press_block_their_trigger_until_the_pointer_leaves() {
    for reason in [OpenChangeReason::EscapeKey, OpenChangeReason::TriggerPress] {
        let mut focus = FocusOpen::new();
        focus.open_changed(reason, Some(1));
        assert_eq!(focus.blocked(), Some(1));
        assert_eq!(focus.focused(keyboard_focus(1), 0), FocusVerdict::Ignore);
        assert!(!focus.delay_ended());
        focus.pointer_left();
        assert_eq!(focus.focused(keyboard_focus(1), 0), FocusVerdict::Open);
    }
}

#[test]
fn other_reasons_block_nothing() {
    let reasons = [
        OpenChangeReason::TriggerHover,
        OpenChangeReason::TriggerFocus,
        OpenChangeReason::OutsidePress,
        OpenChangeReason::None,
    ];
    for reason in reasons {
        let mut focus = FocusOpen::new();
        focus.open_changed(reason, Some(1));
        assert_eq!(focus.blocked(), None);
    }
    let mut focus = FocusOpen::new();
    focus.open_changed(OpenChangeReason::EscapeKey, None);
    assert_eq!(focus.blocked(), None);
}

#[test]
fn a_focus_on_another_trigger_lifts_the_block() {
    let mut focus = FocusOpen::new();
    focus.open_changed(OpenChangeReason::EscapeKey, Some(1));
    assert_eq!(focus.focused(keyboard_focus(2), 0), FocusVerdict::Open);
    assert_eq!(focus.blocked(), None);
    assert_eq!(focus.focused(keyboard_focus(1), 0), FocusVerdict::Open);
}

#[test]
fn a_blur_lifts_the_block() {
    let mut focus = FocusOpen::new();
    focus.open_changed(OpenChangeReason::TriggerPress, Some(1));
    focus.blurred();
    assert_eq!(focus.blocked(), None);
    assert!(focus.delay_ended());
}

#[test]
fn leaving_the_window_blocks_a_closed_popup_s_focused_trigger() {
    let mut focus = FocusOpen::new();
    focus.window_blurred(true, Some(1));
    assert_eq!(focus.blocked(), None);
    focus.window_blurred(false, None);
    assert_eq!(focus.blocked(), None);
    focus.window_blurred(false, Some(1));
    assert_eq!(focus.blocked(), Some(1));
    assert_eq!(focus.focused(keyboard_focus(1), 0), FocusVerdict::Ignore);
}

#[test]
fn a_settled_blur_closes_only_when_the_focus_went_elsewhere() {
    let focus = FocusOpen::new();
    assert!(focus.blur_settled(SETTLED_OUTSIDE));
    let left_page = SettledBlur {
        left_page: true,
        ..SETTLED_OUTSIDE
    };
    assert!(!focus.blur_settled(left_page));
    let inside = SettledBlur {
        stays_inside: true,
        ..SETTLED_OUTSIDE
    };
    assert!(!focus.blur_settled(inside));
    let onto_trigger = SettledBlur {
        onto_enabled_trigger: true,
        ..SETTLED_OUTSIDE
    };
    assert!(!focus.blur_settled(onto_trigger));
}
