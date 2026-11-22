use ndekoui_core::slider::{
    CollisionInput, ControlGeometry, KeyPress, SliderKey, SliderRange, ThumbCollision,
    decimal_precision, default_value_text, indicator_style, keeps_min_distance, key_value,
    pointer_value, pressed_thumb, pushed_values, resolve_thumb_collision, round_value_to_step,
    shown_values, slider_value, thumb_style, thumb_z_index,
};

fn hours() -> SliderRange {
    SliderRange {
        max: 40.0,
        ..SliderRange::default()
    }
}

fn press(key: SliderKey) -> KeyPress {
    KeyPress {
        key,
        shift: false,
        rtl: false,
    }
}

#[test]
fn decimals_follow_the_written_number() {
    assert_eq!(decimal_precision(0.0), 0);
    assert_eq!(decimal_precision(1.0), 0);
    assert_eq!(decimal_precision(0.25), 2);
    assert_eq!(decimal_precision(0.00000001), 8);
    assert_eq!(decimal_precision(12.5), 1);
}

#[test]
fn rounding_lands_on_the_step_from_min() {
    assert_eq!(round_value_to_step(42.4, 1.0, 0.0), 42.0);
    assert_eq!(round_value_to_step(0.3, 0.1, 0.0), 0.3);
    assert_eq!(round_value_to_step(7.0, 5.0, 2.0), 7.0);
    assert_eq!(round_value_to_step(8.0, 5.0, 2.0), 7.0);
}

#[test]
fn shown_values_are_clamped_and_sorted() {
    let range = hours();
    assert_eq!(shown_values(&[50.0, -2.0], &range), vec![0.0, 40.0]);
    assert_eq!(shown_values(&[24.0, 8.0], &range), vec![8.0, 24.0]);
}

#[test]
fn a_thumb_stays_between_its_neighbours() {
    let range = hours();
    assert_eq!(
        slider_value(30.0, 0, &[8.0, 24.0], &range),
        vec![24.0, 24.0]
    );
    assert_eq!(slider_value(60.0, 0, &[8.0], &range), vec![40.0]);
}

#[test]
fn thumbs_keep_the_minimum_distance() {
    let range = SliderRange {
        min_steps_between_values: 2.0,
        ..SliderRange::default()
    };
    assert!(keeps_min_distance(&[10.0, 12.0], &range));
    assert!(!keeps_min_distance(&[10.0, 11.0], &range));
    assert!(keeps_min_distance(&[10.0], &range));
}

#[test]
fn arrows_move_by_the_step_and_shift_by_the_large_step() {
    let range = SliderRange::default();
    let values = [40.0];
    assert_eq!(
        key_value(press(SliderKey::ArrowRight), 0, &values, &range),
        41.0
    );
    assert_eq!(
        key_value(press(SliderKey::ArrowDown), 0, &values, &range),
        39.0
    );
    let shifted = KeyPress {
        shift: true,
        ..press(SliderKey::ArrowUp)
    };
    assert_eq!(key_value(shifted, 0, &values, &range), 50.0);
    assert_eq!(
        key_value(press(SliderKey::PageDown), 0, &values, &range),
        30.0
    );
}

#[test]
fn right_to_left_turns_the_horizontal_arrows() {
    let range = SliderRange::default();
    let rtl = KeyPress {
        rtl: true,
        ..press(SliderKey::ArrowRight)
    };
    assert_eq!(key_value(rtl, 0, &[40.0], &range), 39.0);
}

#[test]
fn keys_stop_at_the_bounds() {
    let range = SliderRange::default();
    assert_eq!(
        key_value(press(SliderKey::ArrowUp), 0, &[100.0], &range),
        100.0
    );
    assert_eq!(
        key_value(press(SliderKey::PageDown), 0, &[4.0], &range),
        0.0
    );
}

#[test]
fn home_and_end_stop_at_a_neighbour_in_a_range() {
    let range = hours();
    let values = [8.0, 24.0];
    assert_eq!(key_value(press(SliderKey::End), 0, &values, &range), 24.0);
    assert_eq!(key_value(press(SliderKey::Home), 1, &values, &range), 8.0);
    assert_eq!(key_value(press(SliderKey::Home), 0, &values, &range), 0.0);
    assert_eq!(key_value(press(SliderKey::End), 0, &[8.0], &range), 40.0);
}

#[test]
fn only_page_keys_leave_the_composite_keys() {
    assert!(SliderKey::ArrowUp.is_composite());
    assert!(SliderKey::Home.is_composite());
    assert!(!SliderKey::PageUp.is_composite());
    assert_eq!(SliderKey::from_key("Enter"), None);
}

fn control() -> ControlGeometry {
    ControlGeometry {
        left: 100.0,
        right: 420.0,
        bottom: 220.0,
        width: 320.0,
        height: 20.0,
        ..ControlGeometry::default()
    }
}

#[test]
fn the_pointer_value_follows_the_control() {
    let range = SliderRange::default();
    assert_eq!(pointer_value(&control(), 260.0, 210.0, 0.0, &range), 50.0);
    assert_eq!(pointer_value(&control(), 50.0, 210.0, 0.0, &range), 0.0);
    assert_eq!(pointer_value(&control(), 999.0, 210.0, 0.0, &range), 100.0);
    assert_eq!(pointer_value(&control(), 268.0, 210.0, 8.0, &range), 50.0);
}

#[test]
fn right_to_left_reads_the_pointer_from_the_right() {
    let range = SliderRange::default();
    let geometry = ControlGeometry {
        rtl: true,
        ..control()
    };
    assert_eq!(pointer_value(&geometry, 132.0, 210.0, 0.0, &range), 90.0);
}

#[test]
fn a_press_moves_the_closest_thumb() {
    let values = [8.0, 24.0];
    assert_eq!(
        pressed_thumb(None, &values, 40.0, &[Some(30.0), Some(10.0)]),
        Some(1)
    );
    assert_eq!(
        pressed_thumb(None, &values, 40.0, &[Some(10.0), Some(10.0)]),
        Some(1)
    );
    assert_eq!(
        pressed_thumb(None, &values, 40.0, &[Some(10.0), None]),
        Some(0)
    );
    assert_eq!(
        pressed_thumb(Some(0), &values, 40.0, &[None, None]),
        Some(0)
    );
}

#[test]
fn a_press_on_stacked_thumbs_at_the_max_takes_the_first() {
    let values = [40.0, 40.0];
    assert_eq!(
        pressed_thumb(Some(1), &values, 40.0, &[None, None]),
        Some(0)
    );
}

#[test]
fn a_dragged_thumb_pushes_its_neighbour() {
    let range = hours();
    let pushed = pushed_values(&[8.0, 24.0], 0, 30.0, &range, None);
    assert_eq!(pushed, vec![30.0, 30.0]);
}

#[test]
fn a_pushed_thumb_comes_back_towards_where_it_started() {
    let range = hours();
    let initial = [8.0, 24.0];
    let pushed = pushed_values(&[30.0, 30.0], 0, 20.0, &range, Some(&initial));
    assert_eq!(pushed, vec![20.0, 24.0]);
}

#[test]
fn swap_hands_the_drag_to_the_passed_thumb() {
    let range = hours();
    let values = [8.0, 24.0];
    let input = CollisionInput {
        values: &values,
        current: None,
        initial: None,
        pressed_index: 0,
        next_value: 30.0,
    };
    let outcome = resolve_thumb_collision(ThumbCollision::Swap, input, &range);
    assert_eq!(outcome.values, vec![24.0, 30.0]);
    assert_eq!(outcome.thumb_index, 1);
    assert!(outcome.did_swap);
}

#[test]
fn none_stops_the_thumb_at_its_neighbour() {
    let range = hours();
    let values = [8.0, 24.0];
    let input = CollisionInput {
        values: &values,
        current: None,
        initial: None,
        pressed_index: 0,
        next_value: 30.0,
    };
    let outcome = resolve_thumb_collision(ThumbCollision::None, input, &range);
    assert_eq!(outcome.values, vec![24.0, 24.0]);
    assert!(!outcome.did_swap);
}

#[test]
fn a_pair_of_thumbs_names_its_ends() {
    assert_eq!(
        default_value_text(&[8.0, 24.0], 0).as_deref(),
        Some("8 start range")
    );
    assert_eq!(
        default_value_text(&[8.0, 1200.0], 1).as_deref(),
        Some("1,200 end range")
    );
    assert_eq!(default_value_text(&[40.0], 0), None);
}

#[test]
fn styles_read_as_base_ui_writes_them() {
    assert_eq!(
        thumb_style(40.0, false, false, None),
        "position:absolute;inset-inline-start:40%;top:50%;translate:-50% -50%"
    );
    assert_eq!(
        thumb_style(20.0, false, false, Some(2)),
        "position:absolute;inset-inline-start:20%;top:50%;translate:-50% -50%;z-index:2"
    );
    assert_eq!(
        indicator_style(40.0, 0.0, false, false),
        "position:relative;height:inherit;inset-inline-start:0;width:40%"
    );
    assert_eq!(
        indicator_style(20.0, 60.0, true, false),
        "position:relative;height:inherit;inset-inline-start:20%;width:40%"
    );
}

#[test]
fn the_active_thumb_draws_on_top() {
    assert_eq!(thumb_z_index(true, 0, Some(0), None), Some(2));
    assert_eq!(thumb_z_index(true, 1, None, Some(1)), Some(1));
    assert_eq!(thumb_z_index(false, 0, Some(0), None), Some(1));
    assert_eq!(thumb_z_index(false, 0, None, Some(0)), None);
}
