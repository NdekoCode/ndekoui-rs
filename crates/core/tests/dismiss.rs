//! When the Escape key or a press outside closes a popup, as Base UI's
//! `useDismiss` decides: intentional clicks for a dialog, sloppy presses for
//! a popover's touches, presses that start inside or before the popup
//! opened, scrollbars, triggers, and keys being composed.

use ndekoui_core::dismiss::{
    DismissTracker, OutsidePress, OutsidePressEvents, PointerKind, PressEnd, PressEnding,
    PressKind, PressMode,
};

const INTENTIONAL: OutsidePressEvents = OutsidePressEvents::all(PressMode::Intentional);
const SLOPPY: OutsidePressEvents = OutsidePressEvents::all(PressMode::Sloppy);
const POPOVER: OutsidePressEvents = OutsidePressEvents {
    mouse: PressMode::Intentional,
    touch: PressMode::Sloppy,
};
const PRIMARY: i16 = 0;
const SECONDARY: i16 = 2;

fn outside(kind: PressKind) -> OutsidePress {
    OutsidePress {
        kind,
        is_inside: false,
        is_on_trigger: false,
        is_on_scrollbar: false,
        detail: 1,
        is_virtual: false,
        is_allowed: true,
    }
}

fn inside(kind: PressKind) -> OutsidePress {
    OutsidePress {
        is_inside: true,
        ..outside(kind)
    }
}

const ENDS_OUTSIDE: PressEnding = PressEnding {
    is_cancel: false,
    is_inside: false,
    is_allowed: true,
};

const ENDS_INSIDE: PressEnding = PressEnding {
    is_cancel: false,
    is_inside: true,
    is_allowed: true,
};

const CANCELLED: PressEnding = PressEnding {
    is_cancel: true,
    is_inside: false,
    is_allowed: true,
};

/// A mouse press outside, as the page sends it to an intentional popup:
/// pointerdown, mousedown, pointerup, mouseup, then the click.
fn mouse_press_outside(tracker: &mut DismissTracker, events: OutsidePressEvents) -> bool {
    tracker.pointer_captured(PRIMARY, PointerKind::Mouse);
    let on_pointer_down = tracker.closes(outside(PressKind::PointerDown), events);
    let checks_mouse_down = tracker.mouse_captured();
    assert!(checks_mouse_down);
    let on_mouse_down = tracker.closes(outside(PressKind::MouseDown), events);
    let pointer_up = tracker.press_ended(ENDS_OUTSIDE, events);
    assert_eq!(pointer_up, PressEnd::Nothing);
    let mouse_up = tracker.press_ended(ENDS_OUTSIDE, events);
    assert_eq!(mouse_up, PressEnd::Nothing);
    tracker.click_captured();
    let on_click = tracker.closes(outside(PressKind::Click), events);
    on_pointer_down || on_mouse_down || on_click
}

#[test]
fn an_intentional_popup_closes_on_the_click_of_a_press_outside() {
    let mut tracker = DismissTracker::new();
    tracker.pointer_captured(PRIMARY, PointerKind::Mouse);
    assert!(!tracker.closes(outside(PressKind::PointerDown), INTENTIONAL));
    assert!(tracker.mouse_captured());
    assert!(!tracker.closes(outside(PressKind::MouseDown), INTENTIONAL));
    assert!(tracker.closes(outside(PressKind::Click), INTENTIONAL));
}

#[test]
fn a_press_outside_closes_once_whatever_the_order() {
    let mut tracker = DismissTracker::new();
    assert!(mouse_press_outside(&mut tracker, INTENTIONAL));
}

#[test]
fn a_click_whose_press_began_before_the_popup_opened_closes_nothing() {
    let mut tracker = DismissTracker::new();
    assert!(!tracker.closes(outside(PressKind::Click), INTENTIONAL));
}

#[test]
fn a_secondary_press_does_not_count_as_a_press_while_open() {
    let mut tracker = DismissTracker::new();
    tracker.pointer_captured(SECONDARY, PointerKind::Mouse);
    assert!(!tracker.closes(outside(PressKind::Click), INTENTIONAL));
}

#[test]
fn a_click_from_a_key_closes_without_a_press() {
    let mut tracker = DismissTracker::new();
    let key_click = OutsidePress {
        detail: 0,
        is_virtual: true,
        ..outside(PressKind::Click)
    };
    assert!(tracker.closes(key_click, INTENTIONAL));
}

#[test]
fn a_press_that_starts_inside_and_ends_outside_closes_nothing() {
    let mut tracker = DismissTracker::new();
    tracker.pointer_captured(PRIMARY, PointerKind::Mouse);
    tracker.press_started_inside(PRIMARY);
    assert!(!tracker.closes(inside(PressKind::PointerDown), INTENTIONAL));
    let ended = tracker.press_ended(ENDS_OUTSIDE, INTENTIONAL);
    assert_eq!(ended, PressEnd::SuppressNextClick);
    assert!(!tracker.closes(outside(PressKind::Click), INTENTIONAL));
}

#[test]
fn the_suppression_is_spent_by_one_click() {
    let mut tracker = DismissTracker::new();
    tracker.pointer_captured(PRIMARY, PointerKind::Mouse);
    tracker.press_started_inside(PRIMARY);
    tracker.press_ended(ENDS_OUTSIDE, INTENTIONAL);
    assert!(!tracker.closes(outside(PressKind::Click), INTENTIONAL));
    assert!(mouse_press_outside(&mut tracker, INTENTIONAL));
}

#[test]
fn a_new_press_outside_clears_a_suppression() {
    let mut tracker = DismissTracker::new();
    tracker.pointer_captured(PRIMARY, PointerKind::Mouse);
    tracker.press_started_inside(PRIMARY);
    tracker.press_ended(ENDS_OUTSIDE, INTENTIONAL);
    tracker.pointer_captured(PRIMARY, PointerKind::Mouse);
    assert!(tracker.mouse_captured());
    assert!(!tracker.closes(outside(PressKind::MouseDown), INTENTIONAL));
    assert!(tracker.closes(outside(PressKind::Click), INTENTIONAL));
}

#[test]
fn a_press_that_starts_and_ends_inside_suppresses_nothing() {
    let mut tracker = DismissTracker::new();
    tracker.pointer_captured(PRIMARY, PointerKind::Mouse);
    tracker.press_started_inside(PRIMARY);
    let ended = tracker.press_ended(ENDS_INSIDE, INTENTIONAL);
    assert_eq!(ended, PressEnd::Nothing);
    assert!(!tracker.closes(inside(PressKind::Click), INTENTIONAL));
    assert!(tracker.closes(outside(PressKind::Click), INTENTIONAL));
}

#[test]
fn a_press_end_the_popup_refuses_suppresses_nothing() {
    let mut tracker = DismissTracker::new();
    tracker.pointer_captured(PRIMARY, PointerKind::Mouse);
    tracker.press_started_inside(PRIMARY);
    let refused = PressEnding {
        is_allowed: false,
        ..ENDS_OUTSIDE
    };
    assert_eq!(tracker.press_ended(refused, INTENTIONAL), PressEnd::Nothing);
}

#[test]
fn a_prevented_press_from_inside_suppresses_briefly() {
    let mut tracker = DismissTracker::new();
    tracker.pointer_captured(PRIMARY, PointerKind::Mouse);
    tracker.press_started_inside(PRIMARY);
    tracker.inside_press_prevented();
    let ended = tracker.press_ended(ENDS_OUTSIDE, INTENTIONAL);
    let PressEnd::SuppressBriefly(suppression) = ended else {
        panic!("expected a brief suppression, got {ended:?}");
    };
    tracker.brief_suppression_over(suppression);
    assert!(tracker.closes(outside(PressKind::Click), INTENTIONAL));
}

#[test]
fn a_brief_suppression_still_spends_a_click_before_its_task() {
    let mut tracker = DismissTracker::new();
    tracker.pointer_captured(PRIMARY, PointerKind::Mouse);
    tracker.press_started_inside(PRIMARY);
    tracker.inside_press_prevented();
    let ended = tracker.press_ended(ENDS_OUTSIDE, INTENTIONAL);
    assert!(matches!(ended, PressEnd::SuppressBriefly(_)));
    assert!(!tracker.closes(outside(PressKind::Click), INTENTIONAL));
}

#[test]
fn an_old_brief_suppression_timer_leaves_a_newer_one() {
    let mut tracker = DismissTracker::new();
    tracker.pointer_captured(PRIMARY, PointerKind::Mouse);
    tracker.press_started_inside(PRIMARY);
    tracker.inside_press_prevented();
    let PressEnd::SuppressBriefly(first) = tracker.press_ended(ENDS_OUTSIDE, INTENTIONAL) else {
        panic!("expected a brief suppression");
    };
    tracker.pointer_captured(PRIMARY, PointerKind::Mouse);
    tracker.press_started_inside(PRIMARY);
    assert_eq!(
        tracker.press_ended(ENDS_OUTSIDE, INTENTIONAL),
        PressEnd::SuppressNextClick
    );
    tracker.brief_suppression_over(first);
    assert!(!tracker.closes(outside(PressKind::Click), INTENTIONAL));
}

#[test]
fn a_cancelled_press_forgets_the_press_while_open() {
    let mut tracker = DismissTracker::new();
    tracker.pointer_captured(PRIMARY, PointerKind::Mouse);
    assert_eq!(
        tracker.press_ended(CANCELLED, INTENTIONAL),
        PressEnd::Nothing
    );
    assert!(!tracker.closes(outside(PressKind::Click), INTENTIONAL));
}

#[test]
fn a_cancelled_prevented_press_from_inside_suppresses_briefly() {
    let mut tracker = DismissTracker::new();
    tracker.pointer_captured(PRIMARY, PointerKind::Mouse);
    tracker.press_started_inside(PRIMARY);
    tracker.inside_press_prevented();
    let ended = tracker.press_ended(CANCELLED, INTENTIONAL);
    assert!(matches!(ended, PressEnd::SuppressBriefly(_)));
}

#[test]
fn triggers_scrollbars_and_refusals_never_close() {
    let mut tracker = DismissTracker::new();
    tracker.pointer_captured(PRIMARY, PointerKind::Mouse);
    let on_trigger = OutsidePress {
        is_on_trigger: true,
        ..outside(PressKind::Click)
    };
    assert!(!tracker.closes(on_trigger, INTENTIONAL));
    let on_scrollbar = OutsidePress {
        is_on_scrollbar: true,
        ..outside(PressKind::Click)
    };
    assert!(!tracker.closes(on_scrollbar, INTENTIONAL));
    let refused = OutsidePress {
        is_allowed: false,
        ..outside(PressKind::Click)
    };
    assert!(!tracker.closes(refused, INTENTIONAL));
    assert!(tracker.closes(outside(PressKind::Click), INTENTIONAL));
}

#[test]
fn a_sloppy_popup_closes_as_the_press_starts() {
    let mut tracker = DismissTracker::new();
    tracker.pointer_captured(PRIMARY, PointerKind::Mouse);
    assert!(tracker.closes(outside(PressKind::PointerDown), SLOPPY));
}

#[test]
fn a_sloppy_popup_ignores_clicks_and_presses_inside() {
    let mut tracker = DismissTracker::new();
    tracker.pointer_captured(PRIMARY, PointerKind::Mouse);
    assert!(!tracker.closes(inside(PressKind::PointerDown), SLOPPY));
    assert!(!tracker.closes(outside(PressKind::Click), SLOPPY));
}

#[test]
fn a_touch_closes_a_sloppy_popup_through_its_mouse_down() {
    let mut tracker = DismissTracker::new();
    tracker.touch_captured();
    let expiry = tracker.touch_started(10.0, 10.0, false, SLOPPY);
    assert!(expiry.is_some());
    tracker.pointer_captured(PRIMARY, PointerKind::Touch);
    assert!(!tracker.closes(outside(PressKind::PointerDown), SLOPPY));
    assert!(!tracker.touch_ended(false, SLOPPY));
    assert!(tracker.mouse_captured());
    assert!(tracker.closes(outside(PressKind::MouseDown), SLOPPY));
}

#[test]
fn a_touch_that_moves_far_closes_at_once() {
    let mut tracker = DismissTracker::new();
    tracker.touch_captured();
    tracker.touch_started(0.0, 0.0, false, SLOPPY);
    assert!(!tracker.touch_moved(3.0, 4.0, false, SLOPPY));
    assert!(tracker.touch_moved(0.0, 11.0, false, SLOPPY));
    assert!(tracker.closes(outside(PressKind::TouchMove), SLOPPY));
}

#[test]
fn a_touch_that_moved_a_little_closes_on_its_end() {
    let mut tracker = DismissTracker::new();
    tracker.touch_captured();
    tracker.touch_started(0.0, 0.0, false, SLOPPY);
    assert!(!tracker.touch_moved(6.0, 0.0, false, SLOPPY));
    assert!(tracker.touch_ended(false, SLOPPY));
    assert!(tracker.closes(outside(PressKind::TouchEnd), SLOPPY));
}

#[test]
fn an_expired_touch_skips_its_mouse_down() {
    let mut tracker = DismissTracker::new();
    tracker.touch_captured();
    let Some(expiry) = tracker.touch_started(0.0, 0.0, false, SLOPPY) else {
        panic!("a touch outside is followed");
    };
    tracker.touch_expired(expiry);
    assert!(!tracker.mouse_captured());
}

#[test]
fn a_press_after_a_touch_keeps_its_expiry_from_running() {
    let mut tracker = DismissTracker::new();
    tracker.touch_captured();
    let Some(expiry) = tracker.touch_started(0.0, 0.0, false, SLOPPY) else {
        panic!("a touch outside is followed");
    };
    tracker.pointer_captured(PRIMARY, PointerKind::Touch);
    tracker.touch_expired(expiry);
    assert!(tracker.mouse_captured());
}

#[test]
fn touches_inside_or_in_intentional_mode_are_not_followed() {
    let mut tracker = DismissTracker::new();
    tracker.touch_captured();
    assert!(tracker.touch_started(0.0, 0.0, true, SLOPPY).is_none());
    assert!(
        tracker
            .touch_started(0.0, 0.0, false, INTENTIONAL)
            .is_none()
    );
    assert!(!tracker.touch_moved(50.0, 50.0, false, SLOPPY));
    assert!(!tracker.touch_ended(false, SLOPPY));
}

#[test]
fn a_popover_reads_the_mode_of_each_pointer() {
    let mut tracker = DismissTracker::new();
    tracker.pointer_captured(PRIMARY, PointerKind::Mouse);
    assert_eq!(tracker.mode(POPOVER), PressMode::Intentional);
    assert!(!tracker.closes(outside(PressKind::MouseDown), POPOVER));
    assert!(tracker.closes(outside(PressKind::Click), POPOVER));

    let mut touched = DismissTracker::new();
    touched.touch_captured();
    assert_eq!(touched.pointer(), PointerKind::Touch);
    assert_eq!(touched.mode(POPOVER), PressMode::Sloppy);
    assert!(touched.touch_started(0.0, 0.0, false, POPOVER).is_some());
}

#[test]
fn closing_forgets_the_session() {
    let mut tracker = DismissTracker::new();
    tracker.pointer_captured(PRIMARY, PointerKind::Touch);
    tracker.press_started_inside(PRIMARY);
    tracker.close();
    assert_eq!(tracker, DismissTracker::new());
    assert_eq!(tracker.pointer(), PointerKind::Unknown);
}

#[test]
fn pointer_types_name_their_pointer() {
    assert_eq!(PointerKind::of_pointer_type("mouse"), PointerKind::Mouse);
    assert_eq!(PointerKind::of_pointer_type("touch"), PointerKind::Touch);
    assert_eq!(PointerKind::of_pointer_type("pen"), PointerKind::Pen);
    assert_eq!(PointerKind::of_pointer_type(""), PointerKind::Unknown);
    assert_eq!(SLOPPY.for_pointer(PointerKind::Pen), PressMode::Sloppy);
    assert_eq!(
        POPOVER.for_pointer(PointerKind::Pen),
        PressMode::Intentional
    );
}

#[test]
fn escape_closes_a_listening_popup() {
    let tracker = DismissTracker::new();
    assert!(tracker.escape_closes("Escape", false, true));
    assert!(!tracker.escape_closes("Escape", false, false));
    assert!(!tracker.escape_closes("Enter", false, true));
    assert!(!tracker.escape_closes("Escape", true, true));
}

#[test]
fn escape_waits_for_a_composition_to_settle() {
    let mut tracker = DismissTracker::new();
    tracker.composition_started();
    assert!(!tracker.escape_closes("Escape", false, true));
    let ended = tracker.composition_ended();
    assert!(!tracker.escape_closes("Escape", false, true));
    tracker.composition_settled(ended);
    assert!(tracker.escape_closes("Escape", false, true));
}

#[test]
fn an_old_composition_timer_leaves_a_new_composition() {
    let mut tracker = DismissTracker::new();
    let ended = tracker.composition_ended();
    tracker.composition_started();
    tracker.composition_settled(ended);
    assert!(!tracker.escape_closes("Escape", false, true));
}
