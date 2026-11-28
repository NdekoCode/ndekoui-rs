//! When a popup skips its animation, as Base UI 1.9.0 sets `instantType`.

use ndekoui_core::instant_type::InstantType::{Click, Delay, Dismiss, Focus};
use ndekoui_core::instant_type::{
    GroupInstant, GroupMoment, after_open_change, popover_after_open_change,
};
use ndekoui_core::popup::OpenChangeReason;

#[test]
fn an_open_change_maps_its_reason() {
    let cases = [
        (None, true, OpenChangeReason::TriggerFocus, Some(Focus)),
        (
            Some(Dismiss),
            false,
            OpenChangeReason::TriggerFocus,
            Some(Dismiss),
        ),
        (None, false, OpenChangeReason::EscapeKey, Some(Dismiss)),
        (
            Some(Focus),
            false,
            OpenChangeReason::TriggerPress,
            Some(Dismiss),
        ),
        (None, true, OpenChangeReason::TriggerPress, None),
        (Some(Focus), true, OpenChangeReason::TriggerHover, None),
        (Some(Dismiss), false, OpenChangeReason::TriggerHover, None),
        (
            Some(Focus),
            false,
            OpenChangeReason::OutsidePress,
            Some(Focus),
        ),
        (Some(Dismiss), true, OpenChangeReason::None, Some(Dismiss)),
    ];
    for (current, next_open, reason, expected) in cases {
        let next = after_open_change(current, next_open, reason);
        assert_eq!(next, expected, "{current:?} {next_open} {reason:?}");
    }
}

#[test]
fn the_names_are_base_ui_s() {
    let names: Vec<&str> = [Delay, Focus, Dismiss]
        .iter()
        .map(|kind| kind.as_str())
        .collect();
    assert_eq!(names, ["delay", "focus", "dismiss"]);
}

fn moment(current: Option<ndekoui_core::instant_type::InstantType>) -> GroupMoment {
    GroupMoment {
        current,
        is_ending: false,
        last_reason: Some(OpenChangeReason::TriggerHover),
        is_instant_phase: false,
    }
}

#[test]
fn the_instant_phase_lays_delay_over_the_type_and_takes_it_off() {
    let mut layer = GroupInstant::new();
    assert_eq!(layer.follow(moment(Some(Focus))), Some(Focus));
    let in_phase = GroupMoment {
        is_instant_phase: true,
        ..moment(Some(Focus))
    };
    assert_eq!(layer.follow(in_phase), Some(Delay));
    let still_in_phase = GroupMoment {
        current: Some(Delay),
        ..in_phase
    };
    assert_eq!(layer.follow(still_in_phase), Some(Delay));
    let out_of_phase = moment(Some(Delay));
    assert_eq!(layer.follow(out_of_phase), Some(Focus));
    assert_eq!(layer.follow(moment(Some(Focus))), Some(Focus));
}

#[test]
fn a_close_for_another_tooltip_is_instant_until_it_ends() {
    let mut layer = GroupInstant::new();
    let closing_for_another = GroupMoment {
        is_ending: true,
        last_reason: Some(OpenChangeReason::None),
        ..moment(None)
    };
    assert_eq!(layer.follow(closing_for_another), Some(Delay));
    let closed = GroupMoment {
        is_ending: false,
        ..closing_for_another
    };
    assert_eq!(
        layer.follow(GroupMoment {
            current: Some(Delay),
            ..closed
        }),
        None
    );
}

#[test]
fn a_hover_close_in_the_phase_animates() {
    let mut layer = GroupInstant::new();
    let ending_in_phase = GroupMoment {
        is_ending: true,
        is_instant_phase: true,
        ..moment(None)
    };
    assert_eq!(layer.follow(ending_in_phase), None);
}

#[test]
fn a_popover_open_change_maps_its_reason() {
    let cases = [
        (true, OpenChangeReason::TriggerPress, true, Some(Click)),
        (false, OpenChangeReason::TriggerPress, true, Some(Click)),
        (true, OpenChangeReason::TriggerPress, false, None),
        (false, OpenChangeReason::TriggerPress, false, None),
        (false, OpenChangeReason::EscapeKey, false, Some(Dismiss)),
        (false, OpenChangeReason::FocusOut, false, Some(Focus)),
        (false, OpenChangeReason::OutsidePress, false, None),
        (false, OpenChangeReason::ClosePress, true, None),
        (true, OpenChangeReason::TriggerHover, false, None),
    ];
    for (next_open, reason, is_keyboard_click, expected) in cases {
        let instant = popover_after_open_change(next_open, reason, is_keyboard_click);
        assert_eq!(instant, expected, "{reason:?} open {next_open}");
    }
}

#[test]
fn the_new_instant_types_name_their_attribute() {
    assert_eq!(Click.as_str(), "click");
    assert_eq!(
        ndekoui_core::instant_type::InstantType::TriggerChange.as_str(),
        "trigger-change"
    );
}
