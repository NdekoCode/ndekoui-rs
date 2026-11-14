//! The state machines of a motion number: the trend its digits roll in,
//! and each digit's wheel. The expected values are the ones ndekoui's
//! `motion-number.tsx` gives.

use ndekoui_core::motion::{
    CELL_COUNT, DigitWheel, NumberTrend, NumberTrendState, WheelMove, strip_text,
    translate_of_cell, wrap_into_strip,
};

#[test]
fn a_first_value_rolls_up() {
    let state = NumberTrendState::first(5.0);

    assert_eq!(state.trend(), NumberTrend::Up);
}

#[test]
fn a_falling_value_rolls_down_until_it_rises() {
    let mut state = NumberTrendState::first(5.0);

    state.follow(3.0);
    assert_eq!(state.trend(), NumberTrend::Down);

    state.follow(3.0);
    assert_eq!(state.trend(), NumberTrend::Down);

    state.follow(4.0);
    assert_eq!(state.trend(), NumberTrend::Up);
}

#[test]
fn negative_zero_is_a_new_value_that_does_not_fall() {
    let mut state = NumberTrendState::first(1.0);
    state.follow(0.0);
    assert_eq!(state.trend(), NumberTrend::Down);

    state.follow(-0.0);

    assert_eq!(state.trend(), NumberTrend::Up);
}

#[test]
fn not_a_number_rolls_up() {
    let mut state = NumberTrendState::first(4.0);
    state.follow(1.0);

    state.follow(f64::NAN);

    assert_eq!(state.trend(), NumberTrend::Up);
}

#[test]
fn a_wheel_rests_on_the_middle_copy_of_its_strip() {
    let transform = DigitWheel::resting_transform(3);

    assert_eq!(transform, "translateY(-43.333333333333336%)");
}

#[test]
fn a_wheel_stays_on_its_digit() {
    let mut wheel = DigitWheel::new(4);

    let movement = wheel.roll(4, NumberTrend::Up, false);

    assert_eq!(movement, WheelMove::Stay);
}

#[test]
fn a_wheel_rolls_up_past_nine() {
    let mut wheel = DigitWheel::new(9);

    let movement = wheel.roll(0, NumberTrend::Up, false);

    assert_eq!(movement, WheelMove::Slide { cell: 20 });
}

#[test]
fn a_wheel_rolls_down_past_zero() {
    let mut wheel = DigitWheel::new(0);

    let movement = wheel.roll(9, NumberTrend::Down, false);

    assert_eq!(movement, WheelMove::Slide { cell: 9 });
}

#[test]
fn a_wheel_takes_the_digits_the_trend_goes_through() {
    let mut rising = DigitWheel::new(2);
    let mut falling = DigitWheel::new(2);

    let rise = rising.roll(7, NumberTrend::Up, false);
    let fall = falling.roll(7, NumberTrend::Down, false);

    assert_eq!(rise, WheelMove::Slide { cell: 17 });
    assert_eq!(fall, WheelMove::Slide { cell: 7 });
}

#[test]
fn a_settled_wheel_jumps_back_to_its_middle_copy() {
    let mut wheel = DigitWheel::new(9);
    wheel.roll(0, NumberTrend::Up, false);

    let jump = wheel.settle();
    let second_jump = wheel.settle();

    assert_eq!(jump, Some(10));
    assert_eq!(second_jump, None);
}

#[test]
fn a_wheel_on_its_middle_copy_does_not_jump() {
    let mut wheel = DigitWheel::new(1);
    wheel.roll(4, NumberTrend::Up, false);

    let jump = wheel.settle();

    assert_eq!(jump, None);
}

#[test]
fn a_roll_that_would_leave_the_strip_wraps_first() {
    let mut wheel = DigitWheel::new(9);
    wheel.roll(0, NumberTrend::Up, false);
    wheel.roll(9, NumberTrend::Up, false);

    let movement = wheel.roll(5, NumberTrend::Up, false);

    assert_eq!(
        movement,
        WheelMove::Wrap {
            shift: -20,
            cell: 15,
        }
    );
}

#[test]
fn a_falling_roll_that_would_leave_the_strip_wraps_first() {
    let mut wheel = DigitWheel::new(0);
    let first = wheel.roll(1, NumberTrend::Down, false);

    let second = wheel.roll(2, NumberTrend::Down, false);

    assert_eq!(first, WheelMove::Slide { cell: 1 });
    assert_eq!(
        second,
        WheelMove::Wrap {
            shift: 20,
            cell: 12
        }
    );
}

#[test]
fn reduced_motion_places_the_strip_on_its_digit() {
    let mut wheel = DigitWheel::new(9);

    let movement = wheel.roll(0, NumberTrend::Up, true);
    let jump = wheel.settle();

    assert_eq!(movement, WheelMove::Place { cell: 10 });
    assert_eq!(jump, None);
}

#[test]
fn a_strip_writes_three_wheels_of_digits() {
    let text = strip_text();
    let lines: Vec<&str> = text.split('\n').collect();

    let cell_count = usize::try_from(CELL_COUNT).unwrap();
    assert_eq!(lines.len(), cell_count);
    assert_eq!(lines[0], "0");
    assert_eq!(lines[19], "9");
    assert_eq!(lines[29], "9");
}

#[test]
fn a_cell_is_written_as_javascript_writes_it() {
    assert_eq!(translate_of_cell(0.0), "translateY(-0%)");
    assert_eq!(translate_of_cell(20.0), "translateY(-66.66666666666667%)");
    assert_eq!(translate_of_cell(11.5), "translateY(-38.333333333333336%)");
}

#[test]
fn a_cell_off_the_strip_wraps_by_whole_wheels() {
    assert_eq!(wrap_into_strip(-3.5), 6.5);
    assert_eq!(wrap_into_strip(35.0), 25.0);
    assert_eq!(wrap_into_strip(12.0), 12.0);
}
