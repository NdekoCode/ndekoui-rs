use crate::popup::OpenChangeReason;

const CLICK: &str = "click";
const DISMISS: &str = "dismiss";
const FOCUSED: i32 = 0;
const UNFOCUSED: i32 = -1;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MenuInstant {
    Click,
    Dismiss,
}

impl MenuInstant {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Click => CLICK,
            Self::Dismiss => DISMISS,
        }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum MenuLevel {
    #[default]
    Root,
    Submenu,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct MenuOpenState {
    pub open: bool,
    pub reason: Option<OpenChangeReason>,
    pub keyboard_open: bool,
    pub instant: Option<MenuInstant>,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct MenuChange {
    pub open: bool,
    pub reason: Option<OpenChangeReason>,
    pub click_count: Option<i32>,
    pub from_active_trigger: bool,
}

pub fn is_keyboard_click(reason: Option<OpenChangeReason>, click_count: Option<i32>) -> bool {
    let is_trigger_press = reason == Some(OpenChangeReason::TriggerPress);
    let is_item_press = reason == Some(OpenChangeReason::ItemPress);
    let is_press = is_trigger_press || is_item_press;
    let has_no_count = click_count == Some(0);
    is_press && has_no_count
}

pub fn is_keyboard_open(reason: Option<OpenChangeReason>, click_count: Option<i32>) -> bool {
    let is_list_navigation = reason == Some(OpenChangeReason::ListNavigation);
    let is_key_press = is_keyboard_click(reason, click_count);
    is_list_navigation || is_key_press
}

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

pub const VIEWPORT_WIDTH_TOLERANCE: f64 = 20.0;

pub fn touch_open_locks_scroll(viewport_width: f64, popup_width: f64) -> bool {
    let has_viewport = viewport_width > 0.0;
    let has_popup = popup_width > 0.0;
    let narrowest = viewport_width - VIEWPORT_WIDTH_TOLERANCE;
    let fills_viewport = popup_width >= narrowest;
    let is_measured = has_viewport && has_popup;
    is_measured && fills_viewport
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct TreeNode {
    pub id: u32,
    pub parent: Option<u32>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct OpenNotice {
    pub open: bool,
    pub node: TreeNode,
    pub reason: Option<OpenChangeReason>,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct NoticeReaction {
    pub stops_hover_close: bool,
    pub closes: Option<OpenChangeReason>,
}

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

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ItemHover {
    pub menu: u32,
    pub is_other_item: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum HoverReaction {
    Ignore,
    Close,
    StartCloseTimer(u32),
    ClearCloseTimer,
}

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

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct PressRelease {
    pub on_trigger: bool,
    pub in_positioner: bool,
    pub in_tree: bool,
    pub within_trigger_bounds: bool,
}

pub fn release_cancels_open(release: PressRelease) -> bool {
    let on_menu = release.on_trigger || release.in_positioner;
    let near_trigger = release.in_tree || release.within_trigger_bounds;
    let stays = on_menu || near_trigger;
    !stays
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct TriggerPress {
    pub open: bool,
    pub on_active_trigger: bool,
    pub toggles: bool,
    pub sticks_if_open: bool,
    pub opened_by_press: Option<bool>,
}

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

pub fn item_tab_index(open: bool, highlighted: bool, virtual_focus: bool) -> i32 {
    let holds_focus = open && highlighted;
    let takes_tab = holds_focus && !virtual_focus;
    if takes_tab {
        return FOCUSED;
    }
    UNFOCUSED
}

pub fn submenu_trigger_tab_index(open: bool, highlighted: bool, parent_virtual_focus: bool) -> i32 {
    let is_current = open || highlighted;
    let takes_tab = is_current && !parent_virtual_focus;
    if takes_tab {
        return FOCUSED;
    }
    UNFOCUSED
}
