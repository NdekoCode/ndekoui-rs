use ndekoui_core::kept_height::{KeptHeight, min_height_of};

#[test]
fn the_first_height_is_kept() {
    let mut kept = KeptHeight::new(320.0);
    let should_clear = kept.read_width(320.0);
    assert!(!should_clear);
    assert_eq!(kept.read_height(96.0), Some(96.0));
    assert_eq!(kept.tallest(), 96.0);
}

#[test]
fn the_box_only_grows_at_one_width() {
    let mut kept = KeptHeight::new(320.0);
    assert_eq!(kept.read_height(96.0), Some(96.0));
    assert_eq!(kept.read_height(64.0), None);
    assert_eq!(kept.read_height(96.0), None);
    assert_eq!(kept.read_height(140.0), Some(140.0));
    assert_eq!(kept.tallest(), 140.0);
}

#[test]
fn a_new_width_starts_the_measure_again() {
    let mut kept = KeptHeight::new(320.0);
    assert_eq!(kept.read_height(140.0), Some(140.0));
    let should_clear = kept.read_width(280.0);
    assert!(should_clear);
    assert_eq!(kept.tallest(), 0.0);
    assert_eq!(kept.read_height(110.0), Some(110.0));
}

#[test]
fn the_same_width_twice_clears_once() {
    let mut kept = KeptHeight::new(320.0);
    assert!(kept.read_width(280.0));
    assert!(!kept.read_width(280.0));
}

#[test]
fn an_empty_box_keeps_nothing() {
    let mut kept = KeptHeight::new(0.0);
    assert_eq!(kept.read_height(0.0), None);
}

#[test]
fn the_min_height_reads_in_pixels() {
    assert_eq!(min_height_of(120.0), "120px");
    assert_eq!(min_height_of(87.5), "87.5px");
}
