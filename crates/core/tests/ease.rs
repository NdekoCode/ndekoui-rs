//! Cubic Bézier easings as motion 14.9.1 solves them. The expected values
//! are the ones motion-utils 14.7.0's `cubicBezier` gives in Node 24.12.0.

use ndekoui_core::motion::CubicBezier;

/// How far a value may stray from motion's: the last digits can differ
/// from one engine to another.
const TOLERANCE: f64 = 1e-12;

fn assert_eased(curve: CubicBezier, expected: &[(f64, f64)]) {
    for (progress, eased) in expected {
        let actual = curve.ease(*progress);
        let gap = (actual - eased).abs();
        assert!(
            gap <= TOLERANCE,
            "{progress} eases to {actual}, not {eased}"
        );
    }
}

#[test]
fn a_strong_ease_out_rushes_then_settles() {
    let curve = CubicBezier::new(0.23, 1.0, 0.32, 1.0);

    let expected = [
        (0.0, 0.0),
        (0.05, 0.2097691758242059),
        (0.1, 0.39812410465104997),
        (0.25, 0.7753816553289054),
        (0.5, 0.9659825602658049),
        (0.75, 0.9973622543592112),
        (0.9, 0.9998653855046545),
        (1.0, 1.0),
    ];
    assert_eased(curve, &expected);
}

#[test]
fn a_standard_ease_starts_slow_and_ends_slow() {
    let curve = CubicBezier::new(0.4, 0.0, 0.2, 1.0);

    let expected = [
        (0.0, 0.0),
        (0.05, 0.005770212235124892),
        (0.1, 0.025863014891413048),
        (0.25, 0.23658736046778153),
        (0.5, 0.7755613111161981),
        (0.75, 0.9593677367393759),
        (0.9, 0.9943539287368761),
        (1.0, 1.0),
    ];
    assert_eased(curve, &expected);
}

#[test]
fn an_ease_in_starts_slow() {
    let curve = CubicBezier::new(0.42, 0.0, 1.0, 1.0);

    let expected = [
        (0.0, 0.0),
        (0.05, 0.004474615295891685),
        (0.1, 0.01702660965156298),
        (0.25, 0.09346465071882488),
        (0.5, 0.31535681257253934),
        (0.75, 0.6218618691748903),
        (0.9, 0.8394278457624711),
        (1.0, 1.0),
    ];
    assert_eased(curve, &expected);
}

#[test]
fn a_straight_curve_keeps_the_progress() {
    let curve = CubicBezier::new(0.3, 0.3, 0.7, 0.7);

    assert_eq!(curve.ease(0.37), 0.37);
}
