use ndekoui_core::is_narrow::{is_narrow_at, pixels_of};

#[test]
fn rem_follows_the_root_font_size() {
    assert_eq!(pixels_of(48.0, 16.0), 768.0);
    assert_eq!(pixels_of(48.0, 20.0), 960.0);
    assert_eq!(pixels_of(0.0, 16.0), 0.0);
}

#[test]
fn a_box_below_the_breakpoint_is_narrow() {
    assert!(is_narrow_at(500.0, 48.0, 16.0));
    assert!(is_narrow_at(767.9, 48.0, 16.0));
}

#[test]
fn a_box_at_or_above_the_breakpoint_is_not_narrow() {
    assert!(!is_narrow_at(768.0, 48.0, 16.0));
    assert!(!is_narrow_at(1200.0, 48.0, 16.0));
}

#[test]
fn a_larger_root_font_moves_the_breakpoint() {
    assert!(!is_narrow_at(800.0, 48.0, 16.0));
    assert!(is_narrow_at(800.0, 48.0, 20.0));
}
