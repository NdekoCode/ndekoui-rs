//! The open and close cycle of a popup, as Base UI's dialogs read it: the
//! attributes an open or closed popup draws, the reasons for a change, how
//! the person closed it, and where the focus goes when it opens.

use ndekoui_core::popup::{
    CloseEvent, InitialFocus, InteractionType, OpenChangeReason, close_interaction,
    closed_attribute, initial_focus, is_virtual_click, open_attribute,
};

#[test]
fn an_open_popup_draws_data_open() {
    assert_eq!(open_attribute(true), Some(""));
    assert_eq!(closed_attribute(true), None);
}

#[test]
fn a_closed_popup_draws_data_closed() {
    assert_eq!(open_attribute(false), None);
    assert_eq!(closed_attribute(false), Some(""));
}

#[test]
fn reasons_keep_base_ui_names() {
    assert_eq!(OpenChangeReason::TriggerPress.as_str(), "trigger-press");
    assert_eq!(OpenChangeReason::OutsidePress.as_str(), "outside-press");
    assert_eq!(OpenChangeReason::EscapeKey.as_str(), "escape-key");
    assert_eq!(OpenChangeReason::ClosePress.as_str(), "close-press");
    assert_eq!(OpenChangeReason::FocusOut.as_str(), "focus-out");
    assert_eq!(
        OpenChangeReason::ImperativeAction.as_str(),
        "imperative-action"
    );
}

#[test]
fn hover_focus_and_link_reasons_keep_base_ui_names() {
    assert_eq!(OpenChangeReason::None.as_str(), "none");
    assert_eq!(OpenChangeReason::TriggerHover.as_str(), "trigger-hover");
    assert_eq!(OpenChangeReason::TriggerFocus.as_str(), "trigger-focus");
    assert_eq!(OpenChangeReason::LinkPress.as_str(), "link-press");
    assert_eq!(OpenChangeReason::Disabled.as_str(), "disabled");
}

#[test]
fn menu_reasons_keep_base_ui_names() {
    assert_eq!(OpenChangeReason::ItemPress.as_str(), "item-press");
    assert_eq!(OpenChangeReason::ListNavigation.as_str(), "list-navigation");
    assert_eq!(OpenChangeReason::CancelOpen.as_str(), "cancel-open");
    assert_eq!(OpenChangeReason::SiblingOpen.as_str(), "sibling-open");
}

#[test]
fn pointer_types_name_their_interaction() {
    assert_eq!(
        InteractionType::of_pointer_type("mouse"),
        Some(InteractionType::Mouse)
    );
    assert_eq!(
        InteractionType::of_pointer_type("touch"),
        Some(InteractionType::Touch)
    );
    assert_eq!(
        InteractionType::of_pointer_type("pen"),
        Some(InteractionType::Pen)
    );
    assert_eq!(InteractionType::of_pointer_type(""), None);
}

#[test]
fn a_key_closes_from_the_keyboard() {
    let closed_with = close_interaction(CloseEvent::Key, Some(InteractionType::Mouse));
    assert_eq!(closed_with, Some(InteractionType::Keyboard));
}

#[test]
fn a_focus_change_keeps_the_last_interaction() {
    let after_mouse = close_interaction(CloseEvent::Focus, Some(InteractionType::Mouse));
    assert_eq!(after_mouse, Some(InteractionType::Mouse));
    let alone = close_interaction(CloseEvent::Focus, None);
    assert_eq!(alone, Some(InteractionType::Keyboard));
}

#[test]
fn a_click_names_its_pointer_or_the_keyboard() {
    let mouse_click = CloseEvent::Pointer {
        pointer_type: "mouse",
        is_virtual: false,
    };
    assert_eq!(
        close_interaction(mouse_click, None),
        Some(InteractionType::Mouse)
    );

    let key_click = CloseEvent::Pointer {
        pointer_type: "",
        is_virtual: true,
    };
    let from_key = close_interaction(key_click, Some(InteractionType::Mouse));
    assert_eq!(from_key, Some(InteractionType::Keyboard));

    let unnamed_click = CloseEvent::Pointer {
        pointer_type: "",
        is_virtual: false,
    };
    let after_touch = close_interaction(unnamed_click, Some(InteractionType::Touch));
    assert_eq!(after_touch, Some(InteractionType::Touch));
    assert_eq!(
        close_interaction(unnamed_click, None),
        Some(InteractionType::Mouse)
    );
}

#[test]
fn a_mouse_event_reads_its_click_count() {
    let from_key = close_interaction(CloseEvent::Mouse { detail: 0 }, None);
    assert_eq!(from_key, Some(InteractionType::Keyboard));
    let from_mouse = close_interaction(CloseEvent::Mouse { detail: 1 }, None);
    assert_eq!(from_mouse, Some(InteractionType::Mouse));
    let after_pen = close_interaction(CloseEvent::Mouse { detail: 1 }, Some(InteractionType::Pen));
    assert_eq!(after_pen, Some(InteractionType::Pen));
}

#[test]
fn touch_and_other_events() {
    assert_eq!(
        close_interaction(CloseEvent::Touch, None),
        Some(InteractionType::Touch)
    );
    assert_eq!(
        close_interaction(CloseEvent::Other, Some(InteractionType::Mouse)),
        None
    );
}

#[test]
fn a_virtual_click_has_no_count_and_no_pointer() {
    assert!(is_virtual_click(0, ""));
    assert!(!is_virtual_click(1, ""));
    assert!(!is_virtual_click(0, "mouse"));
}

#[test]
fn a_touch_focuses_the_popup_itself() {
    assert_eq!(
        initial_focus(Some(InteractionType::Touch)),
        InitialFocus::Popup
    );
    assert_eq!(
        initial_focus(Some(InteractionType::Mouse)),
        InitialFocus::FirstTabbable
    );
    assert_eq!(
        initial_focus(Some(InteractionType::Keyboard)),
        InitialFocus::FirstTabbable
    );
    assert_eq!(initial_focus(None), InitialFocus::FirstTabbable);
}
