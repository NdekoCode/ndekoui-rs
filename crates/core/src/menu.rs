//! The open and close decisions of Base UI 1.9.0's menus, without a DOM:
//! which changes a menu takes, whether it skips its animation, when it
//! draws its backdrop and locks the page, what a menu does as another one
//! of its tree opens or closes or as the pointer moves over an item of its
//! parent, and when a press on its trigger opens or closes it.
//!
//! Each flavour's menu parts keep the state these answers return, and the
//! highlight beside it in `list_navigation` and `typeahead`.

use crate::popup::OpenChangeReason;

const CLICK: &str = "click";
const DISMISS: &str = "dismiss";
const FOCUSED: i32 = 0;
const UNFOCUSED: i32 = -1;

/// Why a menu skips the animation of an open or a close, Base UI's
/// `instantType`, drawn as `data-instant`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MenuInstant {
    /// A key or assistive technology pressed the trigger or an item.
    Click,
    /// Escape closed the menu, or a change with no reason.
    Dismiss,
}

impl MenuInstant {
    /// The value of `data-instant`.
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Click => CLICK,
            Self::Dismiss => DISMISS,
        }
    }
}

/// Where a menu sits in its tree.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum MenuLevel {
    /// A menu a trigger outside any menu opens.
    #[default]
    Root,
    /// A submenu an item of another menu opens.
    Submenu,
}

/// The open state a menu keeps.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct MenuOpenState {
    /// Whether the menu is open.
    pub open: bool,
    /// Why it last opened or closed, Base UI's `lastOpenChangeReason`.
    pub reason: Option<OpenChangeReason>,
    /// Whether the keyboard opened it, which puts the focus on its first
    /// item.
    pub keyboard_open: bool,
    /// Whether the change skips the animation, and why.
    pub instant: Option<MenuInstant>,
}

/// A change of the open state someone asked for.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct MenuChange {
    /// Whether the menu opens.
    pub open: bool,
    /// Why.
    pub reason: Option<OpenChangeReason>,
    /// The `detail` of the click that asked for it: 0 for a click from a
    /// key or assistive technology, none for an event that is no click.
    pub click_count: Option<i32>,
    /// Whether it comes from the trigger that opened the menu.
    pub from_active_trigger: bool,
}

/// Whether a press of the trigger or an item came from a key or assistive
/// technology, as Base UI's `isKeyboardClick` reads its click count.
pub fn is_keyboard_click(reason: Option<OpenChangeReason>, click_count: Option<i32>) -> bool {
    let is_trigger_press = reason == Some(OpenChangeReason::TriggerPress);
    let is_item_press = reason == Some(OpenChangeReason::ItemPress);
    let is_press = is_trigger_press || is_item_press;
    let has_no_count = click_count == Some(0);
    is_press && has_no_count
}

/// Whether a menu opens from the keyboard, Base UI's `isKeyboardOpen`: an
/// arrow key, or Enter or Space pressing the trigger.
pub fn is_keyboard_open(reason: Option<OpenChangeReason>, click_count: Option<i32>) -> bool {
    let is_list_navigation = reason == Some(OpenChangeReason::ListNavigation);
    let is_key_press = is_keyboard_click(reason, click_count);
    is_list_navigation || is_key_press
}

/// The state a menu takes for `change`, as Base UI's `MenuRoot` sets it,
/// or none when the menu ignores the change: a close of a closed menu, or
/// the same change again from the same trigger.
pub fn open_change(current: MenuOpenState, change: MenuChange) -> Option<MenuOpenState> {
    let closes_closed = !change.open && !current.open;
    if closes_closed {
        return None;
    }
    let keeps_state = current.open == change.open;
    let keeps_reason = current.reason == change.reason;
    let repeats = keeps_state && keeps_reason && change.from_active_trigger;
    if repeats {
        return None;
    }
    let opens_from_keys = is_keyboard_open(change.reason, change.click_count);
    let keyboard_open = change.open && opens_from_keys;
    let instant = instant_of(change);
    Some(MenuOpenState {
        open: change.open,
        reason: change.reason,
        keyboard_open,
        instant,
    })
}

/// Whether a change skips the animation: a press from a key, or a close
/// by Escape or with no reason.
fn instant_of(change: MenuChange) -> Option<MenuInstant> {
    let is_key_press = is_keyboard_click(change.reason, change.click_count);
    if is_key_press {
        return Some(MenuInstant::Click);
    }
    let is_escape = change.reason == Some(OpenChangeReason::EscapeKey);
    let has_no_reason = change.reason.is_none();
    let is_dismissed = is_escape || has_no_reason;
    let is_dismiss_close = !change.open && is_dismissed;
    if is_dismiss_close {
        return Some(MenuInstant::Dismiss);
    }
    None
}

/// Whether a menu draws the transparent backdrop that catches presses
/// outside it: a modal root menu in the page, unless hovering opened it.
pub fn draws_backdrop(
    level: MenuLevel,
    mounted: bool,
    modal: bool,
    reason: Option<OpenChangeReason>,
) -> bool {
    let is_root = level == MenuLevel::Root;
    let is_hover_open = reason == Some(OpenChangeReason::TriggerHover);
    let is_modal_root = is_root && modal;
    let is_pressed_open = is_modal_root && !is_hover_open;
    mounted && is_pressed_open
}

/// Whether a menu locks the page's scroll: an open modal root menu, unless
/// hovering opened it. A menu a finger opened locks it only when it is as
/// wide as the viewport, so a swipe beside it still scrolls.
pub fn locks_scroll(
    level: MenuLevel,
    open: bool,
    modal: bool,
    reason: Option<OpenChangeReason>,
) -> bool {
    let is_root = level == MenuLevel::Root;
    let is_hover_open = reason == Some(OpenChangeReason::TriggerHover);
    let is_modal_root = is_root && modal;
    let is_pressed_open = is_modal_root && !is_hover_open;
    open && is_pressed_open
}

/// The widest gutter, in pixels, a popup a finger opened may leave around
/// it and still count as wide as the viewport, so it locks the scroll.
pub const VIEWPORT_WIDTH_TOLERANCE: f64 = 20.0;

/// Whether a popup a finger opened locks the scroll: when it fills the
/// viewport's width but for `VIEWPORT_WIDTH_TOLERANCE`.
pub fn touch_open_locks_scroll(viewport_width: f64, popup_width: f64) -> bool {
    let has_viewport = viewport_width > 0.0;
    let has_popup = popup_width > 0.0;
    let narrowest = viewport_width - VIEWPORT_WIDTH_TOLERANCE;
    let fills_viewport = popup_width >= narrowest;
    let is_measured = has_viewport && has_popup;
    is_measured && fills_viewport
}

/// A menu's place in its tree: its own number and its parent's.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct TreeNode {
    /// The menu's number in the tree.
    pub id: u32,
    /// The number of the menu it opens from, none for the root.
    pub parent: Option<u32>,
}

/// What a menu tells its tree each time it opens or closes, Base UI's
/// `menuopenchange` event.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct OpenNotice {
    /// Whether the menu is open now.
    pub open: bool,
    /// The menu that changed.
    pub node: TreeNode,
    /// Why it changed.
    pub reason: Option<OpenChangeReason>,
}

/// What another menu's notice asks of a menu.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct NoticeReaction {
    /// Its submenu opened: the pointer leaving it no longer closes it.
    pub stops_hover_close: bool,
    /// Close, for this reason: a sibling submenu opened, or the parent
    /// closed.
    pub closes: Option<OpenChangeReason>,
}

/// What `notice` asks of the menu `me`, as Base UI's `MenuPositioner`
/// follows its tree: a submenu that opens keeps its parent open under the
/// pointer and closes its open siblings, and a menu that closes closes its
/// submenus with its own reason.
pub fn react_to_notice(me: TreeNode, notice: OpenNotice) -> NoticeReaction {
    let mut reaction = NoticeReaction::default();
    if notice.open {
        let is_my_child = notice.node.parent == Some(me.id);
        reaction.stops_hover_close = is_my_child;
        let is_other = notice.node.id != me.id;
        let shares_parent = notice.node.parent == me.parent;
        let is_sibling = is_other && shares_parent;
        if is_sibling {
            reaction.closes = Some(OpenChangeReason::SiblingOpen);
        }
        return reaction;
    }
    let Some(parent) = me.parent else {
        return reaction;
    };
    let is_parent = notice.node.id == parent;
    if is_parent {
        let reason = notice.reason.unwrap_or(OpenChangeReason::SiblingOpen);
        reaction.closes = Some(reason);
    }
    reaction
}

/// The pointer moving over an item of a menu, Base UI's `itemhover` event.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ItemHover {
    /// The menu that holds the item.
    pub menu: u32,
    /// Whether the item is another than the trigger of the submenu that
    /// reads the event.
    pub is_other_item: bool,
}

/// What an item hover asks of a submenu.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum HoverReaction {
    /// Nothing.
    Ignore,
    /// Close now: the pointer moved to another item of the parent.
    Close,
    /// Close after the submenu's close delay, unless the timer runs
    /// already.
    StartCloseTimer(u32),
    /// The pointer is back on the trigger: stop the close timer.
    ClearCloseTimer,
}

/// What `hover` asks of the open submenu `me`, whose close delay is
/// `close_delay` milliseconds: the pointer on another item of its parent
/// closes it, the pointer back on its trigger keeps it.
pub fn react_to_item_hover(
    me: TreeNode,
    open: bool,
    hover: ItemHover,
    close_delay: u32,
    timer_runs: bool,
) -> HoverReaction {
    let in_parent = me.parent == Some(hover.menu);
    let concerns_me = open && in_parent;
    if !concerns_me {
        return HoverReaction::Ignore;
    }
    if !hover.is_other_item {
        return HoverReaction::ClearCloseTimer;
    }
    let waits = close_delay > 0;
    if !waits {
        return HoverReaction::Close;
    }
    if timer_runs {
        return HoverReaction::Ignore;
    }
    HoverReaction::StartCloseTimer(close_delay)
}

/// Where a mouse button pressed on a closed menu's trigger came up.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct PressRelease {
    /// On the trigger, or inside it.
    pub on_trigger: bool,
    /// Inside the menu's positioner.
    pub in_positioner: bool,
    /// Inside another popup of the same menu tree.
    pub in_tree: bool,
    /// Within the trigger's box, whatever the element there.
    pub within_trigger_bounds: bool,
}

/// Whether a release away from the trigger closes the menu the press
/// opened, Base UI's `cancel-open`: a drag from the trigger to empty space.
pub fn release_cancels_open(release: PressRelease) -> bool {
    let on_menu = release.on_trigger || release.in_positioner;
    let near_trigger = release.in_tree || release.within_trigger_bounds;
    let stays = on_menu || near_trigger;
    !stays
}

/// What a press on a trigger reads, as Floating UI's `useClick` reads it.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct TriggerPress {
    /// Whether the popup is open.
    pub open: bool,
    /// Whether the press is on the trigger that opened the popup.
    pub on_active_trigger: bool,
    /// Whether a press on an open popup's trigger closes it.
    pub toggles: bool,
    /// Whether a popup that hovering opened stays open on a press.
    pub sticks_if_open: bool,
    /// Whether a press opened the popup, when an event did.
    pub opened_by_press: Option<bool>,
}

/// Whether the popup is open after `press`: a closed popup opens, a press
/// on another trigger keeps it open, and an open popup closes, unless it
/// does not toggle or hovering opened it and it sticks.
pub fn press_opens(press: TriggerPress) -> bool {
    if !press.open {
        return true;
    }
    if !press.on_active_trigger {
        return true;
    }
    if !press.toggles {
        return true;
    }
    let Some(opened_by_press) = press.opened_by_press else {
        return false;
    };
    if press.sticks_if_open {
        return !opened_by_press;
    }
    false
}

/// The `tabindex` of an item: 0 while its open menu highlights it, so the
/// Tab key leaves from it, else -1. Under virtual focus, -1.
pub fn item_tab_index(open: bool, highlighted: bool, virtual_focus: bool) -> i32 {
    let holds_focus = open && highlighted;
    let takes_tab = holds_focus && !virtual_focus;
    if takes_tab {
        return FOCUSED;
    }
    UNFOCUSED
}

/// The `tabindex` of a submenu's trigger: 0 while its submenu is open or
/// its menu highlights it, else -1. Under its parent's virtual focus, -1.
pub fn submenu_trigger_tab_index(open: bool, highlighted: bool, parent_virtual_focus: bool) -> i32 {
    let is_current = open || highlighted;
    let takes_tab = is_current && !parent_virtual_focus;
    if takes_tab {
        return FOCUSED;
    }
    UNFOCUSED
}
