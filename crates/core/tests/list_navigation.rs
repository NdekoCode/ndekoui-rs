//! The highlight of menus, selects and comboboxes, as Base UI's
//! `useListNavigation` moves it.

use ndekoui_core::list_navigation::{
    FocusPlan, ListClose, ListFacts, ListKey, ListNavigator, ListOptions, ListOrientation,
    ListResponse, ListState, OpeningHighlight, PointerLeave, is_cross_orientation_close_key,
    is_cross_orientation_open_key, is_main_orientation_key, is_main_orientation_to_end_key,
};

const ENABLED: [bool; 4] = [false, false, false, false];
const ENDS_DISABLED: [bool; 5] = [true, false, false, false, true];

fn key(name: &str) -> ListKey<'_> {
    ListKey {
        key: name,
        shift: false,
        composing: false,
    }
}

fn open_list(disabled: &[bool]) -> ListState<'_> {
    ListState {
        open: true,
        disabled,
        ..ListState::default()
    }
}

fn closed_list(disabled: &[bool]) -> ListState<'_> {
    ListState {
        open: false,
        disabled,
        ..ListState::default()
    }
}

fn looping() -> ListOptions {
    ListOptions {
        loops: true,
        ..ListOptions::default()
    }
}

fn submenu() -> ListOptions {
    ListOptions {
        nested: true,
        parent_orientation: ListOrientation::Vertical,
        ..ListOptions::default()
    }
}

/// A navigator whose highlight sits on `index`.
fn navigator_on(options: &ListOptions, index: usize) -> ListNavigator {
    ListNavigator::new(options, Some(index))
}

fn highlights(index: usize) -> ListResponse {
    ListResponse {
        stops: true,
        highlight: Some(Some(index)),
        ..ListResponse::default()
    }
}

#[test]
fn the_arrows_along_the_list_are_its_main_keys() {
    assert!(is_main_orientation_key(
        "ArrowDown",
        ListOrientation::Vertical
    ));
    assert!(is_main_orientation_key(
        "ArrowUp",
        ListOrientation::Vertical
    ));
    assert!(!is_main_orientation_key(
        "ArrowLeft",
        ListOrientation::Vertical
    ));
    assert!(is_main_orientation_key(
        "ArrowRight",
        ListOrientation::Horizontal
    ));
    assert!(!is_main_orientation_key(
        "ArrowDown",
        ListOrientation::Horizontal
    ));
    assert!(is_main_orientation_key("ArrowLeft", ListOrientation::Both));
    assert!(is_main_orientation_key("ArrowUp", ListOrientation::Both));
    assert!(!is_main_orientation_key("Home", ListOrientation::Both));
}

#[test]
fn the_keys_towards_the_end_include_the_presses() {
    assert!(is_main_orientation_to_end_key(
        "ArrowDown",
        ListOrientation::Vertical,
        false
    ));
    assert!(!is_main_orientation_to_end_key(
        "ArrowUp",
        ListOrientation::Vertical,
        false
    ));
    assert!(is_main_orientation_to_end_key(
        "ArrowRight",
        ListOrientation::Horizontal,
        false
    ));
    assert!(is_main_orientation_to_end_key(
        "ArrowLeft",
        ListOrientation::Horizontal,
        true
    ));
    assert!(!is_main_orientation_to_end_key(
        "ArrowRight",
        ListOrientation::Horizontal,
        true
    ));
    assert!(is_main_orientation_to_end_key(
        "Enter",
        ListOrientation::Vertical,
        false
    ));
    assert!(is_main_orientation_to_end_key(
        " ",
        ListOrientation::Vertical,
        false
    ));
    assert!(is_main_orientation_to_end_key(
        "",
        ListOrientation::Vertical,
        false
    ));
}

#[test]
fn the_arrow_across_towards_the_reading_end_opens_a_nested_list() {
    assert!(is_cross_orientation_open_key(
        "ArrowRight",
        ListOrientation::Vertical,
        false
    ));
    assert!(is_cross_orientation_open_key(
        "ArrowLeft",
        ListOrientation::Vertical,
        true
    ));
    assert!(!is_cross_orientation_open_key(
        "ArrowLeft",
        ListOrientation::Vertical,
        false
    ));
    assert!(is_cross_orientation_open_key(
        "ArrowDown",
        ListOrientation::Horizontal,
        false
    ));
    assert!(is_cross_orientation_open_key(
        "ArrowRight",
        ListOrientation::Both,
        false
    ));
    assert!(is_cross_orientation_open_key(
        "ArrowDown",
        ListOrientation::Both,
        false
    ));
}

#[test]
fn the_arrow_back_across_closes_a_nested_list() {
    assert!(is_cross_orientation_close_key(
        "ArrowLeft",
        ListOrientation::Vertical,
        false,
        false
    ));
    assert!(is_cross_orientation_close_key(
        "ArrowRight",
        ListOrientation::Vertical,
        true,
        false
    ));
    assert!(is_cross_orientation_close_key(
        "ArrowUp",
        ListOrientation::Horizontal,
        false,
        false
    ));
    assert!(!is_cross_orientation_close_key(
        "ArrowLeft",
        ListOrientation::Both,
        false,
        false
    ));
    assert!(is_cross_orientation_close_key(
        "Escape",
        ListOrientation::Both,
        false,
        false
    ));
    assert!(is_cross_orientation_close_key(
        "Escape",
        ListOrientation::Horizontal,
        false,
        true
    ));
    assert!(!is_cross_orientation_close_key(
        "ArrowUp",
        ListOrientation::Horizontal,
        false,
        true
    ));
}

#[test]
fn an_arrow_steps_to_the_next_enabled_item() {
    let options = ListOptions::default();
    let disabled = [false, true, false];
    let mut navigator = navigator_on(&options, 0);
    let down = navigator.list_key_down(&options, key("ArrowDown"), open_list(&disabled));
    assert_eq!(down, highlights(2));
    let up = navigator.list_key_down(&options, key("ArrowUp"), open_list(&disabled));
    assert_eq!(up, highlights(0));
}

#[test]
fn a_list_that_does_not_loop_stops_at_its_ends() {
    let options = ListOptions::default();
    let mut navigator = navigator_on(&options, 3);
    let down = navigator.list_key_down(&options, key("ArrowDown"), open_list(&ENABLED));
    assert_eq!(down, highlights(3));
}

#[test]
fn a_looping_list_wraps_and_waits_a_frame_to_focus() {
    let options = looping();
    let mut navigator = navigator_on(&options, 3);
    let down = navigator.list_key_down(&options, key("ArrowDown"), open_list(&ENABLED));
    let expected = ListResponse {
        wrapped: true,
        ..highlights(0)
    };
    assert_eq!(down, expected);
    let facts = ListFacts {
        open: true,
        mounted: true,
        was_open: true,
        was_mounted: true,
        active: Some(0),
        length: 4,
        ..ListFacts::default()
    };
    let follow = navigator.follow_highlight(facts);
    let plan = FocusPlan {
        index: 0,
        now: false,
        reveals: true,
    };
    assert_eq!(follow.focuses, Some(plan));
}

#[test]
fn home_and_end_reach_the_enabled_ends() {
    let options = ListOptions::default();
    let mut navigator = navigator_on(&options, 2);
    let end = navigator.list_key_down(&options, key("End"), open_list(&ENDS_DISABLED));
    assert_eq!(end, highlights(3));
    let home = navigator.list_key_down(&options, key("Home"), open_list(&ENDS_DISABLED));
    assert_eq!(home, highlights(1));
}

#[test]
fn a_typeable_trigger_keeps_home_and_end_for_its_text() {
    let options = ListOptions {
        typeable_trigger: true,
        ..ListOptions::default()
    };
    let mut navigator = navigator_on(&options, 2);
    let home = navigator.list_key_down(&options, key("Home"), open_list(&ENABLED));
    assert_eq!(home, ListResponse::default());
}

#[test]
fn a_composing_key_or_a_closing_list_moves_nothing() {
    let options = ListOptions::default();
    let mut navigator = navigator_on(&options, 0);
    let composing = ListKey {
        composing: true,
        ..key("ArrowDown")
    };
    let composed = navigator.list_key_down(&options, composing, open_list(&ENABLED));
    assert_eq!(composed, ListResponse::default());
    let closing = ListState {
        on_popup: true,
        ..closed_list(&ENABLED)
    };
    let late = navigator.list_key_down(&options, key("ArrowDown"), closing);
    assert_eq!(late, ListResponse::default());
    assert_eq!(navigator.highlighted(), Some(0));
}

#[test]
fn the_arrow_back_closes_a_submenu() {
    let options = submenu();
    let mut navigator = navigator_on(&options, 1);
    let left = navigator.list_key_down(&options, key("ArrowLeft"), open_list(&ENABLED));
    let expected = ListResponse {
        stops: true,
        closes: Some(ListClose::Navigation),
        ..ListResponse::default()
    };
    assert_eq!(left, expected);
}

#[test]
fn a_submenu_of_a_menubar_lets_the_menubar_take_its_close_key() {
    let options = ListOptions {
        parent_orientation: ListOrientation::Horizontal,
        ..submenu()
    };
    let mut navigator = navigator_on(&options, 1);
    let left = navigator.list_key_down(&options, key("ArrowLeft"), open_list(&ENABLED));
    let expected = ListResponse {
        stops: false,
        closes: Some(ListClose::Navigation),
        ..ListResponse::default()
    };
    assert_eq!(left, expected);
}

#[test]
fn shift_tab_closes_the_list_unless_the_key_comes_from_elsewhere() {
    let options = ListOptions::default();
    let mut navigator = navigator_on(&options, 1);
    let shift_tab = ListKey {
        shift: true,
        ..key("Tab")
    };
    let closes = navigator.list_key_down(&options, shift_tab, open_list(&ENABLED));
    let expected = ListResponse {
        stops: true,
        closes: Some(ListClose::FocusOut),
        ..ListResponse::default()
    };
    assert_eq!(closes, expected);
    let from_dialog = ListState {
        from_outside_popup: true,
        ..open_list(&ENABLED)
    };
    let kept = navigator.list_key_down(&options, shift_tab, from_dialog);
    assert_eq!(kept, ListResponse::default());
}

#[test]
fn an_arrow_from_the_list_itself_enters_at_its_end() {
    let options = ListOptions::default();
    let mut navigator = ListNavigator::new(&options, None);
    let on_list = ListState {
        focus_off_items: true,
        ..open_list(&ENDS_DISABLED)
    };
    let down = navigator.list_key_down(&options, key("ArrowDown"), on_list);
    assert_eq!(down, highlights(1));
    let up = navigator.list_key_down(&options, key("ArrowUp"), on_list);
    assert_eq!(up, highlights(3));
    let shown = ListState {
        active: Some(3),
        ..on_list
    };
    let again = navigator.list_key_down(&options, key("ArrowUp"), shown);
    let expected = ListResponse {
        refocuses: true,
        ..highlights(3)
    };
    assert_eq!(again, expected);
}

#[test]
fn a_step_starts_from_the_highlight_the_list_shows() {
    let options = ListOptions::default();
    let mut navigator = navigator_on(&options, 0);
    let shown = ListState {
        active: Some(2),
        ..open_list(&ENABLED)
    };
    let down = navigator.list_key_down(&options, key("ArrowDown"), shown);
    assert_eq!(down, highlights(3));
}

#[test]
fn a_virtual_list_may_let_the_highlight_escape() {
    let options = ListOptions {
        loops: true,
        allows_escape: true,
        virtual_focus: true,
        ..ListOptions::default()
    };
    let mut navigator = navigator_on(&options, 3);
    let down = navigator.list_key_down(&options, key("ArrowDown"), open_list(&ENABLED));
    let expected = ListResponse {
        stops: true,
        highlight: Some(None),
        ..ListResponse::default()
    };
    assert_eq!(down, expected);
    assert_eq!(navigator.highlighted(), None);
}

#[test]
fn an_arrow_on_the_closed_trigger_opens_the_list_at_its_end() {
    let options = ListOptions::default();
    let mut navigator = ListNavigator::new(&options, None);
    let down = navigator.trigger_key_down(&options, key("ArrowDown"), closed_list(&ENDS_DISABLED));
    let opens = ListResponse {
        stops: true,
        opens: true,
        ..ListResponse::default()
    };
    assert_eq!(down, opens);
    let first = navigator.opening_index(&options, &ENDS_DISABLED);
    assert_eq!(first, Some(1));
    let up = navigator.trigger_key_down(&options, key("ArrowUp"), closed_list(&ENDS_DISABLED));
    assert_eq!(up, opens);
    let last = navigator.opening_index(&options, &ENDS_DISABLED);
    assert_eq!(last, Some(3));
}

#[test]
fn enter_on_the_trigger_opens_the_list_on_its_first_item() {
    let options = ListOptions::default();
    let mut navigator = ListNavigator::new(&options, None);
    let enter = navigator.trigger_key_down(&options, key("Enter"), closed_list(&ENABLED));
    assert_eq!(enter, ListResponse::default());
    let facts = ListFacts {
        open: true,
        mounted: true,
        length: 4,
        ..ListFacts::default()
    };
    let follow = navigator.follow_highlight(facts);
    assert!(follow.awaits_items);
    let first = navigator.opening_index(&options, &ENABLED);
    assert_eq!(first, Some(0));
}

#[test]
fn a_trigger_that_opens_on_no_arrow_ignores_the_arrows() {
    let options = ListOptions {
        opens_on_arrow_key_down: false,
        ..ListOptions::default()
    };
    let mut navigator = ListNavigator::new(&options, None);
    let down = navigator.trigger_key_down(&options, key("ArrowDown"), closed_list(&ENABLED));
    assert_eq!(down, ListResponse::default());
    let facts = ListFacts {
        open: true,
        mounted: true,
        length: 4,
        ..ListFacts::default()
    };
    let follow = navigator.follow_highlight(facts);
    assert!(!follow.awaits_items);
}

#[test]
fn the_trigger_of_an_open_list_steps_from_the_selected_item() {
    let options = ListOptions::default();
    let mut navigator = ListNavigator::new(&options, None);
    let selected = ListState {
        selected: Some(1),
        ..open_list(&ENABLED)
    };
    let down = navigator.trigger_key_down(&options, key("ArrowDown"), selected);
    assert_eq!(down, highlights(2));
}

#[test]
fn the_trigger_of_a_submenu_opens_it_with_the_arrow_across() {
    let options = submenu();
    let mut navigator = ListNavigator::new(&options, None);
    let right =
        navigator.trigger_key_down(&options, key("ArrowRight"), closed_list(&ENDS_DISABLED));
    let opens = ListResponse {
        stops: true,
        opens: true,
        ..ListResponse::default()
    };
    assert_eq!(right, opens);
    let open = navigator.trigger_key_down(&options, key("ArrowRight"), open_list(&ENDS_DISABLED));
    assert_eq!(open, highlights(1));
    let down = navigator.trigger_key_down(&options, key("ArrowDown"), closed_list(&ENDS_DISABLED));
    assert_eq!(down, ListResponse::default());
}

#[test]
fn a_virtual_submenu_takes_the_focus_from_its_trigger() {
    let options = ListOptions {
        virtual_focus: true,
        ..submenu()
    };
    let mut navigator = ListNavigator::new(&options, None);
    let right = navigator.trigger_key_down(&options, key("ArrowRight"), open_list(&ENABLED));
    let expected = ListResponse {
        focuses_popup: true,
        ..highlights(0)
    };
    assert_eq!(right, expected);
}

#[test]
fn a_combobox_input_hands_its_arrows_to_the_open_list() {
    let options = ListOptions {
        virtual_focus: true,
        typeable_trigger: true,
        ..ListOptions::default()
    };
    let mut navigator = navigator_on(&options, 1);
    let down = navigator.trigger_key_down(&options, key("ArrowDown"), open_list(&ENABLED));
    assert_eq!(down, highlights(2));
    let home = navigator.trigger_key_down(&options, key("Home"), open_list(&ENABLED));
    assert_eq!(home, ListResponse::default());
}

#[test]
fn a_list_opened_by_the_mouse_highlights_nothing() {
    let options = ListOptions::default();
    let mut navigator = ListNavigator::new(&options, None);
    let facts = ListFacts {
        open: true,
        mounted: true,
        length: 4,
        ..ListFacts::default()
    };
    let follow = navigator.follow_highlight(facts);
    assert!(!follow.awaits_items);
}

#[test]
fn a_virtual_click_highlights_an_item_as_the_list_opens() {
    let options = ListOptions::default();
    let mut navigator = ListNavigator::new(&options, None);
    navigator.trigger_click(&options, true);
    let facts = ListFacts {
        open: true,
        mounted: true,
        length: 4,
        ..ListFacts::default()
    };
    let follow = navigator.follow_highlight(facts);
    assert!(follow.awaits_items);
    navigator.trigger_pointer(&options, false);
    let pointer_follow = navigator.follow_highlight(facts);
    assert!(!pointer_follow.awaits_items);
    navigator.trigger_pointer(&options, true);
    let virtual_follow = navigator.follow_highlight(facts);
    assert!(virtual_follow.awaits_items);
}

#[test]
fn a_virtual_click_on_a_virtual_list_highlights_nothing() {
    let options = ListOptions {
        virtual_focus: true,
        ..ListOptions::default()
    };
    let mut navigator = ListNavigator::new(&options, None);
    navigator.trigger_click(&options, true);
    let facts = ListFacts {
        open: true,
        mounted: true,
        length: 4,
        ..ListFacts::default()
    };
    let follow = navigator.follow_highlight(facts);
    assert!(!follow.awaits_items);
}

#[test]
fn a_closed_list_forgets_its_opening_key() {
    let options = ListOptions::default();
    let mut navigator = ListNavigator::new(&options, None);
    navigator.trigger_key_down(&options, key("ArrowUp"), closed_list(&ENABLED));
    navigator.follow_open(false, OpeningHighlight::Auto);
    let first = navigator.opening_index(&options, &ENABLED);
    assert_eq!(first, Some(0));
}

#[test]
fn a_list_shown_on_a_selection_highlights_and_reveals_it() {
    let options = ListOptions::default();
    let mut navigator = ListNavigator::new(&options, None);
    let shown = navigator.list_shown(Some(2));
    assert_eq!(shown, Some(Some(2)));
    let facts = ListFacts {
        open: true,
        mounted: true,
        active: Some(2),
        selected: Some(2),
        length: 4,
        ..ListFacts::default()
    };
    let follow = navigator.follow_highlight(facts);
    let plan = FocusPlan {
        index: 2,
        now: false,
        reveals: true,
    };
    assert_eq!(follow.focuses, Some(plan));
    let never = ListOptions {
        opening_highlight: OpeningHighlight::Never,
        ..ListOptions::default()
    };
    let mut quiet = ListNavigator::new(&never, None);
    let unshown = quiet.list_shown(Some(2));
    assert_eq!(unshown, None);
    assert_eq!(quiet.highlighted(), Some(2));
}

#[test]
fn a_hidden_list_clears_its_highlight() {
    let options = ListOptions::default();
    let mut navigator = navigator_on(&options, 2);
    navigator.list_hidden();
    assert_eq!(navigator.highlighted(), None);
}

#[test]
fn a_list_that_loses_its_highlight_drops_the_queued_focus() {
    let options = ListOptions::default();
    let mut navigator = navigator_on(&options, 2);
    let facts = ListFacts {
        open: true,
        mounted: true,
        was_open: true,
        was_mounted: true,
        length: 4,
        ..ListFacts::default()
    };
    let follow = navigator.follow_highlight(facts);
    assert!(follow.cancels_focus);
    assert!(!follow.awaits_items);
    assert_eq!(navigator.highlighted(), None);
}

#[test]
fn the_item_under_the_pointer_takes_the_highlight() {
    let options = ListOptions::default();
    let mut navigator = ListNavigator::new(&options, None);
    let hover = navigator.item_mouse_move(2, open_list(&ENABLED), true);
    assert_eq!(hover, Some(Some(2)));
    let shown = ListState {
        active: Some(2),
        ..open_list(&ENABLED)
    };
    let again = navigator.item_mouse_move(2, shown, true);
    assert_eq!(again, None);
    let ignored = navigator.item_mouse_move(1, open_list(&ENABLED), false);
    assert_eq!(ignored, None);
    let closed = navigator.item_focus(1, closed_list(&ENABLED));
    assert_eq!(closed, None);
    let focused = navigator.item_focus(1, open_list(&ENABLED));
    assert_eq!(focused, Some(Some(1)));
}

#[test]
fn the_pointer_leaving_the_items_clears_the_highlight() {
    let options = ListOptions::default();
    let mut navigator = navigator_on(&options, 1);
    let leave = PointerLeave {
        open: true,
        touch: false,
        to_item: false,
        highlights_on_hover: true,
        resets: true,
    };
    let to_item = PointerLeave {
        to_item: true,
        ..leave
    };
    assert!(!navigator.item_pointer_leave(to_item));
    let finger = PointerLeave {
        touch: true,
        ..leave
    };
    assert!(!navigator.item_pointer_leave(finger));
    assert!(navigator.item_pointer_leave(leave));
    assert_eq!(navigator.highlighted(), None);
}

#[test]
fn a_key_press_ends_the_pointer_modality_until_the_pointer_moves() {
    let options = ListOptions::default();
    let mut navigator = navigator_on(&options, 1);
    navigator.list_key_down(&options, key("ArrowDown"), open_list(&ENABLED));
    assert!(!navigator.is_pointer_modality());
    let leave = PointerLeave {
        open: true,
        highlights_on_hover: true,
        resets: true,
        ..PointerLeave::default()
    };
    assert!(!navigator.item_pointer_leave(leave));
    navigator.popup_pointer_move();
    assert!(navigator.is_pointer_modality());
}

#[test]
fn the_focused_trigger_of_an_open_list_clears_the_highlight() {
    let options = ListOptions::default();
    let mut navigator = navigator_on(&options, 1);
    let cleared = navigator.trigger_focus(&options, true);
    assert_eq!(cleared, Some(None));
    let virtual_options = ListOptions {
        virtual_focus: true,
        ..ListOptions::default()
    };
    let kept = navigator.trigger_focus(&virtual_options, true);
    assert_eq!(kept, None);
}
