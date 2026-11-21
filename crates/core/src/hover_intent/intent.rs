//! The hover state of one popup and its triggers, as Base UI's
//! `useHoverReferenceInteraction` and `useHoverFloatingInteraction` keep it
//! in their shared `HoverInteraction`.

use super::safe_polygon::{PolygonMove, PolygonVerdict, SafePolygon};
use crate::dismiss::PointerKind;
use crate::position::PhysicalSide;

/// The number a flavour gives each trigger of one popup.
pub type TriggerId = u32;

/// How hover opens and closes a popup, read again on each event, since
/// Base UI reads its `delay` and `restMs` functions at that moment.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct HoverSettings {
    /// Only a mouse or a pen opens the popup (`mouseOnly`).
    pub mouse_only: bool,
    /// Milliseconds from entering a trigger to opening (`delay.open`), 0
    /// for none.
    pub open_delay: u32,
    /// Milliseconds from leaving the trigger to closing (`delay.close`), 0
    /// for none.
    pub close_delay: u32,
    /// Milliseconds the pointer must rest on a trigger before the popup
    /// opens (`restMs`), 0 for none.
    pub rest_ms: u32,
    /// The popup stays open while the pointer travels from the trigger to
    /// it (`handleClose: safePolygon()`).
    pub safe_polygon: bool,
    /// While the popup is open from a hover, only its trigger and the popup
    /// take the pointer (`safePolygon({ blockPointerEvents: true })`).
    pub block_pointer_events: bool,
    /// Milliseconds from leaving the popup to closing (the popup's
    /// `closeDelay`), 0 for none.
    pub popup_close_delay: u32,
}

/// The popup as the hover reads it when an event arrives.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct PopupState {
    /// The popup is open.
    pub is_open: bool,
    /// The trigger the popup belongs to: set when it opens, kept until its
    /// exit animation ends.
    pub trigger: Option<TriggerId>,
    /// The popup plays its exit animation.
    pub is_closing: bool,
    /// The popup's element is in the page.
    pub is_mounted: bool,
    /// A popup nested in this one is open (Base UI's floating tree).
    pub has_open_child: bool,
}

/// What opened the popup, as the hover reads Base UI's `openEvent`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum OpenedWith {
    /// A mouse event other than `mousedown`: the pointer entered or rested
    /// on a trigger.
    Hover,
    /// A `click` or a `mousedown`.
    Press,
    /// A `keydown` or a `keyup`.
    Key,
    /// Anything else, such as focus.
    Other,
}

/// A timer the flavour runs for the hover.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum HoverTimer {
    /// The open or close delay (`openChangeTimeout`).
    Change,
    /// The rest on a trigger (`restTimeout`).
    Rest,
    /// The time the pointer may spend in the safe polygon.
    Polygon,
}

/// One step the flavour takes, in the order the hover gives them.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum HoverAction {
    /// Opens the popup on this trigger, for a hover (`trigger-hover`).
    Open(TriggerId),
    /// Closes the popup, for a hover (`trigger-hover`).
    Close,
    /// Starts the timer for this many milliseconds, replacing a running
    /// one. When it ends, the flavour calls [`HoverIntent::timer_ended`].
    StartTimer(HoverTimer, u32),
    /// Stops the timer.
    ClearTimer(HoverTimer),
    /// Starts handing every pointer move over the page to
    /// [`HoverIntent::pointer_moved`], measured against the trigger
    /// [`HoverIntent::polygon_trigger`] names.
    FollowPointer,
    /// Stops it.
    StopFollowingPointer,
    /// Makes a scope ignore the pointer, except on this trigger and on the
    /// popup (`pointer-events: none`, then `auto`), undoing a previous
    /// block of this popup first.
    BlockPointerEvents(TriggerId, BlockScope),
    /// Gives the pointer back to the elements the last
    /// [`HoverAction::BlockPointerEvents`] changed.
    UnblockPointerEvents,
}

/// Which element a pointer block covers when the flavour is given none.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BlockScope {
    /// A trigger's block: the page's body.
    Page,
    /// The open popup's block: the scope of the block in place, else the
    /// popup this one is nested in, else the root owner around the trigger
    /// (`[data-rootownerid]`), else the page's body.
    Tree,
}

/// Where the pointer went as it left a trigger.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct TriggerLeave {
    /// It went onto a trigger of the same popup (the `relatedTarget`).
    pub onto_trigger: bool,
    /// It went onto the popup (the `relatedTarget`).
    pub onto_popup: bool,
    /// The side the popup sits on, once placed.
    pub side: Option<PhysicalSide>,
    /// The leave as a pointer event, measured against the popup's trigger,
    /// when the popup is in the page.
    pub moved: Option<PolygonMove>,
}

/// The pending open or close of [`HoverTimer::Change`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Change {
    Open {
        trigger: TriggerId,
        should_open: bool,
    },
    Close,
}

/// The rest of [`HoverTimer::Rest`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Rest {
    trigger: TriggerId,
    is_over_inactive: bool,
}

/// The safe polygon that follows the pointer after it left a trigger.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Follow {
    /// The trigger the pointer left.
    left: TriggerId,
    /// The trigger the polygon measures: the popup's when the pointer left.
    measured: Option<TriggerId>,
    polygon: SafePolygon,
}

/// The hover state of one popup and all its triggers.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct HoverIntent {
    pointer: PointerKind,
    interacted_inside: bool,
    opened_with: Option<OpenedWith>,
    block_mouse_move: bool,
    rest_pending: bool,
    hover_close_active: bool,
    change: Option<Change>,
    rest: Option<Rest>,
    follow: Option<Follow>,
    /// The trigger the polygon timer closes for.
    polygon_timer: Option<TriggerId>,
    /// The page ignores the pointer outside the trigger and the popup.
    blocks_pointer: bool,
    /// [`HoverIntent::popup_shown`] made it so, and undoes it on its next
    /// call.
    shown_blocks: bool,
}

impl HoverIntent {
    /// No hover yet.
    pub fn new() -> Self {
        Self {
            block_mouse_move: true,
            ..Self::default()
        }
    }

    /// The trigger the pointer moves are measured against while the hover
    /// follows the pointer.
    pub fn polygon_trigger(&self) -> Option<TriggerId> {
        self.follow.and_then(|follow| follow.measured)
    }

    /// A pointer entered a trigger or pressed it (`pointerenter`,
    /// `pointerdown`).
    pub fn pointer_seen(&mut self, pointer: PointerKind) {
        self.pointer = pointer;
    }

    /// The pointer entered a trigger (`mouseenter`).
    pub fn trigger_entered(
        &mut self,
        trigger: TriggerId,
        settings: HoverSettings,
        popup: PopupState,
    ) -> Vec<HoverAction> {
        let mut actions = Vec::new();
        self.clear_change(&mut actions);
        self.block_mouse_move = false;
        let is_ignored = self.ignores_pointer(settings);
        if is_ignored {
            return actions;
        }
        let open_delay = self.delay_of(settings.open_delay);
        let is_over_inactive = popup.trigger != Some(trigger);
        let is_hover_close_transition = self.is_hover_close_transition(popup);
        let is_reentering = !is_over_inactive && is_hover_close_transition;
        let is_shown = popup.is_open || is_hover_close_transition;
        let moves_on = is_over_inactive && is_shown;
        let opens_now = moves_on || is_reentering;
        if opens_now {
            actions.push(HoverAction::Open(trigger));
            return actions;
        }
        let is_rest_only = settings.rest_ms > 0 && open_delay == 0;
        if is_rest_only {
            return actions;
        }
        let should_open = !popup.is_open || is_over_inactive;
        if open_delay > 0 {
            self.change = Some(Change::Open {
                trigger,
                should_open,
            });
            actions.push(HoverAction::StartTimer(HoverTimer::Change, open_delay));
            return actions;
        }
        if should_open {
            actions.push(HoverAction::Open(trigger));
        }
        actions
    }

    /// The pointer moved over a trigger (`mousemove`), by `movement_x` and
    /// `movement_y` pixels since its last move.
    pub fn trigger_moved(
        &mut self,
        trigger: TriggerId,
        movement_x: f64,
        movement_y: f64,
        settings: HoverSettings,
        popup: PopupState,
    ) -> Vec<HoverAction> {
        let mut actions = Vec::new();
        let is_over_inactive = popup.trigger != Some(trigger);
        let is_ignored = self.ignores_pointer(settings);
        if is_ignored {
            return actions;
        }
        let is_open_elsewhere = popup.is_open && is_over_inactive;
        let can_block = settings.block_pointer_events && popup.is_mounted;
        if is_open_elsewhere && can_block {
            self.block_pointer(trigger, BlockScope::Page, &mut actions);
        }
        let is_open_here = popup.is_open && !is_over_inactive;
        let has_no_rest = settings.rest_ms == 0;
        if is_open_here || has_no_rest {
            return actions;
        }
        let distance_squared = movement_x * movement_x + movement_y * movement_y;
        let barely_moved = distance_squared < 2.0;
        let keeps_resting = !is_over_inactive && self.rest_pending && barely_moved;
        if keeps_resting {
            return actions;
        }
        self.clear_rest(&mut actions);
        let rest = Rest {
            trigger,
            is_over_inactive,
        };
        let is_touch = self.pointer == PointerKind::Touch;
        let moves_on = is_over_inactive && popup.is_open;
        if is_touch || moves_on {
            self.rested(rest, popup, &mut actions);
            return actions;
        }
        self.rest_pending = true;
        self.rest = Some(rest);
        actions.push(HoverAction::StartTimer(HoverTimer::Rest, settings.rest_ms));
        actions
    }

    /// The pointer left a trigger (`mouseleave`).
    pub fn trigger_left(
        &mut self,
        trigger: TriggerId,
        leave: TriggerLeave,
        settings: HoverSettings,
        popup: PopupState,
    ) -> Vec<HoverAction> {
        let mut actions = Vec::new();
        let is_click_like = self.is_click_like();
        if is_click_like {
            self.unblock_pointer(&mut actions);
            return actions;
        }
        self.stop_following(&mut actions);
        self.clear_rest(&mut actions);
        self.rest_pending = false;
        if leave.onto_trigger {
            return actions;
        }
        let polygon_start = polygon_start_of(leave, settings);
        if let Some((side, moved)) = polygon_start {
            if !popup.is_open {
                self.clear_change(&mut actions);
            }
            self.follow(trigger, side, moved, settings, popup, &mut actions);
            return actions;
        }
        let is_touch = self.pointer == PointerKind::Touch;
        let keeps_open = is_touch && leave.onto_popup;
        if !keeps_open {
            self.close_with_delay(settings.close_delay, &mut actions);
        }
        actions
    }

    /// The pointer moved over the page while the hover follows it.
    pub fn pointer_moved(
        &mut self,
        moved: PolygonMove,
        settings: HoverSettings,
        popup: PopupState,
    ) -> Vec<HoverAction> {
        let mut actions = Vec::new();
        self.run_polygon(moved, settings, popup, &mut actions);
        actions
    }

    /// The pointer left a trigger for an element outside it (`mouseout`),
    /// which cancels a pending open even when the browser drops the
    /// `mouseleave` (Base UI's `guardStaleOpen`).
    pub fn trigger_mouse_out(&mut self) -> Vec<HoverAction> {
        let mut actions = Vec::new();
        self.clear_change(&mut actions);
        self.clear_rest(&mut actions);
        self.rest_pending = false;
        actions
    }

    /// The popup's open state, trigger or element changed: while it is
    /// open from a hover, with its trigger and its element in the page, the
    /// page ignores the pointer elsewhere when the settings ask for it.
    pub fn popup_shown(&mut self, settings: HoverSettings, popup: PopupState) -> Vec<HoverAction> {
        let mut actions = Vec::new();
        let had_blocked = self.shown_blocks;
        self.shown_blocks = false;
        if had_blocked {
            self.unblock_pointer(&mut actions);
        }
        let is_hover_open = self.opened_with == Some(OpenedWith::Hover);
        let is_shown = popup.is_open && popup.is_mounted;
        let blocks = settings.block_pointer_events && is_hover_open && is_shown;
        let Some(trigger) = popup.trigger else {
            return actions;
        };
        if blocks {
            self.shown_blocks = true;
            self.block_pointer(trigger, BlockScope::Tree, &mut actions);
        }
        actions
    }

    /// The popup's element left the page.
    pub fn popup_removed(&mut self) -> Vec<HoverAction> {
        let mut actions = Vec::new();
        self.unblock_pointer(&mut actions);
        actions
    }

    /// The pointer entered the popup (`mouseenter`).
    pub fn popup_entered(&mut self) -> Vec<HoverAction> {
        let mut actions = Vec::new();
        self.clear_change(&mut actions);
        self.unblock_pointer(&mut actions);
        actions
    }

    /// The pointer left the popup (`mouseleave`): `onto_trigger` when it
    /// went onto a trigger of the popup, `moved` the leave as a pointer
    /// event while the hover follows the pointer. A nested popup first
    /// checks Base UI's floating tree: it neither closes while its parent
    /// has an open child nor when the pointer goes into a popup nested in
    /// it.
    pub fn popup_left(
        &mut self,
        onto_trigger: bool,
        moved: Option<PolygonMove>,
        settings: HoverSettings,
        popup: PopupState,
    ) -> Vec<HoverAction> {
        let mut actions = Vec::new();
        if onto_trigger {
            return actions;
        }
        let is_following = self.follow.is_some();
        if is_following {
            if let Some(moved) = moved {
                self.run_polygon(moved, settings, popup, &mut actions);
            }
            return actions;
        }
        self.unblock_pointer(&mut actions);
        let is_hover_open = self.opened_with == Some(OpenedWith::Hover);
        let is_click_like = self.is_click_like();
        let closes = is_hover_open && !is_click_like;
        if closes {
            self.close_with_delay(settings.popup_close_delay, &mut actions);
        }
        actions
    }

    /// A press started inside the popup (`pointerdown`):
    /// `opens_another_popup` when it hit an interactive element inside an
    /// element with `aria-haspopup`.
    pub fn popup_pressed(&mut self, opens_another_popup: bool) {
        self.interacted_inside = opens_another_popup;
    }

    /// A timer the hover started ended.
    pub fn timer_ended(
        &mut self,
        timer: HoverTimer,
        settings: HoverSettings,
        popup: PopupState,
    ) -> Vec<HoverAction> {
        let mut actions = Vec::new();
        match timer {
            HoverTimer::Change => self.change_ended(&mut actions),
            HoverTimer::Rest => {
                if let Some(rest) = self.rest.take() {
                    self.rested(rest, popup, &mut actions);
                }
            }
            HoverTimer::Polygon => {
                let left = self.polygon_timer.take();
                let Some(left) = left else {
                    return actions;
                };
                if !popup.has_open_child {
                    self.polygon_closed(left, settings, popup, &mut actions);
                }
            }
        }
        actions
    }

    /// The popup opened, or opened again while open, as Base UI's
    /// `syncOpenEvent` records it: a press or a key replaces a hover.
    pub fn opened(&mut self, with: OpenedWith) {
        self.hover_close_active = false;
        let was_closed = self.opened_with.is_none();
        let is_click_like = matches!(with, OpenedWith::Press | OpenedWith::Key);
        if was_closed || is_click_like {
            self.opened_with = Some(with);
        }
    }

    /// The popup closed: `by_hover` when a hover closed it.
    pub fn closed(&mut self, by_hover: bool) -> Vec<HoverAction> {
        let mut actions = Vec::new();
        self.hover_close_active = by_hover;
        self.unblock_pointer(&mut actions);
        self.stop_following(&mut actions);
        self.clear_change(&mut actions);
        self.clear_rest(&mut actions);
        self.block_mouse_move = true;
        self.rest_pending = false;
        self.pointer = PointerKind::Unknown;
        self.interacted_inside = false;
        self.opened_with = None;
        actions
    }

    fn ignores_pointer(&self, settings: HoverSettings) -> bool {
        let is_mouse_like = is_mouse_like(self.pointer);
        settings.mouse_only && !is_mouse_like
    }

    /// A delay as Base UI's `getDelay` reads it: none for a finger.
    fn delay_of(&self, delay: u32) -> u32 {
        let is_mouse_like = is_mouse_like(self.pointer);
        if !is_mouse_like {
            return 0;
        }
        delay
    }

    fn is_click_like(&self) -> bool {
        let opened_with_press = self.opened_with == Some(OpenedWith::Press);
        self.interacted_inside || opened_with_press
    }

    fn is_hover_close_transition(&self, popup: PopupState) -> bool {
        let is_fading = !popup.is_open && popup.is_closing;
        is_fading && self.hover_close_active
    }

    fn clear_change(&mut self, actions: &mut Vec<HoverAction>) {
        self.change = None;
        actions.push(HoverAction::ClearTimer(HoverTimer::Change));
    }

    fn clear_rest(&mut self, actions: &mut Vec<HoverAction>) {
        self.rest = None;
        actions.push(HoverAction::ClearTimer(HoverTimer::Rest));
    }

    fn block_pointer(
        &mut self,
        trigger: TriggerId,
        scope: BlockScope,
        actions: &mut Vec<HoverAction>,
    ) {
        self.blocks_pointer = true;
        actions.push(HoverAction::BlockPointerEvents(trigger, scope));
    }

    fn unblock_pointer(&mut self, actions: &mut Vec<HoverAction>) {
        let was_blocking = self.blocks_pointer;
        self.blocks_pointer = false;
        if was_blocking {
            actions.push(HoverAction::UnblockPointerEvents);
        }
    }

    fn stop_following(&mut self, actions: &mut Vec<HoverAction>) {
        let was_following = self.follow.take().is_some();
        if was_following {
            actions.push(HoverAction::StopFollowingPointer);
        }
    }

    /// Base UI's `closeWithDelay`: a timer when there is a delay, else at
    /// once.
    fn close_with_delay(&mut self, delay: u32, actions: &mut Vec<HoverAction>) {
        let delay = self.delay_of(delay);
        if delay > 0 {
            self.change = Some(Change::Close);
            actions.push(HoverAction::StartTimer(HoverTimer::Change, delay));
            return;
        }
        self.clear_change(actions);
        actions.push(HoverAction::Close);
    }

    fn change_ended(&mut self, actions: &mut Vec<HoverAction>) {
        let Some(change) = self.change.take() else {
            return;
        };
        match change {
            Change::Open {
                trigger,
                should_open,
            } => {
                if should_open {
                    actions.push(HoverAction::Open(trigger));
                }
            }
            Change::Close => actions.push(HoverAction::Close),
        }
    }

    /// The pointer rested on a trigger: Base UI's `handleMouseMove`.
    fn rested(&mut self, rest: Rest, popup: PopupState, actions: &mut Vec<HoverAction>) {
        self.rest_pending = false;
        let is_click_like = self.is_click_like();
        if is_click_like {
            return;
        }
        let may_open = !popup.is_open || rest.is_over_inactive;
        let opens = !self.block_mouse_move && may_open;
        if opens {
            actions.push(HoverAction::Open(rest.trigger));
        }
    }

    /// Starts the safe polygon of the pointer that left `trigger`, and
    /// runs it on the leave.
    fn follow(
        &mut self,
        trigger: TriggerId,
        side: PhysicalSide,
        moved: PolygonMove,
        settings: HoverSettings,
        popup: PopupState,
        actions: &mut Vec<HoverAction>,
    ) {
        let polygon = SafePolygon::new(side, moved.x, moved.y, moved.now);
        self.follow = Some(Follow {
            left: trigger,
            measured: popup.trigger,
            polygon,
        });
        actions.push(HoverAction::FollowPointer);
        self.run_polygon(moved, settings, popup, actions);
    }

    fn run_polygon(
        &mut self,
        moved: PolygonMove,
        settings: HoverSettings,
        popup: PopupState,
        actions: &mut Vec<HoverAction>,
    ) {
        let Some(follow) = self.follow.as_mut() else {
            return;
        };
        let left = follow.left;
        let verdict = follow.polygon.moved(&moved, popup.has_open_child);
        self.polygon_timer = None;
        actions.push(HoverAction::ClearTimer(HoverTimer::Polygon));
        match verdict {
            PolygonVerdict::Stay => {}
            PolygonVerdict::Close => self.polygon_closed(left, settings, popup, actions),
            PolygonVerdict::CloseAfter(delay) => {
                self.polygon_timer = Some(left);
                actions.push(HoverAction::StartTimer(HoverTimer::Polygon, delay));
            }
        }
    }

    /// The safe polygon gave up: Base UI's `onClose` for the trigger the
    /// pointer left.
    fn polygon_closed(
        &mut self,
        left: TriggerId,
        settings: HoverSettings,
        popup: PopupState,
        actions: &mut Vec<HoverAction>,
    ) {
        self.unblock_pointer(actions);
        self.stop_following(actions);
        let is_click_like = self.is_click_like();
        let is_still_its_trigger = popup.trigger == Some(left);
        let closes = !is_click_like && is_still_its_trigger;
        if closes {
            self.close_with_delay(settings.close_delay, actions);
        }
    }
}

/// Where the safe polygon of a leave starts: the popup's side and the
/// leave, when the popup has one and is in the page and placed.
fn polygon_start_of(
    leave: TriggerLeave,
    settings: HoverSettings,
) -> Option<(PhysicalSide, PolygonMove)> {
    if !settings.safe_polygon {
        return None;
    }
    let side = leave.side?;
    let moved = leave.moved?;
    Some((side, moved))
}

/// A mouse or a pen, or a pointer the page does not name, as Base UI's
/// `isMouseLikePointerType` reads it when not strict.
fn is_mouse_like(pointer: PointerKind) -> bool {
    pointer != PointerKind::Touch
}
