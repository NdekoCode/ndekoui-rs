//! The open and close decisions of a menu, as Base UI's menu parts make
//! them.

use ndekoui_core::menu::{
    HoverReaction, ItemHover, MenuChange, MenuInstant, MenuLevel, MenuOpenState, OpenNotice,
    PressRelease, TreeNode, TriggerPress, draws_backdrop, is_keyboard_open, item_tab_index,
    locks_scroll, open_change, press_opens, react_to_item_hover, react_to_notice,
    release_cancels_open, submenu_trigger_tab_index, touch_open_locks_scroll,
};
use ndekoui_core::popup::OpenChangeReason;

fn closed() -> MenuOpenState {
    MenuOpenState::default()
}

fn opened_by(reason: OpenChangeReason) -> MenuOpenState {
    MenuOpenState {
        open: true,
        reason: Some(reason),
        ..MenuOpenState::default()
    }
}

fn change(open: bool, reason: OpenChangeReason, click_count: Option<i32>) -> MenuChange {
    MenuChange {
        open,
        reason: Some(reason),
        click_count,
        from_active_trigger: true,
    }
}

#[test]
fn a_mouse_press_opens_without_the_keyboard_flag() {
    let next = open_change(
        closed(),
        change(true, OpenChangeReason::TriggerPress, Some(1)),
    );
    let expected = MenuOpenState {
        open: true,
        reason: Some(OpenChangeReason::TriggerPress),
        keyboard_open: false,
        instant: None,
    };
    assert_eq!(next, Some(expected));
}

#[test]
fn enter_on_the_trigger_opens_from_the_keyboard_at_once() {
    let next = open_change(
        closed(),
        change(true, OpenChangeReason::TriggerPress, Some(0)),
    );
    let next = next.expect("the menu opens");
    assert!(next.keyboard_open);
    assert_eq!(next.instant, Some(MenuInstant::Click));
    assert_eq!(next.instant.map(MenuInstant::as_str), Some("click"));
}

#[test]
fn an_arrow_key_opens_from_the_keyboard_with_its_animation() {
    let next = open_change(
        closed(),
        change(true, OpenChangeReason::ListNavigation, None),
    );
    let next = next.expect("the menu opens");
    assert!(next.keyboard_open);
    assert_eq!(next.instant, None);
}

#[test]
fn escape_and_a_change_without_reason_close_at_once() {
    let open = opened_by(OpenChangeReason::TriggerPress);
    let escape = open_change(open, change(false, OpenChangeReason::EscapeKey, None));
    let escape = escape.expect("the menu closes");
    assert_eq!(escape.instant, Some(MenuInstant::Dismiss));
    assert_eq!(escape.instant.map(MenuInstant::as_str), Some("dismiss"));
    let silent = MenuChange {
        open: false,
        reason: None,
        click_count: None,
        from_active_trigger: true,
    };
    let silent = open_change(open, silent).expect("the menu closes");
    assert_eq!(silent.instant, Some(MenuInstant::Dismiss));
    assert!(!silent.keyboard_open);
}

#[test]
fn an_item_pressed_with_a_key_closes_at_once() {
    let open = opened_by(OpenChangeReason::TriggerPress);
    let next = open_change(open, change(false, OpenChangeReason::ItemPress, Some(0)));
    let next = next.expect("the menu closes");
    assert_eq!(next.instant, Some(MenuInstant::Click));
    assert!(!next.keyboard_open);
}

#[test]
fn an_outside_press_closes_with_its_animation() {
    let open = opened_by(OpenChangeReason::TriggerPress);
    let next = open_change(open, change(false, OpenChangeReason::OutsidePress, Some(1)));
    let next = next.expect("the menu closes");
    assert_eq!(next.instant, None);
    assert_eq!(next.reason, Some(OpenChangeReason::OutsidePress));
}

#[test]
fn a_closed_menu_ignores_a_close() {
    let next = open_change(closed(), change(false, OpenChangeReason::EscapeKey, None));
    assert_eq!(next, None);
}

#[test]
fn the_same_change_from_the_same_trigger_is_ignored() {
    let open = opened_by(OpenChangeReason::TriggerPress);
    let again = change(true, OpenChangeReason::TriggerPress, Some(1));
    assert_eq!(open_change(open, again), None);
    let other_trigger = MenuChange {
        from_active_trigger: false,
        ..again
    };
    assert!(open_change(open, other_trigger).is_some());
    let other_reason = change(true, OpenChangeReason::ListNavigation, None);
    assert!(open_change(open, other_reason).is_some());
}

#[test]
fn keyboard_opens_are_arrows_and_key_presses() {
    let arrow = is_keyboard_open(Some(OpenChangeReason::ListNavigation), None);
    assert!(arrow);
    let enter = is_keyboard_open(Some(OpenChangeReason::TriggerPress), Some(0));
    assert!(enter);
    let click = is_keyboard_open(Some(OpenChangeReason::TriggerPress), Some(1));
    assert!(!click);
    let hover = is_keyboard_open(Some(OpenChangeReason::TriggerHover), Some(0));
    assert!(!hover);
}

#[test]
fn a_modal_root_menu_draws_its_backdrop_unless_hovering_opened_it() {
    let press = Some(OpenChangeReason::TriggerPress);
    let hover = Some(OpenChangeReason::TriggerHover);
    assert!(draws_backdrop(MenuLevel::Root, true, true, press));
    assert!(!draws_backdrop(MenuLevel::Root, false, true, press));
    assert!(!draws_backdrop(MenuLevel::Root, true, false, press));
    assert!(!draws_backdrop(MenuLevel::Root, true, true, hover));
    assert!(!draws_backdrop(MenuLevel::Submenu, true, true, press));
}

#[test]
fn a_modal_root_menu_locks_the_scroll_while_open() {
    let press = Some(OpenChangeReason::TriggerPress);
    let hover = Some(OpenChangeReason::TriggerHover);
    assert!(locks_scroll(MenuLevel::Root, true, true, press));
    assert!(!locks_scroll(MenuLevel::Root, false, true, press));
    assert!(!locks_scroll(MenuLevel::Root, true, false, press));
    assert!(!locks_scroll(MenuLevel::Root, true, true, hover));
    assert!(!locks_scroll(MenuLevel::Submenu, true, true, press));
}

#[test]
fn a_finger_locks_the_scroll_only_for_a_viewport_wide_popup() {
    assert!(touch_open_locks_scroll(375.0, 360.0));
    assert!(touch_open_locks_scroll(375.0, 355.0));
    assert!(!touch_open_locks_scroll(375.0, 354.0));
    assert!(!touch_open_locks_scroll(375.0, 0.0));
    assert!(!touch_open_locks_scroll(0.0, 200.0));
}

const ROOT: TreeNode = TreeNode {
    id: 1,
    parent: None,
};

const SUBMENU: TreeNode = TreeNode {
    id: 2,
    parent: Some(1),
};

const SIBLING: TreeNode = TreeNode {
    id: 3,
    parent: Some(1),
};

fn notice(open: bool, node: TreeNode, reason: Option<OpenChangeReason>) -> OpenNotice {
    OpenNotice { open, node, reason }
}

#[test]
fn an_opening_submenu_keeps_its_parent_open_under_the_pointer() {
    let opened = notice(true, SUBMENU, Some(OpenChangeReason::TriggerHover));
    let reaction = react_to_notice(ROOT, opened);
    assert!(reaction.stops_hover_close);
    assert_eq!(reaction.closes, None);
}

#[test]
fn an_opening_submenu_closes_its_open_sibling() {
    let opened = notice(true, SIBLING, Some(OpenChangeReason::TriggerHover));
    let reaction = react_to_notice(SUBMENU, opened);
    assert_eq!(reaction.closes, Some(OpenChangeReason::SiblingOpen));
    assert!(!reaction.stops_hover_close);
    let own = react_to_notice(SUBMENU, notice(true, SUBMENU, None));
    assert_eq!(own.closes, None);
}

#[test]
fn a_closing_menu_closes_its_submenus_with_its_reason() {
    let closed = notice(false, ROOT, Some(OpenChangeReason::ItemPress));
    let reaction = react_to_notice(SUBMENU, closed);
    assert_eq!(reaction.closes, Some(OpenChangeReason::ItemPress));
    let silent = notice(false, ROOT, None);
    let reaction = react_to_notice(SUBMENU, silent);
    assert_eq!(reaction.closes, Some(OpenChangeReason::SiblingOpen));
    let sibling_closed = notice(false, SIBLING, None);
    assert_eq!(react_to_notice(SUBMENU, sibling_closed).closes, None);
    assert_eq!(react_to_notice(ROOT, closed).closes, None);
}

fn hover_over(is_other_item: bool) -> ItemHover {
    ItemHover {
        menu: ROOT.id,
        is_other_item,
    }
}

#[test]
fn another_item_of_the_parent_closes_an_open_submenu() {
    let reaction = react_to_item_hover(SUBMENU, true, hover_over(true), 0, false);
    assert_eq!(reaction, HoverReaction::Close);
}

#[test]
fn a_close_delay_closes_the_submenu_later() {
    let reaction = react_to_item_hover(SUBMENU, true, hover_over(true), 150, false);
    assert_eq!(reaction, HoverReaction::StartCloseTimer(150));
    let running = react_to_item_hover(SUBMENU, true, hover_over(true), 150, true);
    assert_eq!(running, HoverReaction::Ignore);
}

#[test]
fn the_pointer_back_on_the_trigger_keeps_the_submenu() {
    let reaction = react_to_item_hover(SUBMENU, true, hover_over(false), 150, true);
    assert_eq!(reaction, HoverReaction::ClearCloseTimer);
}

#[test]
fn items_of_other_menus_and_closed_submenus_are_ignored() {
    let closed = react_to_item_hover(SUBMENU, false, hover_over(true), 0, false);
    assert_eq!(closed, HoverReaction::Ignore);
    let own_items = ItemHover {
        menu: SUBMENU.id,
        is_other_item: true,
    };
    let own = react_to_item_hover(SUBMENU, true, own_items, 0, false);
    assert_eq!(own, HoverReaction::Ignore);
    let root = react_to_item_hover(ROOT, true, hover_over(true), 0, false);
    assert_eq!(root, HoverReaction::Ignore);
}

#[test]
fn a_release_far_from_the_trigger_cancels_the_open() {
    let away = PressRelease::default();
    assert!(release_cancels_open(away));
    let on_trigger = PressRelease {
        on_trigger: true,
        ..away
    };
    assert!(!release_cancels_open(on_trigger));
    let in_menu = PressRelease {
        in_positioner: true,
        ..away
    };
    assert!(!release_cancels_open(in_menu));
    let in_tree = PressRelease {
        in_tree: true,
        ..away
    };
    assert!(!release_cancels_open(in_tree));
    let in_bounds = PressRelease {
        within_trigger_bounds: true,
        ..away
    };
    assert!(!release_cancels_open(in_bounds));
}

fn pressed(open: bool) -> TriggerPress {
    TriggerPress {
        open,
        on_active_trigger: true,
        toggles: true,
        sticks_if_open: false,
        opened_by_press: Some(true),
    }
}

#[test]
fn a_press_toggles_the_menu() {
    assert!(press_opens(pressed(false)));
    assert!(!press_opens(pressed(true)));
}

#[test]
fn a_press_on_another_trigger_or_without_toggle_keeps_it_open() {
    let other = TriggerPress {
        on_active_trigger: false,
        ..pressed(true)
    };
    assert!(press_opens(other));
    let no_toggle = TriggerPress {
        toggles: false,
        ..pressed(true)
    };
    assert!(press_opens(no_toggle));
}

#[test]
fn a_press_keeps_a_sticky_menu_that_hovering_opened() {
    let hovered = TriggerPress {
        sticks_if_open: true,
        opened_by_press: Some(false),
        ..pressed(true)
    };
    assert!(press_opens(hovered));
    let pressed_open = TriggerPress {
        sticks_if_open: true,
        ..pressed(true)
    };
    assert!(!press_opens(pressed_open));
    let no_event = TriggerPress {
        sticks_if_open: true,
        opened_by_press: None,
        ..pressed(true)
    };
    assert!(!press_opens(no_event));
}

#[test]
fn the_highlighted_item_of_an_open_menu_takes_the_tab_stop() {
    assert_eq!(item_tab_index(true, true, false), 0);
    assert_eq!(item_tab_index(true, false, false), -1);
    assert_eq!(item_tab_index(false, true, false), -1);
    assert_eq!(item_tab_index(true, true, true), -1);
}

#[test]
fn a_submenu_trigger_takes_the_tab_stop_while_open_or_highlighted() {
    assert_eq!(submenu_trigger_tab_index(true, false, false), 0);
    assert_eq!(submenu_trigger_tab_index(false, true, false), 0);
    assert_eq!(submenu_trigger_tab_index(false, false, false), -1);
    assert_eq!(submenu_trigger_tab_index(true, true, true), -1);
}
