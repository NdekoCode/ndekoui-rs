//! The tabs of Base UI 1.9.0: which way the choice moved, when the
//! highlight follows the chosen tab, and where the indicator under the
//! chosen tab stands, from what the page reads.

use ndekoui_core::Orientation;
use ndekoui_core::composite::{CompositeItem, CompositeOrientation, Modifiers, composite_key_down};
use ndekoui_core::tabs::{
    ActivationDirection, ChosenTab, CssSize, IndicatorBox, ListReading, TabReading, TabStanding,
    activation_direction, highlight_follows_choice, indicator_box, list_options,
};

const NO_TRANSFORM: &str = "none";

fn size(width: &str, height: &str, offset_width: f64, offset_height: f64) -> CssSize {
    CssSize {
        css_width: width.to_string(),
        css_height: height.to_string(),
        offset_width,
        offset_height,
    }
}

fn tab_at(left: f64, top: f64) -> TabReading {
    TabReading {
        layout_left: left,
        layout_top: top,
        rect_left: left,
        rect_top: top,
        transform: NO_TRANSFORM.to_string(),
        translate: NO_TRANSFORM.to_string(),
        size: size("61.2344px", "36px", 61.0, 36.0),
    }
}

fn list() -> ListReading {
    ListReading {
        size: size("320px", "36.5px", 320.0, 37.0),
        rect_width: 320.0,
        rect_height: 36.5,
        scroll_width: 320.0,
        scroll_height: 36.5,
        ..ListReading::default()
    }
}

fn chosen(value: &str, edge: Option<f64>) -> Option<ChosenTab<'_>> {
    Some(ChosenTab { value, edge })
}

#[test]
fn the_direction_follows_the_boxes() {
    let horizontal = Orientation::Horizontal;
    let right = activation_direction(horizontal, chosen("a", Some(0.0)), chosen("b", Some(80.0)));
    let left = activation_direction(horizontal, chosen("b", Some(80.0)), chosen("a", Some(0.0)));
    let same = activation_direction(horizontal, chosen("a", Some(8.0)), chosen("b", Some(8.0)));
    assert_eq!(right, ActivationDirection::Right);
    assert_eq!(left, ActivationDirection::Left);
    assert_eq!(same, ActivationDirection::None);
}

#[test]
fn a_column_goes_up_and_down() {
    let vertical = Orientation::Vertical;
    let down = activation_direction(vertical, chosen("a", Some(0.0)), chosen("b", Some(40.0)));
    let up = activation_direction(vertical, chosen("b", Some(40.0)), chosen("a", Some(0.0)));
    assert_eq!(down, ActivationDirection::Down);
    assert_eq!(up, ActivationDirection::Up);
}

#[test]
fn a_missing_tab_compares_the_values() {
    let horizontal = Orientation::Horizontal;
    let forward = activation_direction(horizontal, chosen("a", Some(0.0)), chosen("b", None));
    let backward = activation_direction(horizontal, chosen("b", None), chosen("a", Some(0.0)));
    let unknown = activation_direction(horizontal, chosen("a", None), chosen("b", None));
    let empty = activation_direction(horizontal, None, chosen("b", Some(0.0)));
    assert_eq!(forward, ActivationDirection::Right);
    assert_eq!(backward, ActivationDirection::Left);
    assert_eq!(unknown, ActivationDirection::None);
    assert_eq!(empty, ActivationDirection::None);
}

#[test]
fn the_direction_writes_base_ui_s_names() {
    assert_eq!(ActivationDirection::None.as_str(), "none");
    assert_eq!(ActivationDirection::Left.as_str(), "left");
    assert_eq!(ActivationDirection::Right.as_str(), "right");
    assert_eq!(ActivationDirection::Up.as_str(), "up");
    assert_eq!(ActivationDirection::Down.as_str(), "down");
}

#[test]
fn the_highlight_follows_a_choice_made_elsewhere() {
    let chosen_elsewhere = TabStanding {
        is_chosen: true,
        ..TabStanding::default()
    };
    let with_focus_in_list = TabStanding {
        has_focus_in_list: true,
        ..chosen_elsewhere
    };
    let disabled = TabStanding {
        is_disabled: true,
        ..chosen_elsewhere
    };
    let already_highlighted = TabStanding {
        is_highlighted: true,
        ..chosen_elsewhere
    };
    assert!(highlight_follows_choice(chosen_elsewhere));
    assert!(!highlight_follows_choice(with_focus_in_list));
    assert!(!highlight_follows_choice(disabled));
    assert!(!highlight_follows_choice(already_highlighted));
}

#[test]
fn a_tab_list_takes_the_arrows_of_its_orientation() {
    let row = list_options(Orientation::Horizontal, true);
    assert_eq!(row.orientation, CompositeOrientation::Horizontal);
    assert!(row.loops);
    assert!(row.home_and_end);
    assert!(!row.rtl);
    assert!(!row.ignores_modifiers);
    let column = list_options(Orientation::Vertical, false);
    assert_eq!(column.orientation, CompositeOrientation::Vertical);
    assert!(!column.loops);
}

#[test]
fn a_column_of_tabs_leaves_the_side_arrows_alone() {
    let options = list_options(Orientation::Vertical, true);
    let tabs = [CompositeItem::default(); 3];
    let no_modifier = Modifiers::default();
    let right = composite_key_down(options, "ArrowRight", no_modifier, 0, &tabs);
    let down = composite_key_down(options, "ArrowDown", no_modifier, 0, &tabs);
    let end = composite_key_down(options, "End", no_modifier, 0, &tabs);
    let up_from_first = composite_key_down(options, "ArrowUp", no_modifier, 0, &tabs);
    assert_eq!(right, None);
    assert_eq!(down, Some(1));
    assert_eq!(end, Some(2));
    assert_eq!(up_from_first, Some(2));
}

#[test]
fn the_indicator_stands_under_the_tab() {
    let indicator = indicator_box(&tab_at(81.2344, 0.0), &list());
    assert_eq!(indicator.left, 81.2344);
    assert_eq!(indicator.width, 61.2344);
    assert_eq!(indicator.height, 36.0);
    assert!(indicator.is_drawn());
}

#[test]
fn the_computed_size_reads_its_leading_number() {
    let decimal = size("61.25px", "36.5px", 61.0, 37.0);
    assert_eq!(decimal.dimensions(), (61.25, 36.5));
    let leading_point = size(".5px", "36px", 1.0, 36.0);
    assert_eq!(leading_point.dimensions(), (0.5, 36.0));
}

#[test]
fn the_size_falls_back_to_the_offset_size() {
    let mismatched = size("auto", "36px", 61.0, 36.0);
    assert_eq!(mismatched.dimensions(), (61.0, 36.0));
    let rounded_away = size("61.6px", "36px", 61.0, 36.0);
    assert_eq!(rounded_away.dimensions(), (61.0, 36.0));
}

#[test]
fn a_scaled_tab_keeps_its_layout_place() {
    let mut tab = tab_at(40.0, 0.0);
    tab.rect_left = 37.0;
    tab.transform = "matrix(0.9, 0, 0, 0.9, 0, 0)".to_string();
    let indicator = indicator_box(&tab, &list());
    assert_eq!(indicator.left, 40.0);
}

#[test]
fn a_translated_tab_carries_the_indicator() {
    let mut tab = tab_at(40.0, 0.0);
    tab.rect_left = 46.0;
    tab.translate = "6px".to_string();
    let indicator = indicator_box(&tab, &list());
    assert_eq!(indicator.left, 46.0);
    let mut matrix_moved = tab_at(40.0, 0.0);
    matrix_moved.rect_left = 50.0;
    matrix_moved.transform = "matrix(1, 0, 0, 1, 10, 0)".to_string();
    let moved = indicator_box(&matrix_moved, &list());
    assert_eq!(moved.left, 50.0);
}

#[test]
fn a_3d_matrix_carries_the_indicator() {
    let mut tab = tab_at(40.0, 0.0);
    tab.rect_left = 47.0;
    tab.rect_top = 3.0;
    tab.transform = "matrix3d(1, 0, 0, 0, 0, 1, 0, 0, 0, 0, 1, 0, 7, 3, 0, 1)".to_string();
    let indicator = indicator_box(&tab, &list());
    assert_eq!(indicator.left, 47.0);
    assert_eq!(indicator.top, 3.0);
}

#[test]
fn a_translate_reads_its_percentages_against_the_tab() {
    let mut tab = tab_at(40.0, 0.0);
    tab.size = size("200px", "30px", 200.0, 30.0);
    tab.rect_left = 60.0;
    tab.rect_top = 6.0;
    tab.translate = "10% 6px".to_string();
    let indicator = indicator_box(&tab, &list());
    assert_eq!(indicator.left, 60.0);
    assert_eq!(indicator.top, 6.0);
}

#[test]
fn a_negative_translate_carries_the_indicator_back() {
    let mut tab = tab_at(40.0, 0.0);
    tab.rect_left = 30.0;
    tab.translate = "-10px".to_string();
    let indicator = indicator_box(&tab, &list());
    assert_eq!(indicator.left, 30.0);
}

#[test]
fn a_calc_translate_counts_as_none() {
    let mut tab = tab_at(40.0, 0.0);
    tab.rect_left = 43.0;
    tab.translate = "calc(1px + 2%)".to_string();
    let indicator = indicator_box(&tab, &list());
    assert_eq!(indicator.left, 40.0);
}

#[test]
fn the_far_sides_come_from_the_scroll_size() {
    let indicator = indicator_box(&tab_at(20.0, 0.5), &list());
    assert_eq!(indicator.right, 320.0 - 20.0 - 61.2344);
    assert_eq!(indicator.bottom, 36.5 - 0.5 - 36.0);
}

#[test]
fn an_unsized_tab_is_not_drawn() {
    let mut tab = tab_at(0.0, 0.0);
    tab.size = size("0px", "0px", 0.0, 0.0);
    let indicator = indicator_box(&tab, &list());
    assert!(!indicator.is_drawn());
}

#[test]
fn the_style_writes_the_six_variables() {
    let indicator = IndicatorBox {
        left: 4.5,
        right: 10.0,
        top: 0.0,
        bottom: 0.0,
        width: 60.0,
        height: 28.0,
    };
    let style = indicator.style();
    let expected = "--active-tab-left:4.5px;--active-tab-right:10px;--active-tab-top:0px;--active-tab-bottom:0px;--active-tab-width:60px;--active-tab-height:28px";
    assert_eq!(style, expected);
}
