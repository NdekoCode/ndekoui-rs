pub type MemberId = u32;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct GroupDelay {
    pub open: Option<u32>,
    pub close: Option<u32>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum GroupAction {
    SetInstant(MemberId, bool),
    Close(MemberId),
    StartReset(u32),
    ClearReset,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct DelayGroup {
    initial: GroupDelay,
    delay: GroupDelay,
    current: Option<MemberId>,
    reachable: Option<MemberId>,
    timeout_ms: u32,
    closing: Option<MemberId>,
}

impl DelayGroup {
    pub fn new(delay: GroupDelay, timeout_ms: u32) -> Self {
        Self {
            initial: delay,
            delay,
            timeout_ms,
            ..Self::default()
        }
    }

    pub fn active(&self) -> Option<MemberId> {
        self.current
    }

    pub fn delay(&self) -> GroupDelay {
        self.delay
    }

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
