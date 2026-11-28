use ndekoui_core::slider_input::{
    allowed_value, is_decimal_draft, shows_reset, texts_of, typed_number,
};

#[test]
fn drafts_take_digits_one_point_and_a_leading_minus() {
    assert!(is_decimal_draft(""));
    assert!(is_decimal_draft("-"));
    assert!(is_decimal_draft("-12.5"));
    assert!(is_decimal_draft(".5"));
    assert!(is_decimal_draft("3."));
    assert!(!is_decimal_draft("1.2.3"));
    assert!(!is_decimal_draft("1-2"));
    assert!(!is_decimal_draft("1e3"));
    assert!(!is_decimal_draft("--1"));
}

#[test]
fn typed_numbers_read_as_parse_float_does() {
    assert_eq!(typed_number(""), Some(0.0));
    assert_eq!(typed_number("-"), Some(0.0));
    assert_eq!(typed_number("3."), Some(3.0));
    assert_eq!(typed_number(".5"), Some(0.5));
    assert_eq!(typed_number("-.5"), Some(-0.5));
    assert_eq!(typed_number("."), None);
    assert_eq!(typed_number("-."), None);
}

#[test]
fn a_typed_value_stays_in_range_and_between_neighbours() {
    assert_eq!(allowed_value(140.0, 0, &[40.0], 0.0, 100.0), 100.0);
    assert_eq!(allowed_value(-3.0, 0, &[40.0], 0.0, 100.0), 0.0);
    assert_eq!(allowed_value(30.0, 0, &[8.0, 24.0], 0.0, 40.0), 24.0);
    assert_eq!(allowed_value(2.0, 1, &[8.0, 24.0], 0.0, 40.0), 8.0);
}

#[test]
fn texts_read_as_javascript_writes_numbers() {
    assert_eq!(
        texts_of(&[40.0, 2.5]),
        vec!["40".to_string(), "2.5".to_string()]
    );
}

#[test]
fn the_reset_shows_once_a_value_left_its_default() {
    assert!(!shows_reset(&[25.0], &[25.0]));
    assert!(shows_reset(&[30.0], &[25.0]));
    assert!(!shows_reset(&[30.0, 40.0], &[25.0]));
}
