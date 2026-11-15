//! Values moved frame by frame as motion 14.9.1 moves them: their speed, as
//! a `MotionValue` measures it, and the glides `JSAnimation` plays. The
//! expected glides are the ones motion-dom's `keyframes` and `spring`
//! generators give in Node 24.12.0, measured and sampled as `JSAnimation`
//! does, once every sixtieth of a second rounded to the millisecond.

use ndekoui_core::motion::{
    CubicBezier, Glide, RELEASE_FRAME, SpringOptions, Transition, ValueVelocity,
};

/// How far a value may stray from motion's: the last digits of an
/// exponential can differ from one engine to another.
const TOLERANCE: f64 = 1e-9;

fn assert_close(actual: f64, expected: f64) {
    let gap = (actual - expected).abs();
    let scale = expected.abs().max(1.0);
    let allowed = TOLERANCE * scale;
    assert!(gap <= allowed, "{actual} is not {expected}");
}

/// Samples the glide once a frame until it is over, and checks the frames
/// given and how many there are.
fn assert_glide(glide: &Glide, expected: &[(usize, f64)], count: usize) {
    let mut values = Vec::new();
    let mut index: u32 = 0;
    loop {
        let elapsed = f64::from(index) * RELEASE_FRAME;
        let sample = glide.sample(elapsed);
        values.push(sample.value);
        if sample.is_done {
            break;
        }
        index += 1;
    }
    assert_eq!(values.len(), count);
    for (frame, value) in expected {
        assert_close(values[*frame], *value);
    }
}

#[test]
fn a_tween_follows_its_easing_for_its_duration() {
    let ease = CubicBezier::new(0.23, 1.0, 0.32, 1.0);
    let transition = Transition::tween(0.4, ease);

    let glide = Glide::new(&transition, 0.0, 320.0, 900.0);

    let expected = [
        (0, 0.0),
        (1, 57.42088256964584),
        (2, 107.26765501191721),
        (5, 223.29434243114156),
        (10, 299.0453030028134),
        (20, 319.77682049932895),
        (23, 319.99694209002416),
        (24, 320.0),
    ];
    assert_glide(&glide, &expected, 25);
    assert_eq!(glide.duration(), 400.0);
}

#[test]
fn a_spring_starts_with_the_speed_of_its_value() {
    let options = SpringOptions::physical(300.0, 30.0, 1.0);
    let transition = Transition::Spring(options);

    let glide = Glide::new(&transition, 96.0, 320.0, 900.0);

    let expected = [
        (0, 96.0),
        (1, 116.00643186862322),
        (2, 140.18028068835002),
        (5, 217.60024656882428),
        (10, 294.70669652904627),
        (20, 320.9764830378402),
        (32, 320.10259702663484),
        (33, 320.0),
    ];
    assert_glide(&glide, &expected, 34);
    assert_eq!(glide.duration(), 550.0);
}

#[test]
fn a_spring_against_its_speed_turns_back_first() {
    let options = SpringOptions::physical(200.0, 40.0, 1.0);
    let transition = Transition::Spring(options);

    let glide = Glide::new(&transition, -40.0, 0.0, -600.0);

    let expected = [
        (0, -39.99999999999999),
        (1, -46.40138613659326),
        (2, -47.7214294061257),
        (5, -41.0038339281651),
        (10, -26.02998399070498),
        (20, -9.880737120790643),
        (56, 0.0),
        (57, 0.0),
    ];
    assert_glide(&glide, &expected, 58);
    assert_eq!(glide.duration(), 950.0);
}

#[test]
fn an_instant_glide_lands_on_its_first_frame() {
    let glide = Glide::new(&Transition::Instant, 12.0, 320.0, 900.0);

    let first = glide.sample(0.0);

    assert_eq!(first.value, 320.0);
    assert!(first.is_done);
}

#[test]
fn a_value_moves_as_fast_as_its_last_frames() {
    let mut value = ValueVelocity::new(0.0, 0.0);

    value.set(10.0, 16.0);
    let after_one_frame = value.velocity(20.0);
    value.set(12.0, 16.0);
    let after_two_changes = value.velocity(20.0);

    assert_close(after_one_frame, 625.0);
    assert_close(after_two_changes, 750.0);
    assert_eq!(value.current(), 12.0);
}

#[test]
fn a_value_left_alone_has_no_speed() {
    let mut value = ValueVelocity::new(0.0, 0.0);
    let untouched = ValueVelocity::new(5.0, 0.0);

    value.set(10.0, 16.0);

    assert_eq!(value.velocity(50.0), 0.0);
    assert_eq!(untouched.velocity(1.0), 0.0);
}

#[test]
fn a_slow_change_counts_over_thirty_milliseconds_at_most() {
    let mut value = ValueVelocity::new(0.0, 0.0);

    value.set(30.0, 100.0);

    assert_close(value.velocity(100.0), 1000.0);
}
