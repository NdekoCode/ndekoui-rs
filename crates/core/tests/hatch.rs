use ndekoui_core::hatch::{HATCH_STRENGTH, hatch_of};

#[test]
fn the_stripes_mix_the_color_at_its_strength() {
    let expected = "repeating-linear-gradient(135deg, color-mix(in oklab, var(--primary) 45%, transparent) 0 1.5px, transparent 1.5px 5px)";
    assert_eq!(hatch_of("var(--primary)", HATCH_STRENGTH), expected);
}

#[test]
fn a_strength_prints_as_javascript_prints_it() {
    let hatched = hatch_of("red", 30.0);
    assert!(hatched.contains("red 30%"));
    let fine = hatch_of("red", 12.5);
    assert!(fine.contains("red 12.5%"));
}
