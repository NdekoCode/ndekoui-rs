//! Springs as motion 14.9.1 moves them: given a time and a bounce, or given
//! their physics. The expected values are the ones motion-dom's spring
//! generator gives in Node 24.12.0.

use ndekoui_core::motion::{Spring, SpringOptions, Transition};

/// How far a sample may stray from motion's: the last digits of a sine or
/// an exponential can differ from one engine to another.
const TOLERANCE: f64 = 1e-9;

fn assert_close(actual: f64, expected: f64) {
    let gap = (actual - expected).abs();
    let scale = expected.abs().max(1.0);
    let allowed = TOLERANCE * scale;
    assert!(gap <= allowed, "{actual} is not {expected}");
}

/// Checks the spring's value at each time, in milliseconds.
fn assert_samples(spring: &Spring, expected: &[(f64, f64)]) {
    for (time, value) in expected {
        let sample = spring.sample(*time);
        assert_close(sample.value, *value);
        assert!(!sample.is_done, "done at {time} ms");
    }
}

#[test]
fn a_spring_given_its_time_lands_on_time() {
    let options = SpringOptions::timed(0.3, 0.0);
    let spring = Spring::new(&options, 0.0, 100.0, 0.0);

    let landed = spring.sample(300.0);

    let expected = [
        (0.0, 0.0),
        (50.0, 45.51095125936199),
        (100.0, 81.21752183487257),
        (150.0, 94.44771835619267),
        (250.0, 99.60412196630377),
    ];
    assert_samples(&spring, &expected);
    assert_eq!(landed.value, 100.0);
    assert!(landed.is_done);
    assert_eq!(spring.settle_time(), Some(300.0));
}

#[test]
fn a_bouncing_spring_overshoots_then_lands() {
    let options = SpringOptions::timed(0.4, 0.25);
    let spring = Spring::new(&options, 0.0, 100.0, 0.0);

    let landed = spring.sample(400.0);

    let expected = [
        (50.0, 37.404847120825806),
        (120.0, 90.29507305746776),
        (200.0, 102.83215605911404),
        (280.0, 101.0322190882376),
        (399.0, 99.92039107896646),
    ];
    assert_samples(&spring, &expected);
    assert_eq!(landed.value, 100.0);
    assert!(landed.is_done);
    assert_eq!(spring.settle_time(), Some(400.0));
}

#[test]
fn a_spring_given_its_physics_settles_near_its_target() {
    let options = SpringOptions::physical(400.0, 30.0, 1.0);
    let spring = Spring::new(&options, 0.0, 100.0, 0.0);

    let expected = [
        (16.0, 4.354271436279674),
        (50.0, 29.824929133080147),
        (100.0, 69.99762647622838),
        (200.0, 101.69322920850327),
        (400.0, 100.09957831356357),
    ];
    assert_samples(&spring, &expected);
    assert_eq!(spring.settle_time(), Some(450.0));
}

#[test]
fn a_small_spring_keeps_its_starting_velocity() {
    let options = SpringOptions::physical(100.0, 10.0, 1.0);
    let spring = Spring::new(&options, 0.0, 1.0, 5.0);

    let expected = [
        (100.0, 0.6070534441656448),
        (250.0, 1.1604145292595436),
        (500.0, 1.0306193562287769),
        (1000.0, 1.004862857047356),
    ];
    assert_samples(&spring, &expected);
    assert_eq!(spring.settle_time(), Some(1350.0));
}

#[test]
fn a_spring_transition_hands_the_browser_motions_curve() {
    let transition = Transition::spring(0.3, 0.0);

    let timing = transition.css_timing();

    let curve = "linear(0, 0.0411, 0.1342, 0.2478, 0.3638, 0.4725, 0.5692, 0.6524, 0.7222, \
                 0.7798, 0.8267, 0.8644, 0.8944, 0.9181, 0.9367, 0.9513, 0.9626, 0.9714, 0.9782, \
                 0.9834, 0.9874, 0.9904, 0.9927, 0.9945, 0.9959, 0.9969, 0.9976, 0.9982, 0.9987, \
                 1)";
    assert_eq!(timing.duration, "300ms");
    assert_eq!(timing.easing, curve);
    assert_eq!(transition.milliseconds(), 300.0);
}
