//! Drag with momentum as motion 14.9.1 moves an element: the pull past its
//! bounds, the pointer's speed and the release. The expected values are the
//! ones motion-dom's `applyConstraints`, `calcViewportConstraints`,
//! `getVelocity`, `getPanInfo` and `inertia` give in Node 24.12.0. Each
//! release is played as motion's `JSAnimation` plays it: measured in 50 ms
//! steps, then sampled once every sixtieth of a second, rounded to the
//! millisecond.

use ndekoui_core::motion::{
    AxisBounds, AxisElastic, BoxSides, DragAxis, DragBounds, DragDirection, DragElastic,
    DragRelease, InertiaOptions, PageBox, PanHistory, PanSample, Point, RELEASE_FRAME, Release,
    constrain, is_drag, release_path,
};

/// How far a value may stray from motion's: the last digits of an
/// exponential can differ from one engine to another.
const TOLERANCE: f64 = 1e-9;

const MOMENTUM_ELASTIC: DragRelease = DragRelease {
    has_momentum: true,
    snaps_to_origin: false,
    is_elastic: true,
};

const MOMENTUM_RIGID: DragRelease = DragRelease {
    has_momentum: true,
    snaps_to_origin: false,
    is_elastic: false,
};

const SNAP_WITHOUT_MOMENTUM: DragRelease = DragRelease {
    has_momentum: false,
    snaps_to_origin: true,
    is_elastic: true,
};

const WIDE_BOUNDS: AxisBounds = AxisBounds {
    min: Some(-200.0),
    max: Some(200.0),
};

const LIST_BOUNDS: AxisBounds = AxisBounds {
    min: Some(-100.0),
    max: Some(100.0),
};

const SWIPE_BOUNDS: AxisBounds = AxisBounds {
    min: Some(0.0),
    max: Some(40.0),
};

fn assert_close(actual: f64, expected: f64) {
    let gap = (actual - expected).abs();
    let scale = expected.abs().max(1.0);
    let allowed = TOLERANCE * scale;
    assert!(gap <= allowed, "{actual} is not {expected}");
}

/// Checks the release at each frame given.
fn assert_path(path: &[f64], expected: &[(usize, f64)]) {
    for (frame, value) in expected {
        assert_close(path[*frame], *value);
    }
}

fn sample(x: f64, y: f64, time: f64) -> PanSample {
    let point = Point { x, y };
    PanSample { point, time }
}

fn history_of(samples: &[PanSample]) -> PanHistory {
    let mut history = PanHistory::new(samples[0]);
    for sample in &samples[1..] {
        history.push(*sample);
    }
    history
}

fn assert_velocity(samples: &[PanSample], x: f64, y: f64) {
    let history = history_of(samples);
    let velocity = history.velocity();
    assert_close(velocity.x, x);
    assert_close(velocity.y, y);
}

fn elastic(share: f64) -> AxisElastic {
    let elastic = DragElastic::Uniform(share);
    elastic.along(DragAxis::X)
}

#[test]
fn a_pull_past_a_bound_follows_by_its_elastic_share() {
    assert_eq!(constrain(40.0, LIST_BOUNDS, elastic(0.35)), 40.0);
    assert_close(constrain(160.0, LIST_BOUNDS, elastic(0.35)), 121.0);
    assert_close(constrain(-130.0, LIST_BOUNDS, elastic(0.18)), -105.4);
    assert_close(constrain(-90.0, AxisBounds::ORIGIN, elastic(0.18)), -16.2);
    assert_close(constrain(120.0, AxisBounds::ORIGIN, elastic(0.8)), 96.0);
    assert_eq!(
        constrain(
            -500.0,
            AxisBounds {
                min: None,
                max: Some(40.0)
            },
            elastic(0.35)
        ),
        -500.0
    );
}

#[test]
fn a_drag_without_elasticity_stops_at_its_bounds() {
    let off = DragElastic::Off;
    let zero = DragElastic::Uniform(0.0);

    let stopped = constrain(120.0, AxisBounds::ORIGIN, off.along(DragAxis::X));
    let stopped_at_zero = constrain(120.0, AxisBounds::ORIGIN, zero.along(DragAxis::X));

    assert_eq!(stopped, 0.0);
    assert_eq!(stopped_at_zero, 0.0);
    assert!(!off.is_on());
    assert!(!zero.is_on());
    assert!(DragElastic::default().is_on());
}

#[test]
fn elastic_sides_give_each_side_its_share() {
    let sides = BoxSides {
        top: Some(0.5),
        bottom: Some(0.2),
        ..BoxSides::default()
    };
    let elastic = DragElastic::Sides(sides);

    let vertical = elastic.along(DragAxis::Y);
    let horizontal = elastic.along(DragAxis::X);

    assert_close(constrain(-50.0, SWIPE_BOUNDS, vertical), -25.0);
    assert_close(constrain(90.0, SWIPE_BOUNDS, vertical), 50.0);
    assert_eq!(constrain(-50.0, SWIPE_BOUNDS, horizontal), 0.0);
    assert!(elastic.is_on());
}

#[test]
fn sides_bound_the_drag_from_where_the_element_rests() {
    let sides = BoxSides {
        left: Some(0.0),
        right: Some(0.0),
        ..BoxSides::default()
    };

    let bounds = DragBounds::from_sides(sides);

    assert_eq!(bounds.x, AxisBounds::ORIGIN);
    assert_eq!(bounds.y, AxisBounds::OPEN);
}

#[test]
fn a_row_stays_inside_its_list() {
    let row = PageBox {
        left: 20.0,
        top: 140.0,
        width: 300.0,
        height: 48.0,
    };
    let list = PageBox {
        left: 20.0,
        top: 100.0,
        width: 300.0,
        height: 240.0,
    };

    let bounds = DragBounds::inside(&row, &list);

    assert_eq!(bounds.x, AxisBounds::ORIGIN);
    let expected_y = AxisBounds {
        min: Some(-40.0),
        max: Some(152.0),
    };
    assert_eq!(bounds.along(DragAxis::Y), expected_y);
}

#[test]
fn an_element_wider_than_its_box_moves_until_their_edges_meet() {
    let element = PageBox {
        left: 0.0,
        top: 0.0,
        width: 400.0,
        height: 50.0,
    };
    let container = PageBox {
        left: 50.0,
        top: 0.0,
        width: 200.0,
        height: 100.0,
    };

    let bounds = DragBounds::inside(&element, &container);

    let expected_x = AxisBounds {
        min: Some(-150.0),
        max: Some(50.0),
    };
    let expected_y = AxisBounds {
        min: Some(0.0),
        max: Some(50.0),
    };
    assert_eq!(bounds.x, expected_x);
    assert_eq!(bounds.y, expected_y);
}

#[test]
fn the_speed_is_measured_over_the_last_tenth_of_a_second() {
    let steady = [
        sample(100.0, 50.0, 1000.0),
        sample(103.0, 50.0, 1016.0),
        sample(110.0, 51.0, 1033.0),
        sample(120.0, 52.0, 1050.0),
        sample(132.0, 52.0, 1066.0),
        sample(146.0, 53.0, 1083.0),
        sample(160.0, 53.0, 1100.0),
        sample(175.0, 54.0, 1116.0),
    ];
    let two = [sample(0.0, 0.0, 0.0), sample(12.0, -6.0, 40.0)];
    let slow_tail = [
        sample(0.0, 0.0, 0.0),
        sample(80.0, 0.0, 50.0),
        sample(90.0, 0.0, 130.0),
        sample(92.0, 0.0, 170.0),
    ];

    assert_velocity(&steady, 646.551724137931, 34.48275862068965);
    assert_velocity(&two, 300.0, -150.0);
    assert_velocity(&slow_tail, 100.0, 0.0);
}

#[test]
fn a_press_held_before_the_drag_leaves_the_speed_alone() {
    let long_pause = [
        sample(0.0, 0.0, 0.0),
        sample(5.0, 0.0, 400.0),
        sample(9.0, 0.0, 420.0),
        sample(15.0, 0.0, 440.0),
    ];
    let stale_press = [
        sample(0.0, 0.0, 0.0),
        sample(40.0, 0.0, 250.0),
        sample(42.0, 0.0, 260.0),
    ];

    assert_velocity(&long_pause, 250.0, 0.0);
    assert_velocity(&stale_press, 200.0, 0.0);
}

#[test]
fn a_pointer_without_a_path_has_no_speed() {
    let one = [sample(0.0, 0.0, 0.0)];
    let same_time = [sample(0.0, 0.0, 10.0), sample(5.0, 5.0, 10.0)];

    assert_velocity(&one, 0.0, 0.0);
    assert_velocity(&same_time, 0.0, 0.0);
}

#[test]
fn the_drag_reports_the_pointer_against_its_path() {
    let steady = [
        sample(100.0, 50.0, 1000.0),
        sample(103.0, 50.0, 1016.0),
        sample(110.0, 51.0, 1033.0),
        sample(120.0, 52.0, 1050.0),
        sample(132.0, 52.0, 1066.0),
        sample(146.0, 53.0, 1083.0),
        sample(160.0, 53.0, 1100.0),
        sample(175.0, 54.0, 1116.0),
    ];
    let history = history_of(&steady);
    let pointer = Point { x: 181.0, y: 54.0 };

    let info = history.info(pointer);

    assert_eq!(info.point, pointer);
    assert_eq!(info.delta, Point { x: 6.0, y: 0.0 });
    assert_eq!(info.offset, Point { x: 81.0, y: 4.0 });
    assert_close(info.velocity.x, 646.551724137931);
    assert_close(info.velocity.y, 34.48275862068965);
}

#[test]
fn a_scrolled_box_moves_where_the_drag_started() {
    let press = sample(100.0, 50.0, 0.0);
    let mut history = PanHistory::new(press);
    let scrolled = Point { x: 0.0, y: -30.0 };

    history.move_press(scrolled);
    let info = history.info(Point { x: 100.0, y: 50.0 });

    assert_eq!(info.offset, Point { x: 0.0, y: 30.0 });
}

#[test]
fn a_press_becomes_a_drag_after_three_pixels() {
    let still = Point { x: 2.0, y: 2.0 };
    let moved = Point { x: 3.0, y: 0.0 };
    let diagonal = Point { x: -2.2, y: 2.1 };

    assert!(!is_drag(still));
    assert!(is_drag(moved));
    assert!(is_drag(diagonal));
}

#[test]
fn a_drag_direction_keeps_the_page_scrolling_across_it() {
    assert!(DragDirection::X.moves(DragAxis::X));
    assert!(!DragDirection::X.moves(DragAxis::Y));
    assert!(DragDirection::Both.moves(DragAxis::Y));
    assert_eq!(DragDirection::X.touch_action(), "pan-y");
    assert_eq!(DragDirection::Y.touch_action(), "pan-x");
    assert_eq!(DragDirection::Both.touch_action(), "none");
}

#[test]
fn a_swipe_released_past_its_bound_springs_back_with_its_speed() {
    let options = InertiaOptions::released(500.0, AxisBounds::ORIGIN, MOMENTUM_ELASTIC);

    let path = release_path(30.0, &options, RELEASE_FRAME);
    let release = Release::new(30.0, &options);

    let expected = [
        (0, 30.0),
        (1, 35.819122692013096),
        (2, 37.2645726975344),
        (5, 32.391500908618475),
        (10, 20.620339887026933),
        (20, 7.829417562838572),
        (40, 1.1067174485064146),
        (41, 1.0077020608992646),
        (42, 0.0),
    ];
    assert_eq!(path.len(), 43);
    assert_path(&path, &expected);
    assert_eq!(release.duration(), 700.0);
}

#[test]
fn a_snap_without_momentum_leaves_the_speed_behind() {
    let options = InertiaOptions::released(300.0, AxisBounds::OPEN, SNAP_WITHOUT_MOMENTUM);

    let path = release_path(-40.0, &options, RELEASE_FRAME);
    let release = Release::new(-40.0, &options);

    let expected = [
        (0, -40.0),
        (1, -39.0711878917026),
        (2, -37.11222477695684),
        (5, -29.20573059820367),
        (10, -18.125450353917966),
        (20, -6.8649111206224065),
        (40, 0.0),
        (41, 0.0),
        (42, 0.0),
    ];
    assert_eq!(path.len(), 43);
    assert_path(&path, &expected);
    assert_eq!(release.duration(), 700.0);
}

#[test]
fn a_glide_that_reaches_a_bound_springs_back_to_it() {
    let options = InertiaOptions::released(1200.0, WIDE_BOUNDS, MOMENTUM_ELASTIC);

    let path = release_path(0.0, &options, RELEASE_FRAME);
    let release = Release::new(0.0, &options);

    let expected = [
        (0, 0.0),
        (1, 21.515239456389168),
        (2, 41.32420082587521),
        (5, 100.57237289310251),
        (10, 191.63366524792002),
        (20, 229.16427895932688),
        (40, 204.18228242666052),
        (56, 200.0),
        (57, 200.0),
    ];
    assert_eq!(path.len(), 58);
    assert_path(&path, &expected);
    assert_eq!(release.duration(), 950.0);
}

#[test]
fn a_glide_inside_its_bounds_slows_down_to_its_end() {
    let options = InertiaOptions::released(200.0, WIDE_BOUNDS, MOMENTUM_ELASTIC);

    let path = release_path(0.0, &options, RELEASE_FRAME);
    let release = Release::new(0.0, &options);

    let expected = [
        (0, 0.0),
        (1, 3.585873242731509),
        (2, 6.887366804312535),
        (5, 16.76206214885042),
        (10, 31.93894420798668),
        (20, 57.36553266762883),
        (40, 94.25126167499248),
        (80, 132.94584813915492),
        (160, 155.4315507476336),
        (230, 160.0),
        (231, 160.0),
    ];
    assert_eq!(path.len(), 232);
    assert_path(&path, &expected);
    assert_eq!(release.duration(), 3850.0);
}

#[test]
fn a_glide_without_bounds_goes_as_far_as_its_speed() {
    let options = InertiaOptions::released(-800.0, AxisBounds::OPEN, MOMENTUM_ELASTIC);

    let path = release_path(10.0, &options, RELEASE_FRAME);
    let release = Release::new(10.0, &options);

    let expected = [
        (0, 10.0),
        (1, -4.343492970926036),
        (2, -17.54946721725014),
        (5, -57.048248595401674),
        (10, -117.75577683194672),
        (20, -219.4621306705153),
        (40, -367.0050466999699),
        (80, -521.7833925566197),
        (160, -611.7262029905344),
        (290, -628.9823783627955),
        (291, -630.0),
    ];
    assert_eq!(path.len(), 292);
    assert_path(&path, &expected);
    assert_eq!(release.duration(), 4850.0);
}

#[test]
fn a_rigid_drag_lands_on_its_bound_at_once() {
    let options = InertiaOptions::released(0.0, AxisBounds::ORIGIN, MOMENTUM_RIGID);

    let path = release_path(30.0, &options, RELEASE_FRAME);
    let release = Release::new(30.0, &options);

    let expected = [(0, 30.0), (1, 0.0), (2, 0.0), (3, 0.0)];
    assert_eq!(path.len(), 4);
    assert_path(&path, &expected);
    assert_eq!(release.duration(), 50.0);
}
