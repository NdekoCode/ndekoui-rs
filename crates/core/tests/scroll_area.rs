//! The rules of Base UI 1.9.0's scroll area, on the sizes of ndekoui's
//! scroll area demo: twelve members in a list taller than its 192 pixel
//! viewport, with a 10 pixel scrollbar padded 2 pixels at each end.

use ndekoui_core::Orientation;
use ndekoui_core::scroll_area::{
    BarMetrics, DragTrack, EdgeThresholds, HiddenState, LayoutInput, MIN_THUMB_SIZE, Point,
    ScrollTracker, ScrolledAxes, Size, Spacing, ThumbDrag, ThumbPlace, ViewportMetrics, WheelInput,
    axis_offset, corner_style, drag_scroll, hidden_state, holds_primary, is_primary_press,
    normalize_scroll_offset, orientation_named, parse_float, root_style, scrollbar_style,
    thumb_layout, thumb_size_property, thumb_visibility, track_press_scroll, wheel_scroll,
};

const VIEWPORT_HEIGHT: f64 = 192.0;
const CONTENT_HEIGHT: f64 = 394.0;
const WIDTH: f64 = 318.0;
const MAX_SCROLL: f64 = CONTENT_HEIGHT - VIEWPORT_HEIGHT;
const BAR_PADDING: f64 = 4.0;
const BAR_THICKNESS: f64 = 10.0;

fn demo_viewport(scroll_top: f64) -> ViewportMetrics {
    ViewportMetrics {
        scroll_width: WIDTH,
        scroll_height: CONTENT_HEIGHT,
        client_width: WIDTH,
        client_height: VIEWPORT_HEIGHT,
        scroll_left: 0.0,
        scroll_top,
    }
}

fn demo_bar() -> BarMetrics {
    BarMetrics {
        length: VIEWPORT_HEIGHT,
        thickness: BAR_THICKNESS,
        padding: BAR_PADDING,
        thumb_margin: Some(0.0),
    }
}

fn demo_input(scroll_top: f64) -> LayoutInput {
    LayoutInput {
        viewport: demo_viewport(scroll_top),
        bar_y: Some(demo_bar()),
        ..LayoutInput::default()
    }
}

/// The thumb's height in the demo: the track less its padding, times the
/// share of the content in view.
fn demo_thumb_height() -> f64 {
    let track = VIEWPORT_HEIGHT - BAR_PADDING;
    let share = VIEWPORT_HEIGHT / CONTENT_HEIGHT;
    track * share
}

fn demo_max_offset() -> f64 {
    VIEWPORT_HEIGHT - demo_thumb_height() - BAR_PADDING
}

fn is_close(a: f64, b: f64) -> bool {
    let gap = a - b;
    gap.abs() < 1e-9
}

#[test]
fn content_that_fits_hides_both_scrollbars_and_the_corner() {
    let viewport = ViewportMetrics {
        scroll_width: 100.0,
        scroll_height: 50.0,
        client_width: 100.0,
        client_height: 50.0,
        ..ViewportMetrics::default()
    };
    let hidden = hidden_state(&viewport);
    assert_eq!(hidden, HiddenState::default());
    assert_eq!(hidden.viewport_tab_index(), -1);
}

#[test]
fn a_taller_list_shows_only_the_vertical_scrollbar() {
    let hidden = hidden_state(&demo_viewport(0.0));
    let expected = HiddenState {
        x: true,
        y: false,
        corner: true,
    };
    assert_eq!(hidden, expected);
    assert!(hidden.hides(Orientation::Horizontal));
    assert!(!hidden.hides(Orientation::Vertical));
    assert_eq!(hidden.viewport_tab_index(), 0);
}

#[test]
fn a_position_within_a_pixel_of_an_edge_reads_as_that_edge() {
    assert_eq!(normalize_scroll_offset(0.6, 100.0), 0.0);
    assert_eq!(normalize_scroll_offset(99.2, 100.0), 100.0);
    assert_eq!(normalize_scroll_offset(50.5, 100.0), 50.5);
    assert_eq!(normalize_scroll_offset(-8.0, 100.0), 0.0);
    assert_eq!(normalize_scroll_offset(130.0, 100.0), 100.0);
    assert_eq!(normalize_scroll_offset(12.0, 0.0), 0.0);
}

#[test]
fn a_range_of_two_pixels_snaps_to_the_closer_edge() {
    assert_eq!(normalize_scroll_offset(0.8, 1.5), 1.5);
    assert_eq!(normalize_scroll_offset(0.7, 1.5), 0.0);
}

#[test]
fn an_empty_viewport_has_no_layout() {
    let input = LayoutInput::default();
    assert_eq!(thumb_layout(&input), None);
}

#[test]
fn at_the_top_the_thumb_rests_at_the_start_and_the_bottom_overflows() {
    let layout = thumb_layout(&demo_input(0.0)).expect("a layout");
    assert!(is_close(layout.thumb_size.height, demo_thumb_height()));
    assert_eq!(layout.thumb_size.width, MIN_THUMB_SIZE);
    let thumb = layout.thumb_y.expect("a vertical thumb");
    assert_eq!(thumb.offset, 0.0);
    assert_eq!(thumb.overscroll_size, None);
    assert_eq!(layout.thumb_x, None);
    assert_eq!(layout.overflow, [0.0, 0.0, 0.0, MAX_SCROLL]);
    assert!(layout.edges.y_end);
    assert!(!layout.edges.y_start);
    assert!(!layout.edges.x_start);
    assert_eq!(layout.corner_size, Size::default());
}

#[test]
fn at_the_bottom_the_thumb_reaches_the_end_of_its_track() {
    let layout = thumb_layout(&demo_input(MAX_SCROLL)).expect("a layout");
    let thumb = layout.thumb_y.expect("a vertical thumb");
    assert!(is_close(thumb.offset, demo_max_offset()));
    assert_eq!(layout.overflow, [0.0, 0.0, MAX_SCROLL, 0.0]);
    assert!(layout.edges.y_start);
    assert!(!layout.edges.y_end);
}

#[test]
fn halfway_the_thumb_is_halfway() {
    let half = MAX_SCROLL / 2.0;
    let layout = thumb_layout(&demo_input(half)).expect("a layout");
    let thumb = layout.thumb_y.expect("a vertical thumb");
    let expected = demo_max_offset() / 2.0;
    assert!(is_close(thumb.offset, expected));
}

#[test]
fn past_the_end_the_thumb_shrinks_against_it() {
    let overscroll = 20.0;
    let layout = thumb_layout(&demo_input(MAX_SCROLL + overscroll)).expect("a layout");
    let thumb = layout.thumb_y.expect("a vertical thumb");
    let size = demo_thumb_height();
    let shrunk = size * CONTENT_HEIGHT / (CONTENT_HEIGHT + overscroll);
    assert!(is_close(
        thumb.overscroll_size.expect("a shrunk size"),
        shrunk
    ));
    let pushed = demo_max_offset() + size - shrunk;
    assert!(is_close(thumb.offset, pushed));
}

#[test]
fn before_the_start_the_thumb_shrinks_against_it() {
    let overscroll = 30.0;
    let layout = thumb_layout(&demo_input(-overscroll)).expect("a layout");
    let thumb = layout.thumb_y.expect("a vertical thumb");
    let size = demo_thumb_height();
    let shrunk = size * CONTENT_HEIGHT / (CONTENT_HEIGHT + overscroll);
    assert!(is_close(
        thumb.overscroll_size.expect("a shrunk size"),
        shrunk
    ));
    assert_eq!(thumb.offset, 0.0);
}

#[test]
fn a_shrinking_thumb_stops_at_the_smallest_size() {
    let mut input = demo_input(MAX_SCROLL + 5000.0);
    input.viewport.scroll_height = 4000.0;
    let layout = thumb_layout(&input).expect("a layout");
    let thumb = layout.thumb_y.expect("a vertical thumb");
    assert_eq!(thumb.overscroll_size, Some(MIN_THUMB_SIZE));
}

#[test]
fn an_edge_within_its_threshold_does_not_count_as_overflowed() {
    let mut input = demo_input(10.0);
    input.thresholds = EdgeThresholds::uniform(12.0);
    let layout = thumb_layout(&input).expect("a layout");
    assert!(!layout.edges.y_start);
    assert!(layout.edges.y_end);
}

#[test]
fn thresholds_below_zero_or_unreadable_count_as_zero() {
    let thresholds = EdgeThresholds {
        x_start: -4.0,
        x_end: f64::NAN,
        y_start: 3.0,
        y_end: 0.0,
    };
    let expected = EdgeThresholds {
        x_start: 0.0,
        x_end: 0.0,
        y_start: 3.0,
        y_end: 0.0,
    };
    assert_eq!(thresholds.normalized(), expected);
}

#[test]
fn a_thumb_without_a_track_is_not_placed() {
    let mut input = demo_input(0.0);
    input.bar_y = Some(BarMetrics {
        thumb_margin: None,
        ..demo_bar()
    });
    let layout = thumb_layout(&input).expect("a layout");
    assert_eq!(layout.thumb_y, None);
}

fn both_ways_input(corner_size: Size) -> LayoutInput {
    let viewport = ViewportMetrics {
        scroll_width: 600.0,
        scroll_height: 400.0,
        client_width: 300.0,
        client_height: 200.0,
        scroll_left: 0.0,
        scroll_top: 0.0,
    };
    let bar_y = BarMetrics {
        length: 200.0,
        thickness: 10.0,
        padding: 4.0,
        thumb_margin: Some(0.0),
    };
    let bar_x = BarMetrics {
        length: 300.0,
        thickness: 8.0,
        padding: 4.0,
        thumb_margin: Some(0.0),
    };
    LayoutInput {
        viewport,
        bar_x: Some(bar_x),
        bar_y: Some(bar_y),
        corner_size,
        ..LayoutInput::default()
    }
}

#[test]
fn two_scrollbars_size_the_corner_between_them() {
    let layout = thumb_layout(&both_ways_input(Size::default())).expect("a layout");
    assert!(!layout.hidden.corner);
    let expected = Size {
        width: 10.0,
        height: 8.0,
    };
    assert_eq!(layout.corner_size, expected);
}

#[test]
fn the_tracks_leave_room_for_the_corner_until_it_is_sized() {
    let before_sizing = thumb_layout(&both_ways_input(Size::default())).expect("a layout");
    let with_room = (300.0 - 10.0) * 0.5;
    assert!(is_close(before_sizing.thumb_size.width, with_room));
    let corner = Size {
        width: 10.0,
        height: 8.0,
    };
    let sized = thumb_layout(&both_ways_input(corner)).expect("a layout");
    let without_room = (300.0 - 4.0) * 0.5;
    assert!(is_close(sized.thumb_size.width, without_room));
}

#[test]
fn right_to_left_counts_across_from_the_inline_start() {
    let mut input = both_ways_input(Size::default());
    input.rtl = true;
    input.viewport.scroll_left = -300.0;
    let layout = thumb_layout(&input).expect("a layout");
    assert_eq!(layout.overflow[0], 300.0);
    assert_eq!(layout.overflow[1], 0.0);
    assert!(layout.edges.x_start);
    assert!(!layout.edges.x_end);
    let thumb = layout.thumb_x.expect("a horizontal thumb");
    assert!(thumb.offset < 0.0);
    let travel = 300.0 - layout.thumb_size.width - 4.0;
    assert!(is_close(thumb.offset, -travel));
}

#[test]
fn a_thumb_moves_with_a_translation_along_its_axis() {
    let place = ThumbPlace {
        offset: 12.5,
        overscroll_size: None,
    };
    assert_eq!(
        place.transform(Orientation::Vertical),
        "translate3d(0,12.5px,0)"
    );
    assert_eq!(
        place.transform(Orientation::Horizontal),
        "translate3d(12.5px,0,0)"
    );
    assert_eq!(place.size_value(), "");
    let shrunk = ThumbPlace {
        offset: 0.0,
        overscroll_size: Some(40.0),
    };
    assert_eq!(shrunk.size_value(), "40px");
}

#[test]
fn the_overflow_properties_name_each_edge_in_pixels() {
    let layout = thumb_layout(&demo_input(0.0)).expect("a layout");
    let values = layout.overflow_values();
    assert_eq!(
        values[0],
        ("--scroll-area-overflow-x-start", "0px".to_string())
    );
    assert_eq!(
        values[3],
        ("--scroll-area-overflow-y-end", "202px".to_string())
    );
}

#[test]
fn the_parts_write_base_ui_styles() {
    assert_eq!(
        root_style(Size::default()),
        "position:relative;--scroll-area-corner-height:0px;--scroll-area-corner-width:0px"
    );
    let thumb_size = Size {
        width: 16.0,
        height: 91.5,
    };
    assert_eq!(
        scrollbar_style(Orientation::Vertical, thumb_size, false),
        "position:absolute;touch-action:none;-webkit-user-select:none;user-select:none;visibility:hidden;top:0;bottom:var(--scroll-area-corner-height);inset-inline-end:0;--scroll-area-thumb-height:91.5px"
    );
    assert_eq!(
        scrollbar_style(Orientation::Horizontal, thumb_size, true),
        "position:absolute;touch-action:none;-webkit-user-select:none;user-select:none;inset-inline-start:0;inset-inline-end:var(--scroll-area-corner-width);bottom:0;--scroll-area-thumb-width:16px"
    );
    let corner = Size {
        width: 10.0,
        height: 0.0,
    };
    assert_eq!(
        corner_style(corner),
        "position:absolute;bottom:0;inset-inline-end:0;width:10px;height:0"
    );
    assert_eq!(thumb_visibility(false), Some("hidden"));
    assert_eq!(thumb_visibility(true), None);
    assert_eq!(
        thumb_size_property(Orientation::Vertical),
        ("height", "var(--scroll-area-thumb-height)")
    );
}

#[test]
fn spacing_reads_as_parse_float_does() {
    assert_eq!(parse_float("2px"), 2.0);
    assert_eq!(parse_float("  -1.5e1px"), -15.0);
    assert_eq!(parse_float(".5em"), 0.5);
    assert_eq!(parse_float("5."), 5.0);
    assert_eq!(parse_float("1e"), 1.0);
    assert_eq!(parse_float("+3"), 3.0);
    assert!(parse_float("px").is_nan());
    assert!(parse_float("").is_nan());
}

#[test]
fn spacing_adds_both_ends_but_counts_the_start_twice_for_margins_across() {
    let padding = axis_offset("2px", "3px", Spacing::Padding, Orientation::Vertical);
    assert_eq!(padding, 5.0);
    let across = axis_offset("2px", "3px", Spacing::Padding, Orientation::Horizontal);
    assert_eq!(across, 5.0);
    let margin = axis_offset("2px", "9px", Spacing::Margin, Orientation::Horizontal);
    assert_eq!(margin, 4.0);
    let down = axis_offset("2px", "9px", Spacing::Margin, Orientation::Vertical);
    assert_eq!(down, 11.0);
}

fn demo_track() -> DragTrack {
    DragTrack {
        track_length: VIEWPORT_HEIGHT,
        thumb_length: 92.0,
        padding: BAR_PADDING,
        thumb_margin: 0.0,
        scroll_size: CONTENT_HEIGHT,
        client_size: VIEWPORT_HEIGHT,
    }
}

#[test]
fn a_drag_scrolls_by_the_share_of_the_track_the_pointer_moved() {
    let travel = VIEWPORT_HEIGHT - 92.0 - BAR_PADDING;
    let scroll = drag_scroll(10.0, travel / 2.0, demo_track());
    let expected = 10.0 + MAX_SCROLL / 2.0;
    assert!(is_close(scroll, expected));
}

#[test]
fn a_track_too_short_for_the_thumb_keeps_the_scroll() {
    let track = DragTrack {
        track_length: 20.0,
        thumb_length: 16.0,
        padding: 4.0,
        ..demo_track()
    };
    assert_eq!(drag_scroll(33.0, 50.0, track), 33.0);
    assert_eq!(
        track_press_scroll(10.0, track, Orientation::Vertical, false),
        None
    );
}

#[test]
fn a_press_on_the_track_centres_the_thumb_under_the_pointer() {
    let travel = VIEWPORT_HEIGHT - 92.0 - BAR_PADDING;
    let pointer = 46.0 + BAR_PADDING + travel;
    let scroll = track_press_scroll(pointer, demo_track(), Orientation::Vertical, false);
    assert!(is_close(scroll.expect("a jump"), MAX_SCROLL));
}

#[test]
fn a_press_across_a_right_to_left_track_counts_from_the_end() {
    let track = DragTrack {
        track_length: 300.0,
        thumb_length: 100.0,
        padding: 0.0,
        thumb_margin: 0.0,
        scroll_size: 600.0,
        client_size: 300.0,
    };
    let at_start = track_press_scroll(50.0, track, Orientation::Horizontal, true);
    assert_eq!(at_start, Some(-300.0));
    let at_end = track_press_scroll(250.0, track, Orientation::Horizontal, true);
    assert_eq!(at_end.map(f64::abs), Some(0.0));
}

#[test]
fn a_wheel_over_a_scrollbar_scrolls_within_the_range() {
    let input = WheelInput {
        delta: 120.0,
        zooms: false,
        scroll: 150.0,
        scroll_size: CONTENT_HEIGHT,
        client_size: VIEWPORT_HEIGHT,
        reversed: false,
    };
    assert_eq!(wheel_scroll(input), Some(MAX_SCROLL));
    let up = WheelInput {
        delta: -40.0,
        ..input
    };
    assert_eq!(wheel_scroll(up), Some(110.0));
}

#[test]
fn a_wheel_at_an_edge_or_zooming_leaves_the_page_scrolling() {
    let at_end = WheelInput {
        delta: 10.0,
        zooms: false,
        scroll: MAX_SCROLL,
        scroll_size: CONTENT_HEIGHT,
        client_size: VIEWPORT_HEIGHT,
        reversed: false,
    };
    assert_eq!(wheel_scroll(at_end), None);
    let at_start = WheelInput {
        delta: -10.0,
        scroll: 0.0,
        ..at_end
    };
    assert_eq!(wheel_scroll(at_start), None);
    let zooming = WheelInput {
        zooms: true,
        scroll: 20.0,
        ..at_end
    };
    assert_eq!(wheel_scroll(zooming), None);
    let still = WheelInput {
        delta: 0.0,
        scroll: 20.0,
        ..at_end
    };
    assert_eq!(wheel_scroll(still), None);
}

#[test]
fn a_wheel_across_a_right_to_left_area_scrolls_below_zero() {
    let input = WheelInput {
        delta: -50.0,
        zooms: false,
        scroll: -280.0,
        scroll_size: 600.0,
        client_size: 300.0,
        reversed: true,
    };
    assert_eq!(wheel_scroll(input), Some(-300.0));
    let at_start = WheelInput {
        delta: 10.0,
        scroll: 0.0,
        ..input
    };
    assert_eq!(wheel_scroll(at_start), None);
}

#[test]
fn a_scroll_tells_the_axes_it_moved() {
    let mut tracker = ScrollTracker::default();
    let down = tracker.scroll_to(Point { x: 0.0, y: 40.0 });
    assert_eq!(down, ScrolledAxes { x: false, y: true });
    let across = tracker.scroll_to(Point { x: 12.0, y: 40.0 });
    assert_eq!(across, ScrolledAxes { x: true, y: false });
    let still = tracker.scroll_to(Point { x: 12.0, y: 40.0 });
    assert_eq!(still, ScrolledAxes::default());
}

#[test]
fn a_drag_follows_its_pointer_along_its_axis() {
    let mut drag = ThumbDrag::new();
    assert_eq!(drag.orientation(), Orientation::Vertical);
    assert!(drag.may_press(|_| true));
    let pressed = Point { x: 5.0, y: 100.0 };
    let scroll = Point { x: 0.0, y: 30.0 };
    drag.press(7, Orientation::Vertical, pressed, scroll);
    assert_eq!(drag.pointer(), Some(7));
    assert!(drag.is_held_by(7));
    assert_eq!(drag.delta(Point { x: 50.0, y: 130.0 }), 30.0);
    assert_eq!(drag.start_scroll(), 30.0);
    assert!(!drag.release(3));
    assert!(drag.release(7));
    assert_eq!(drag.pointer(), None);
}

#[test]
fn a_new_press_takes_a_drag_only_once_its_capture_is_lost() {
    let mut drag = ThumbDrag::new();
    drag.press(
        1,
        Orientation::Horizontal,
        Point::default(),
        Point::default(),
    );
    assert!(!drag.may_press(|pointer| pointer == 1));
    assert!(drag.may_press(|_| false));
}

#[test]
fn a_drag_keeps_the_first_snap_type_until_it_gives_it_back() {
    let mut drag = ThumbDrag::new();
    assert!(drag.save_snap("y mandatory"));
    assert!(!drag.save_snap("none"));
    assert_eq!(drag.take_snap(), Some("y mandatory".to_string()));
    assert_eq!(drag.take_snap(), None);
}

#[test]
fn only_the_primary_button_drags() {
    assert!(is_primary_press(0));
    assert!(!is_primary_press(2));
    assert!(holds_primary(1));
    assert!(holds_primary(3));
    assert!(!holds_primary(0));
    assert!(!holds_primary(2));
}

#[test]
fn only_vertical_names_the_vertical_axis() {
    assert_eq!(orientation_named(Some("vertical")), Orientation::Vertical);
    assert_eq!(
        orientation_named(Some("horizontal")),
        Orientation::Horizontal
    );
    assert_eq!(orientation_named(None), Orientation::Horizontal);
}

#[test]
fn a_resize_report_with_the_same_sizes_changes_nothing() {
    let first = demo_viewport(0.0);
    let scrolled = demo_viewport(80.0);
    assert!(first.same_sizes(&scrolled));
    let taller = ViewportMetrics {
        scroll_height: 500.0,
        ..first
    };
    assert!(!first.same_sizes(&taller));
}
