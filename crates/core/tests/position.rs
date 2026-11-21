//! Anchored positioning checked against floating-ui 1.8.0 running Base UI
//! 1.9.0's chain on the same measures: each style is the one Base UI's
//! positioner and arrow write for them.

use ndekoui_core::position::{
    Align, AlignAvoidance, ArrowMeasures, CollisionAvoidance, DROPDOWN_COLLISION_AVOIDANCE,
    FallbackAxisSide, Frame, Measures, PhysicalSide, Placement, Position, PositionRun,
    PositionerOptions, Rect, RunStep, Side, SideAvoidance, Sides, Size, place,
};

/// Base UI's tooltip arrow: a 12 by 6 SVG.
const ARROW: ArrowMeasures = ArrowMeasures {
    size: Size {
        width: 12.0,
        height: 6.0,
    },
    client: Size {
        width: 12.0,
        height: 6.0,
    },
    drawn: Size {
        width: 12.0,
        height: 6.0,
    },
};

fn rect(x: f64, y: f64, width: f64, height: f64) -> Rect {
    Rect {
        x,
        y,
        width,
        height,
    }
}

fn size(width: f64, height: f64) -> Size {
    Size { width, height }
}

/// A 1440 by 900 window with the positioner in a portal: the room and the
/// offset parent are the viewport.
fn viewport() -> Measures {
    let window = rect(0.0, 0.0, 1440.0, 900.0);
    Measures {
        boundary: window,
        anchor_boundary: window,
        container: size(1440.0, 900.0),
        ..Measures::default()
    }
}

/// Places a positioner whose width is capped by `--available-width`, as
/// `max-w-(--available-width)` caps it, measuring it again after each
/// change of the variables. Gives how many times the run asked.
fn place_capped(options: PositionerOptions, measures: Measures) -> (Position, usize) {
    let natural = measures.positioner;
    let mut run = PositionRun::new(options, measures);
    let mut applies = 0;
    loop {
        let step = run.step();
        let vars = match step {
            RunStep::Apply(vars) => vars,
            RunStep::Done(position) => return (position, applies),
        };
        applies += 1;
        let room = vars.available_width.max(0.0);
        let width = natural.width.min(room);
        let positioner = size(width, natural.height);
        let client = size(width.round(), natural.height.round());
        let remeasured = Measures {
            positioner,
            positioner_client: client,
            ..measures
        };
        run.resume(remeasured);
    }
}

#[test]
fn tooltip_above_its_trigger() {
    let options = PositionerOptions {
        side: Side::Top,
        side_offset: 8.0,
        ..PositionerOptions::default()
    };
    let measures = Measures {
        anchor: rect(667.703125, 434.0, 32.0, 32.0),
        positioner: size(69.40625, 24.0),
        positioner_client: size(69.0, 24.0),
        arrow: Some(ARROW),
        ..viewport()
    };
    let position = place(options, measures);
    let expected = Placement {
        side: PhysicalSide::Top,
        align: Align::Center,
    };
    assert_eq!(position.placement, expected);
    assert_eq!(position.side, Side::Top);
    assert_eq!(
        position.positioner_style(),
        "position: absolute; left: 0px; top: 0px; transform: translate(649px, 402px); --available-width: 1430px; --available-height: 421px; --anchor-width: 32px; --anchor-height: 32px; --transform-origin: 34.5px calc(100% + 8px);"
    );
    assert_eq!(position.arrow.style(), "position: absolute; left: 28.5px;");
    assert!(!position.arrow.is_uncentered());
    assert!(!position.anchor_hidden);
}

#[test]
fn tooltip_flips_below_near_the_top() {
    let options = PositionerOptions {
        side: Side::Top,
        side_offset: 8.0,
        ..PositionerOptions::default()
    };
    let measures = Measures {
        anchor: rect(667.703125, 10.0, 32.0, 32.0),
        positioner: size(69.40625, 24.0),
        positioner_client: size(69.0, 24.0),
        arrow: Some(ARROW),
        ..viewport()
    };
    let position = place(options, measures);
    let expected = Placement {
        side: PhysicalSide::Bottom,
        align: Align::Center,
    };
    assert_eq!(position.placement, expected);
    assert_eq!(position.side, Side::Bottom);
    assert_eq!(
        position.positioner_style(),
        "position: absolute; left: 0px; top: 0px; transform: translate(649px, 50px); --available-width: 1430px; --available-height: 845px; --anchor-width: 32px; --anchor-height: 32px; --transform-origin: 34.5px -8px;"
    );
    assert_eq!(position.arrow.style(), "position: absolute; left: 28.5px;");
    assert!(!position.arrow.is_uncentered());
    assert!(!position.anchor_hidden);
}

#[test]
fn popover_slides_back_from_the_right_edge() {
    let options = PositionerOptions {
        side_offset: 6.0,
        ..PositionerOptions::default()
    };
    let measures = Measures {
        anchor: rect(1380.0, 300.0, 50.0, 32.0),
        positioner: size(288.0, 150.0),
        positioner_client: size(288.0, 150.0),
        ..viewport()
    };
    let position = place(options, measures);
    let expected = Placement {
        side: PhysicalSide::Bottom,
        align: Align::Center,
    };
    assert_eq!(position.placement, expected);
    assert_eq!(position.side, Side::Bottom);
    assert_eq!(
        position.positioner_style(),
        "position: absolute; left: 0px; top: 0px; transform: translate(1147px, 338px); --available-width: 1430px; --available-height: 557px; --anchor-width: 50px; --anchor-height: 32px; --transform-origin: 258px -6px;"
    );
    assert_eq!(position.arrow.style(), "position: absolute; left: 258px;");
    assert!(!position.arrow.is_uncentered());
    assert!(!position.anchor_hidden);
}

#[test]
fn start_alignment_mirrors_in_right_to_left_text() {
    let options = PositionerOptions {
        side_offset: 6.0,
        align: Align::Start,
        ..PositionerOptions::default()
    };
    let measures = Measures {
        anchor: rect(600.0, 300.0, 100.0, 32.0),
        positioner: size(288.0, 150.0),
        positioner_client: size(288.0, 150.0),
        rtl: true,
        ..viewport()
    };
    let position = place(options, measures);
    let expected = Placement {
        side: PhysicalSide::Bottom,
        align: Align::Start,
    };
    assert_eq!(position.placement, expected);
    assert_eq!(position.side, Side::Bottom);
    assert_eq!(
        position.positioner_style(),
        "position: absolute; left: 0px; top: 0px; transform: translate(412px, 338px); --available-width: 1430px; --available-height: 557px; --anchor-width: 100px; --anchor-height: 32px; --transform-origin: 100% -6px;"
    );
    assert_eq!(position.arrow.style(), "position: absolute; left: 238px;");
    assert!(!position.arrow.is_uncentered());
    assert!(!position.anchor_hidden);
}

#[test]
fn arrow_moves_the_popup_onto_a_small_anchor() {
    let options = PositionerOptions {
        side_offset: 6.0,
        align: Align::Start,
        ..PositionerOptions::default()
    };
    let measures = Measures {
        anchor: rect(2.0, 300.0, 8.0, 16.0),
        positioner: size(256.0, 120.0),
        positioner_client: size(256.0, 120.0),
        arrow: Some(ARROW),
        ..viewport()
    };
    let position = place(options, measures);
    let expected = Placement {
        side: PhysicalSide::Bottom,
        align: Align::Start,
    };
    assert_eq!(position.placement, expected);
    assert_eq!(position.side, Side::Bottom);
    assert_eq!(
        position.positioner_style(),
        "position: absolute; left: 0px; top: 0px; transform: translate(-1px, 322px); --available-width: 1430px; --available-height: 573px; --anchor-width: 8px; --anchor-height: 16px; --transform-origin: 11px -6px;"
    );
    assert_eq!(position.arrow.style(), "position: absolute; left: 5px;");
    assert!(position.arrow.is_uncentered());
    assert!(!position.anchor_hidden);
}

#[test]
fn inline_end_flips_to_inline_start() {
    let options = PositionerOptions {
        side: Side::InlineEnd,
        side_offset: 8.0,
        ..PositionerOptions::default()
    };
    let measures = Measures {
        anchor: rect(1400.0, 400.0, 30.0, 30.0),
        positioner: size(200.0, 100.0),
        positioner_client: size(200.0, 100.0),
        ..viewport()
    };
    let position = place(options, measures);
    let expected = Placement {
        side: PhysicalSide::Left,
        align: Align::Center,
    };
    assert_eq!(position.placement, expected);
    assert_eq!(position.side, Side::InlineStart);
    assert_eq!(
        position.positioner_style(),
        "position: absolute; left: 0px; top: 0px; transform: translate(1192px, 365px); --available-width: 1387px; --available-height: 890px; --anchor-width: 30px; --anchor-height: 30px; --transform-origin: calc(100% + 8px) 50px;"
    );
    assert_eq!(position.arrow.style(), "position: absolute; top: 50px;");
    assert!(!position.arrow.is_uncentered());
    assert!(!position.anchor_hidden);
}

#[test]
fn goes_across_when_neither_side_fits() {
    let options = PositionerOptions {
        side: Side::Top,
        side_offset: 8.0,
        ..PositionerOptions::default()
    };
    let measures = Measures {
        anchor: rect(700.0, 140.0, 40.0, 20.0),
        positioner: size(200.0, 200.0),
        positioner_client: size(200.0, 200.0),
        boundary: rect(0.0, 0.0, 1440.0, 300.0),
        anchor_boundary: rect(0.0, 0.0, 1440.0, 300.0),
        container: size(1440.0, 300.0),
        ..viewport()
    };
    let position = place(options, measures);
    let expected = Placement {
        side: PhysicalSide::Right,
        align: Align::Center,
    };
    assert_eq!(position.placement, expected);
    assert_eq!(position.side, Side::Right);
    assert_eq!(
        position.positioner_style(),
        "position: absolute; left: 0px; top: 0px; transform: translate(748px, 50px); --available-width: 687px; --available-height: 290px; --anchor-width: 40px; --anchor-height: 20px; --transform-origin: -8px 100px;"
    );
    assert_eq!(position.arrow.style(), "position: absolute; top: 100px;");
    assert!(!position.arrow.is_uncentered());
    assert!(!position.anchor_hidden);
}

#[test]
fn dropdown_stays_on_its_axis() {
    let options = PositionerOptions {
        side: Side::Top,
        side_offset: 8.0,
        collision_avoidance: DROPDOWN_COLLISION_AVOIDANCE,
        ..PositionerOptions::default()
    };
    let measures = Measures {
        anchor: rect(700.0, 140.0, 40.0, 20.0),
        positioner: size(200.0, 200.0),
        positioner_client: size(200.0, 200.0),
        boundary: rect(0.0, 0.0, 1440.0, 300.0),
        anchor_boundary: rect(0.0, 0.0, 1440.0, 300.0),
        container: size(1440.0, 300.0),
        ..viewport()
    };
    let position = place(options, measures);
    let expected = Placement {
        side: PhysicalSide::Top,
        align: Align::Center,
    };
    assert_eq!(position.placement, expected);
    assert_eq!(position.side, Side::Top);
    assert_eq!(
        position.positioner_style(),
        "position: absolute; left: 0px; top: 0px; transform: translate(620px, -68px); --available-width: 1430px; --available-height: 127px; --anchor-width: 40px; --anchor-height: 20px; --transform-origin: 100px calc(100% + 8px);"
    );
    assert_eq!(position.arrow.style(), "position: absolute; left: 100px;");
    assert!(!position.arrow.is_uncentered());
    assert!(!position.anchor_hidden);
}

#[test]
fn adaptive_origin_holds_the_bottom_while_it_moves() {
    let options = PositionerOptions {
        side: Side::Top,
        side_offset: 8.0,
        collision_padding: Sides {
            top: 5.0,
            right: 16.0,
            bottom: 5.0,
            left: 16.0,
        },
        collision_avoidance: CollisionAvoidance {
            side: SideAvoidance::None,
            align: AlignAvoidance::Flip,
            fallback_axis_side: FallbackAxisSide::None,
        },
        adaptive_origin: true,
        ..PositionerOptions::default()
    };
    let measures = Measures {
        anchor: rect(600.0, 600.0, 100.0, 32.0),
        positioner: size(400.0, 200.0),
        positioner_client: size(400.0, 200.0),
        has_transition: true,
        ..viewport()
    };
    let position = place(options, measures);
    let expected = Placement {
        side: PhysicalSide::Top,
        align: Align::Center,
    };
    assert_eq!(position.placement, expected);
    assert_eq!(position.side, Side::Top);
    assert_eq!(
        position.positioner_style(),
        "position: absolute; left: 450px; bottom: 308px; --available-width: 1408px; --available-height: 587px; --anchor-width: 100px; --anchor-height: 32px; --transform-origin: 200px calc(100% + 8px);"
    );
    assert_eq!(position.arrow.style(), "position: absolute; left: 200px;");
    assert!(!position.arrow.is_uncentered());
    assert!(!position.anchor_hidden);
}

#[test]
fn adaptive_origin_without_transition_holds_the_top_left() {
    let options = PositionerOptions {
        side: Side::Top,
        side_offset: 8.0,
        collision_padding: Sides {
            top: 5.0,
            right: 16.0,
            bottom: 5.0,
            left: 16.0,
        },
        collision_avoidance: CollisionAvoidance {
            side: SideAvoidance::None,
            align: AlignAvoidance::Flip,
            fallback_axis_side: FallbackAxisSide::None,
        },
        adaptive_origin: true,
        ..PositionerOptions::default()
    };
    let measures = Measures {
        anchor: rect(600.0, 600.0, 100.0, 32.0),
        positioner: size(400.0, 200.0),
        positioner_client: size(400.0, 200.0),
        ..viewport()
    };
    let position = place(options, measures);
    let expected = Placement {
        side: PhysicalSide::Top,
        align: Align::Center,
    };
    assert_eq!(position.placement, expected);
    assert_eq!(position.side, Side::Top);
    assert_eq!(
        position.positioner_style(),
        "position: absolute; left: 450px; top: 392px; --available-width: 1408px; --available-height: 587px; --anchor-width: 100px; --anchor-height: 32px; --transform-origin: 200px calc(100% + 8px);"
    );
    assert_eq!(position.arrow.style(), "position: absolute; left: 200px;");
    assert!(!position.arrow.is_uncentered());
    assert!(!position.anchor_hidden);
}

#[test]
fn a_positioner_capped_by_the_room_is_measured_again() {
    let options = PositionerOptions {
        side_offset: 8.0,
        collision_padding: Sides {
            top: 5.0,
            right: 16.0,
            bottom: 5.0,
            left: 16.0,
        },
        ..PositionerOptions::default()
    };
    let measures = Measures {
        anchor: rect(40.0, 60.0, 80.0, 32.0),
        positioner: size(600.0, 240.0),
        positioner_client: size(600.0, 240.0),
        boundary: rect(0.0, 0.0, 375.0, 812.0),
        anchor_boundary: rect(0.0, 0.0, 375.0, 812.0),
        container: size(375.0, 812.0),
        ..viewport()
    };
    let (position, applies) = place_capped(options, measures);
    assert_eq!(applies, 2);
    let expected = Placement {
        side: PhysicalSide::Bottom,
        align: Align::Center,
    };
    assert_eq!(position.placement, expected);
    assert_eq!(position.side, Side::Bottom);
    assert_eq!(
        position.positioner_style(),
        "position: absolute; left: 0px; top: 0px; transform: translate(16px, 100px); --available-width: 343px; --available-height: 707px; --anchor-width: 80px; --anchor-height: 32px; --transform-origin: 64px -8px;"
    );
    assert_eq!(position.arrow.style(), "position: absolute; left: 64px;");
    assert!(!position.arrow.is_uncentered());
    assert!(!position.anchor_hidden);
}

#[test]
fn an_anchor_scrolled_out_of_its_scroller_is_hidden() {
    let options = PositionerOptions {
        side_offset: 6.0,
        ..PositionerOptions::default()
    };
    let measures = Measures {
        anchor: rect(100.0, 320.0, 80.0, 32.0),
        positioner: size(288.0, 150.0),
        positioner_client: size(288.0, 150.0),
        anchor_boundary: rect(0.0, 0.0, 400.0, 300.0),
        ..viewport()
    };
    let position = place(options, measures);
    let expected = Placement {
        side: PhysicalSide::Bottom,
        align: Align::Center,
    };
    assert_eq!(position.placement, expected);
    assert_eq!(position.side, Side::Bottom);
    assert_eq!(
        position.positioner_style(),
        "position: absolute; left: 0px; top: 0px; transform: translate(5px, 358px); --available-width: 1430px; --available-height: 537px; --anchor-width: 80px; --anchor-height: 32px; --transform-origin: 135px -6px;"
    );
    assert_eq!(position.arrow.style(), "position: absolute; left: 135px;");
    assert!(!position.arrow.is_uncentered());
    assert!(position.anchor_hidden);
}

#[test]
fn snaps_to_device_pixels() {
    let options = PositionerOptions {
        side_offset: 6.0,
        ..PositionerOptions::default()
    };
    let measures = Measures {
        anchor: rect(100.3, 200.7, 80.15, 32.2),
        positioner: size(288.37, 150.5),
        positioner_client: size(288.0, 150.0),
        device_pixel_ratio: 2.0,
        ..viewport()
    };
    let position = place(options, measures);
    let expected = Placement {
        side: PhysicalSide::Bottom,
        align: Align::Center,
    };
    assert_eq!(position.placement, expected);
    assert_eq!(position.side, Side::Bottom);
    assert_eq!(
        position.positioner_style(),
        "position: absolute; left: 0px; top: 0px; transform: translate(5px, 239px); will-change: transform; --available-width: 1430px; --available-height: 656.1px; --anchor-width: 80px; --anchor-height: 32.5px; --transform-origin: 135.19px -6px;"
    );
    assert_eq!(
        position.arrow.style(),
        "position: absolute; left: 135.19px;"
    );
    assert!(!position.arrow.is_uncentered());
    assert!(!position.anchor_hidden);
}

#[test]
fn a_sticky_popup_keeps_its_origin_on_the_anchor() {
    let options = PositionerOptions {
        side_offset: 6.0,
        collision_avoidance: CollisionAvoidance {
            side: SideAvoidance::Shift,
            align: AlignAvoidance::Flip,
            fallback_axis_side: FallbackAxisSide::End,
        },
        sticky: true,
        ..PositionerOptions::default()
    };
    let measures = Measures {
        anchor: rect(600.0, 860.0, 80.0, 30.0),
        positioner: size(288.0, 150.0),
        positioner_client: size(288.0, 150.0),
        ..viewport()
    };
    let position = place(options, measures);
    let expected = Placement {
        side: PhysicalSide::Bottom,
        align: Align::Center,
    };
    assert_eq!(position.placement, expected);
    assert_eq!(position.side, Side::Bottom);
    assert_eq!(
        position.positioner_style(),
        "position: absolute; left: 0px; top: 0px; transform: translate(496px, 745px); --available-width: 1430px; --available-height: 890px; --anchor-width: 80px; --anchor-height: 30px; --transform-origin: 144px 130px;"
    );
    assert_eq!(position.arrow.style(), "position: absolute; left: 144px;");
    assert!(!position.arrow.is_uncentered());
    assert!(!position.anchor_hidden);
}

#[test]
fn a_scaled_offset_parent() {
    let options = PositionerOptions {
        side_offset: 6.0,
        ..PositionerOptions::default()
    };
    let measures = Measures {
        anchor: rect(300.0, 200.0, 40.0, 20.0),
        positioner: size(200.0, 100.0),
        positioner_client: size(200.0, 100.0),
        frame: Frame {
            origin_x: 100.0,
            origin_y: 50.0,
            scale_x: 2.0,
            scale_y: 2.0,
        },
        ..viewport()
    };
    let position = place(options, measures);
    let expected = Placement {
        side: PhysicalSide::Bottom,
        align: Align::Center,
    };
    assert_eq!(position.placement, expected);
    assert_eq!(position.side, Side::Bottom);
    assert_eq!(
        position.positioner_style(),
        "position: absolute; left: 0px; top: 0px; transform: translate(220px, 226px); --available-width: 715px; --available-height: 196.5px; --anchor-width: 40px; --anchor-height: 20px; --transform-origin: 100px -6px;"
    );
    assert_eq!(position.arrow.style(), "position: absolute; left: 100px;");
    assert!(!position.arrow.is_uncentered());
    assert!(!position.anchor_hidden);
}

#[test]
fn an_anchor_without_a_box_is_hidden() {
    let options = PositionerOptions {
        side_offset: 6.0,
        ..PositionerOptions::default()
    };
    let measures = Measures {
        anchor: rect(0.0, 0.0, 0.0, 0.0),
        positioner: size(200.0, 100.0),
        positioner_client: size(200.0, 100.0),
        ..viewport()
    };
    let position = place(options, measures);
    let expected = Placement {
        side: PhysicalSide::Bottom,
        align: Align::Center,
    };
    assert_eq!(position.placement, expected);
    assert_eq!(position.side, Side::Bottom);
    assert_eq!(
        position.positioner_style(),
        "position: absolute; left: 0px; top: 0px; transform: translate(0px, 6px); --available-width: 1430px; --available-height: 889px; --anchor-width: 0px; --anchor-height: 0px; --transform-origin: 0px -6px;"
    );
    assert_eq!(position.arrow.style(), "position: absolute; left: 0px;");
    assert!(!position.arrow.is_uncentered());
    assert!(position.anchor_hidden);
}

#[test]
fn a_side_reads_back_from_its_name() {
    let sides = [
        Side::Top,
        Side::Right,
        Side::Bottom,
        Side::Left,
        Side::InlineStart,
        Side::InlineEnd,
    ];
    for side in sides {
        let name = side.as_str();
        let read = Side::of_name(name);
        assert_eq!(read, Some(side), "{name}");
    }
    let unknown = Side::of_name("center");
    assert_eq!(unknown, None);
}

#[test]
fn an_inline_side_lands_on_the_screen_by_direction() {
    let start_left_to_right = Side::InlineStart.physical(false);
    assert_eq!(start_left_to_right, PhysicalSide::Left);
    let start_right_to_left = Side::InlineStart.physical(true);
    assert_eq!(start_right_to_left, PhysicalSide::Right);
    let end_right_to_left = Side::InlineEnd.physical(true);
    assert_eq!(end_right_to_left, PhysicalSide::Left);
}
