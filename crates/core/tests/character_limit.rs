use ndekoui_core::character_limit::{fits_limit, js_length};

#[test]
fn lengths_count_utf16_code_units() {
    assert_eq!(js_length(""), 0);
    assert_eq!(js_length("abc"), 3);
    assert_eq!(js_length("é"), 1);
    assert_eq!(js_length("😀"), 2);
    assert_eq!(js_length("a😀b"), 4);
}

#[test]
fn a_text_fits_up_to_the_limit() {
    assert!(fits_limit("", 0));
    assert!(fits_limit("abc", 3));
    assert!(!fits_limit("abcd", 3));
    assert!(fits_limit("a😀", 3));
    assert!(!fits_limit("a😀", 2));
}
