//! A delay group: popups that share one open delay, so that once one is
//! open the next opens at once and the first closes, as Base UI's
//! `FloatingDelayGroup` and `useDelayGroup` run a tooltip provider.

/// The number a flavour gives each popup of a group.
pub type MemberId = u32;

/// A group's delays, in milliseconds, as Base UI's `delay` object holds
/// them: `None` where the provider gives none.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct GroupDelay {
    /// Before a popup opens.
    pub open: Option<u32>,
    /// Before a popup closes.
    pub close: Option<u32>,
}

/// One step the flavour takes for the group, in the order given.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum GroupAction {
    /// Turns the member's instant phase on or off: while on, the member
    /// opens and closes without its animation.
    SetInstant(MemberId, bool),
    /// Closes the member, since another opened (Base UI's reason `none`).
    Close(MemberId),
    /// Starts the group's reset timer for this many milliseconds. When it
    /// ends, the flavour calls [`DelayGroup::reset_ended`].
    StartReset(u32),
    /// Stops the reset timer.
    ClearReset,
}

/// The state a tooltip provider shares between its popups.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct DelayGroup {
    initial: GroupDelay,
    delay: GroupDelay,
    /// The member the group follows (`currentIdRef`): the open one, or the
    /// one that closed less than the timeout ago.
    current: Option<MemberId>,
    /// The member the group can still reach (`currentContextRef`).
    reachable: Option<MemberId>,
    timeout_ms: u32,
    /// The member whose close started the reset timer.
    closing: Option<MemberId>,
}

impl DelayGroup {
    /// A group with these delays, which forgets its last popup `timeout_ms`
    /// milliseconds after it closed.
    pub fn new(delay: GroupDelay, timeout_ms: u32) -> Self {
        Self {
            initial: delay,
            delay,
            timeout_ms,
            ..Self::default()
        }
    }

    /// The member the group follows. While there is one, the next popup
    /// opens at once.
    pub fn active(&self) -> Option<MemberId> {
        self.current
    }

    /// The group's delays now: no open delay while a member is active.
    pub fn delay(&self) -> GroupDelay {
        self.delay
    }

    /// The provider's delays changed.
    pub fn set_delay(&mut self, delay: GroupDelay) {
        self.initial = delay;
        let is_idle = self.current.is_none();
        if is_idle {
            self.delay = delay;
            return;
        }
        self.delay = GroupDelay {
            open: self.delay.open,
            close: delay.close,
        };
    }

    /// A member opened.
    pub fn opened(&mut self, member: MemberId) -> Vec<GroupAction> {
        let mut actions = vec![GroupAction::ClearReset];
        let previous = self.reachable;
        let previous_id = self.current;
        self.closing = None;
        self.reachable = Some(member);
        self.current = Some(member);
        self.delay = GroupDelay {
            open: Some(0),
            close: self.initial.close,
        };
        let follows_another = previous_id.is_some_and(|id| id != member);
        actions.push(GroupAction::SetInstant(member, follows_another));
        let Some(previous) = previous else {
            return actions;
        };
        actions.push(GroupAction::SetInstant(previous, follows_another));
        if follows_another {
            actions.push(GroupAction::Close(previous));
        }
        actions
    }

    /// A member closed.
    pub fn closed(&mut self, member: MemberId) -> Vec<GroupAction> {
        let mut actions = Vec::new();
        let is_current = self.current == Some(member);
        if !is_current {
            return actions;
        }
        actions.push(GroupAction::SetInstant(member, false));
        if self.timeout_ms > 0 {
            self.closing = Some(member);
            actions.push(GroupAction::StartReset(self.timeout_ms));
            return actions;
        }
        self.unset(&mut actions);
        actions
    }

    /// The reset timer ended: `closing_is_open` when the member whose
    /// close started it is open again.
    pub fn reset_ended(&mut self, closing_is_open: bool) -> Vec<GroupAction> {
        let mut actions = Vec::new();
        let Some(closing) = self.closing.take() else {
            return actions;
        };
        let another_took_over = self.current.is_some_and(|id| id != closing);
        if closing_is_open || another_took_over {
            return actions;
        }
        self.unset(&mut actions);
        actions
    }

    /// A member left the page: `was_open` when it was open then.
    pub fn removed(&mut self, member: MemberId, was_open: bool) -> Vec<GroupAction> {
        let mut actions = Vec::new();
        let is_current = self.current == Some(member);
        if !is_current {
            return actions;
        }
        self.reachable = None;
        if !was_open {
            return actions;
        }
        self.current = None;
        self.delay = self.initial;
        self.closing = None;
        actions.push(GroupAction::ClearReset);
        actions
    }

    /// Forgets the last member: Base UI's `unset`.
    fn unset(&mut self, actions: &mut Vec<GroupAction>) {
        if let Some(reachable) = self.reachable {
            actions.push(GroupAction::SetInstant(reachable, false));
        }
        self.current = None;
        self.reachable = None;
        self.delay = self.initial;
        self.closing = None;
        actions.push(GroupAction::ClearReset);
    }
}
