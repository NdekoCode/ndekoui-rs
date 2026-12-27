use super::safe_polygon::{PolygonMove, PolygonVerdict, SafePolygon};
use crate::dismiss::PointerKind;
use crate::position::PhysicalSide;

pub type TriggerId = u32;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct HoverSettings {
    pub mouse_only: bool,
    pub open_delay: u32,
    pub close_delay: u32,
    pub rest_ms: u32,
    pub safe_polygon: bool,
    pub block_pointer_events: bool,
    pub popup_close_delay: u32,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct PopupState {
    pub is_open: bool,
    pub trigger: Option<TriggerId>,
    pub is_closing: bool,
    pub is_mounted: bool,
    pub has_open_child: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum OpenedWith {
    Hover,
    Press,
    Key,
    Other,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum HoverTimer {
    Change,
    Rest,
    Polygon,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum HoverAction {
    Open(TriggerId),
    Close,
    StartTimer(HoverTimer, u32),
    ClearTimer(HoverTimer),
    FollowPointer,
    StopFollowingPointer,
    BlockPointerEvents(TriggerId, BlockScope),
    UnblockPointerEvents,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BlockScope {
    Page,
    Tree,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct TriggerLeave {
    pub onto_trigger: bool,
    pub onto_popup: bool,
    pub side: Option<PhysicalSide>,
    pub moved: Option<PolygonMove>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Change {
    Open {
        trigger: TriggerId,
        should_open: bool,
    },
    Close,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Rest {
    trigger: TriggerId,
    is_over_inactive: bool,
}

#[derive(Clone, Copy, Debug, PartialEq)]
struct Follow {
    left: TriggerId,
    measured: Option<TriggerId>,
    polygon: SafePolygon,
}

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
    polygon_timer: Option<TriggerId>,
    blocks_pointer: bool,
    shown_blocks: bool,
}

impl HoverIntent {
    pub fn new() -> Self {
        Self {
            block_mouse_move: true,
            ..Self::default()
        }
    }

    pub fn polygon_trigger(&self) -> Option<TriggerId> {
        self.follow.and_then(|follow| follow.measured)
    }

    pub fn pointer_seen(&mut self, pointer: PointerKind) {
        self.pointer = pointer;
    }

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

    pub fn trigger_mouse_out(&mut self) -> Vec<HoverAction> {
        let mut actions = Vec::new();
        self.clear_change(&mut actions);
        self.clear_rest(&mut actions);
        self.rest_pending = false;
        actions
    }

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

    pub fn popup_removed(&mut self) -> Vec<HoverAction> {
        let mut actions = Vec::new();
        self.unblock_pointer(&mut actions);
        actions
    }

    pub fn popup_entered(&mut self) -> Vec<HoverAction> {
        let mut actions = Vec::new();
        self.clear_change(&mut actions);
        self.unblock_pointer(&mut actions);
        actions
    }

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

    pub fn popup_pressed(&mut self, opens_another_popup: bool) {
        self.interacted_inside = opens_another_popup;
    }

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

    pub fn opened(&mut self, with: OpenedWith) {
        self.hover_close_active = false;
        let was_closed = self.opened_with.is_none();
        let is_click_like = matches!(with, OpenedWith::Press | OpenedWith::Key);
        if was_closed || is_click_like {
            self.opened_with = Some(with);
        }
    }

    pub fn forget_press(&mut self) {
        self.opened_with = None;
    }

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

fn is_mouse_like(pointer: PointerKind) -> bool {
    pointer != PointerKind::Touch
}
