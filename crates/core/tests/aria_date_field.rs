use ndekoui_core::aria_date_field::{DateFieldState, FieldKind, SegmentKind};
use ndekoui_core::date::CalendarDate;

#[test]
fn a_digit_that_can_grow_keeps_the_focus_on_its_segment() {
    let today = CalendarDate::new(2026, 11, 20).unwrap();
    let mut state = DateFieldState::new(FieldKind::Date, None, today);

    let typed = state.type_text(SegmentKind::Month, "", "1");

    assert_eq!(typed.entered, "1");
    assert!(!typed.focus_next);
    assert_eq!(state.segments()[0].text, "1");
}
