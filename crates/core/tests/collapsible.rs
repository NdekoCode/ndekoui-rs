//! The collapsible panel of Base UI 1.9.0: how its motion is read, what
//! each pass of its layout effect does, which size it draws, and which id
//! its trigger names.

use ndekoui_core::collapsible::{
    PANEL_TRANSITION, PanelMotion, PanelMotionStyle, PanelPass, PanelPassInput, PanelSize,
    PartIdState, drawn_size, hidden_value, is_panel_hidden, keeps_hidden_starting_style,
    panel_motion_of, panel_pass, panel_status, registered_id, renders_panel, size_variable,
    stops_forcing_idle,
};
use ndekoui_core::transition_status::{TransitionOptions, TransitionStatus};

const NO_DURATION: &str = "0s";

fn style<'a>(name: &'a str, animation: &'a str, transition: &'a str) -> PanelMotionStyle<'a> {
    PanelMotionStyle {
        animation_name: name,
        animation_duration: animation,
        transition_duration: transition,
    }
}

fn size(height: i32, width: i32) -> PanelSize {
    PanelSize { height, width }
}

fn pass(is_open: bool, is_mounted: bool, status: Option<TransitionStatus>) -> PanelPassInput {
    PanelPassInput {
        is_open,
        is_mounted,
        status,
        motion: PanelMotion::Transition,
        ..PanelPassInput::default()
    }
}

#[test]
fn the_panel_walks_with_the_idle_step_and_a_late_ending() {
    let expected = TransitionOptions {
        enable_idle_state: true,
        defer_ending_state: true,
        animate_initial_open: false,
    };
    assert_eq!(PANEL_TRANSITION, expected);
}

#[test]
fn a_transition_duration_makes_a_transition() {
    let height = style("none", NO_DURATION, "0.2s");
    assert_eq!(panel_motion_of(height, false), PanelMotion::Transition);
    let several = style("none", NO_DURATION, "0s, 0.15s");
    assert_eq!(panel_motion_of(several, false), PanelMotion::Transition);
}

#[test]
fn a_named_animation_with_a_duration_makes_an_animation() {
    let slide = style("slide-down", "0.2s", NO_DURATION);
    assert_eq!(panel_motion_of(slide, false), PanelMotion::Animation);
    let second_name = style("none, fade", "0s, 0.3s", NO_DURATION);
    assert_eq!(panel_motion_of(second_name, false), PanelMotion::Animation);
}

#[test]
fn an_animation_without_a_name_or_a_duration_does_not_count() {
    let unnamed = style("none", "0.2s", NO_DURATION);
    assert_eq!(panel_motion_of(unnamed, false), PanelMotion::None);
    let instant = style("slide-down", NO_DURATION, NO_DURATION);
    assert_eq!(panel_motion_of(instant, false), PanelMotion::None);
    let empty = style("", "", "");
    assert_eq!(panel_motion_of(empty, false), PanelMotion::None);
}

#[test]
fn a_held_back_animation_still_counts() {
    let held_back = style("none", "0.2s", NO_DURATION);
    assert_eq!(panel_motion_of(held_back, true), PanelMotion::Animation);
    let instant = style("none", NO_DURATION, NO_DURATION);
    assert_eq!(panel_motion_of(instant, true), PanelMotion::None);
}

#[test]
fn a_transition_wins_over_an_animation() {
    let both = style("slide-down", "0.2s", "0.2s");
    assert_eq!(panel_motion_of(both, false), PanelMotion::Transition);
}

#[test]
fn a_negative_or_unreadable_duration_is_none() {
    let negative = style("none", NO_DURATION, "-1s");
    assert_eq!(panel_motion_of(negative, false), PanelMotion::None);
    let unreadable = style("none", NO_DURATION, "s");
    assert_eq!(panel_motion_of(unreadable, false), PanelMotion::None);
    let leading_point = style("none", NO_DURATION, ".5s");
    assert_eq!(
        panel_motion_of(leading_point, false),
        PanelMotion::Transition
    );
}

#[test]
fn the_size_variables_draw_pixels_or_auto() {
    assert_eq!(size_variable(Some(120)), "120px");
    assert_eq!(size_variable(Some(0)), "0px");
    assert_eq!(size_variable(None), "auto");
}

#[test]
fn a_hidden_panel_waits_for_find_in_page_when_asked() {
    assert_eq!(hidden_value(true, true), Some("until-found"));
    assert_eq!(hidden_value(false, true), Some(""));
    assert_eq!(hidden_value(true, false), None);
    assert_eq!(hidden_value(false, false), None);
}

#[test]
fn an_empty_id_is_no_id() {
    assert_eq!(
        registered_id(Some("files".to_string())),
        Some("files".to_string())
    );
    assert_eq!(registered_id(Some(String::new())), None);
    assert_eq!(registered_id(None), None);
}

#[test]
fn a_closing_animation_starts_from_the_last_measure() {
    let last = Some(size(96, 320));
    let closing = drawn_size(false, true, PanelMotion::Animation, None, last);
    assert_eq!(closing, last);
    let transition = drawn_size(false, true, PanelMotion::Transition, None, last);
    assert_eq!(transition, None);
    let measured = Some(size(40, 320));
    let with_measure = drawn_size(false, true, PanelMotion::Animation, measured, last);
    assert_eq!(with_measure, measured);
    let open = drawn_size(true, true, PanelMotion::Animation, None, last);
    assert_eq!(open, None);
}

#[test]
fn a_panel_takes_room_on_either_side() {
    assert!(size(1, 0).has_room());
    assert!(size(0, 1).has_room());
    assert!(!size(0, 0).has_room());
}

#[test]
fn the_panel_is_hidden_once_closed_and_out() {
    assert!(is_panel_hidden(false, false));
    assert!(!is_panel_hidden(false, true));
    assert!(!is_panel_hidden(true, true));
}

#[test]
fn the_panel_is_drawn_while_kept_shown_or_leaving() {
    assert!(!renders_panel(false, false, false, false));
    assert!(renders_panel(true, false, false, false));
    assert!(renders_panel(false, true, false, false));
    assert!(renders_panel(false, false, true, false));
    assert!(renders_panel(false, false, false, true));
}

#[test]
fn a_panel_hidden_until_found_keeps_its_starting_look() {
    let transition = PanelMotion::Transition;
    assert!(keeps_hidden_starting_style(true, true, transition));
    assert!(!keeps_hidden_starting_style(true, false, transition));
    assert!(!keeps_hidden_starting_style(false, true, transition));
    assert!(!keeps_hidden_starting_style(
        true,
        true,
        PanelMotion::Animation
    ));
}

#[test]
fn a_forced_idle_lasts_while_the_entry_starts() {
    let starting = Some(TransitionStatus::Starting);
    let idle = Some(TransitionStatus::Idle);
    assert_eq!(panel_status(true, starting), idle);
    assert_eq!(panel_status(false, starting), starting);
    assert!(!stops_forcing_idle(true, starting));
    assert!(stops_forcing_idle(true, idle));
    assert!(stops_forcing_idle(true, None));
    assert!(!stops_forcing_idle(false, idle));
}

#[test]
fn an_opening_panel_follows_its_motion() {
    let starting = Some(TransitionStatus::Starting);
    let transition = pass(true, true, starting);
    assert_eq!(
        panel_pass(transition),
        PanelPass::OpensWithTransition {
            skips_motion: false
        }
    );
    let found = PanelPassInput {
        skips_next_open: true,
        ..transition
    };
    assert_eq!(
        panel_pass(found),
        PanelPass::OpensWithTransition { skips_motion: true }
    );
    let still = PanelPassInput {
        motion: PanelMotion::None,
        ..transition
    };
    assert_eq!(panel_pass(still), PanelPass::OpensAtOnce);
    let animated = PanelPassInput {
        motion: PanelMotion::Animation,
        ..found
    };
    assert_eq!(
        panel_pass(animated),
        PanelPass::OpensWithAnimation { skips_motion: true }
    );
    assert!(panel_pass(animated).is_opening());
}

#[test]
fn a_panel_open_from_the_start_keeps_its_animation_measure() {
    let open_at_rest = PanelPassInput {
        motion: PanelMotion::Animation,
        prevents_mount_animation: true,
        ..pass(true, true, Some(TransitionStatus::Idle))
    };
    assert_eq!(panel_pass(open_at_rest), PanelPass::KeepsMeasure);
    let released = PanelPassInput {
        prevents_mount_animation: false,
        ..open_at_rest
    };
    assert_eq!(panel_pass(released), PanelPass::Stays);
    let transition = PanelPassInput {
        motion: PanelMotion::Transition,
        ..open_at_rest
    };
    assert_eq!(panel_pass(transition), PanelPass::Stays);
}

#[test]
fn a_closing_panel_is_measured_first() {
    let from_rest = pass(false, true, Some(TransitionStatus::Idle));
    assert_eq!(panel_pass(from_rest), PanelPass::MeasuresForClose);
    assert!(!panel_pass(from_rest).is_opening());
    let interrupted = pass(false, true, Some(TransitionStatus::Starting));
    assert_eq!(panel_pass(interrupted), PanelPass::MeasuresForClose);
    let still = PanelPassInput {
        motion: PanelMotion::None,
        ..from_rest
    };
    assert_eq!(panel_pass(still), PanelPass::ClosesAtOnce);
}

#[test]
fn an_ending_panel_is_measured_or_leaves() {
    let ending = pass(false, true, Some(TransitionStatus::Ending));
    assert_eq!(panel_pass(ending), PanelPass::MeasuresEnding);
    let still = PanelPassInput {
        motion: PanelMotion::None,
        ..ending
    };
    assert_eq!(panel_pass(still), PanelPass::LeavesAtOnce);
}

#[test]
fn a_panel_at_rest_or_gone_stays() {
    assert_eq!(
        panel_pass(pass(true, true, Some(TransitionStatus::Idle))),
        PanelPass::Stays
    );
    assert_eq!(panel_pass(pass(false, false, None)), PanelPass::Stays);
    assert_eq!(panel_pass(pass(true, true, None)), PanelPass::Stays);
}

#[test]
fn the_generated_id_stands_until_a_part_registers() {
    let initial = PartIdState::Initial;
    assert_eq!(initial.id_of("base-ui-1"), Some("base-ui-1".to_string()));
    let entered = initial.entered(None);
    assert_eq!(entered, PartIdState::Initial);
    let own = initial.entered(Some("files"));
    assert_eq!(own.id_of("base-ui-1"), Some("files".to_string()));
}

#[test]
fn no_id_stands_once_the_part_left() {
    let gone = PartIdState::Initial.left(None);
    assert_eq!(gone, PartIdState::Gone);
    assert_eq!(gone.id_of("base-ui-1"), None);
    let back = gone.entered(None);
    assert_eq!(back, PartIdState::Initial);
    let own = PartIdState::Registered("files".to_string());
    assert_eq!(own.left(Some("files")), PartIdState::Gone);
    assert_eq!(own.left(Some("notes")), own);
    assert_eq!(own.left(None), own);
    assert_eq!(PartIdState::Gone.left(None), PartIdState::Gone);
}
