use std::sync::Arc;

use crate::autoplay::PendingStep;

pub const PRESS_LEAD_MS: f64 = 140.0;

pub type Reducer<S, A> = Arc<dyn Fn(&S, &A) -> S + Send + Sync>;

pub type StateTest<S> = Arc<dyn Fn(&S) -> bool + Send + Sync>;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum StepBy {
    #[default]
    Agent,
    Demo,
    Person,
}

pub struct SessionStep<S, A> {
    pub after: f64,
    pub action: A,
    pub by: StepBy,
    pub is_answered: Option<StateTest<S>>,
    pub press: Option<&'static str>,
}

impl<S, A: Clone> Clone for SessionStep<S, A> {
    fn clone(&self) -> Self {
        Self {
            after: self.after,
            action: self.action.clone(),
            by: self.by,
            is_answered: self.is_answered.clone(),
            press: self.press,
        }
    }
}

impl<S, A> SessionStep<S, A> {
    pub fn new(after: f64, action: A) -> Self {
        Self {
            after,
            action,
            by: StepBy::Agent,
            is_answered: None,
            press: None,
        }
    }

    pub fn by(self, by: StepBy) -> Self {
        Self { by, ..self }
    }

    pub fn answered_when(self, test: impl Fn(&S) -> bool + Send + Sync + 'static) -> Self {
        let is_answered: StateTest<S> = Arc::new(test);
        Self {
            is_answered: Some(is_answered),
            ..self
        }
    }

    pub fn press(self, control: &'static str) -> Self {
        Self {
            press: Some(control),
            ..self
        }
    }

    pub fn is_answered_in(&self, state: &S) -> bool {
        let Some(test) = &self.is_answered else {
            return false;
        };
        test(state)
    }
}

pub struct SessionConfig<S, A> {
    pub reducer: Reducer<S, A>,
    pub initial: S,
    pub resting: S,
    pub script: Vec<SessionStep<S, A>>,
    pub loop_after: f64,
    pub hold_while: Option<StateTest<S>>,
}

impl<S: Clone, A: Clone> Clone for SessionConfig<S, A> {
    fn clone(&self) -> Self {
        Self {
            reducer: self.reducer.clone(),
            initial: self.initial.clone(),
            resting: self.resting.clone(),
            script: self.script.clone(),
            loop_after: self.loop_after,
            hold_while: self.hold_while.clone(),
        }
    }
}

impl<S, A> SessionConfig<S, A> {
    pub fn new(
        reducer: impl Fn(&S, &A) -> S + Send + Sync + 'static,
        initial: S,
        resting: S,
        script: Vec<SessionStep<S, A>>,
        loop_after: f64,
    ) -> Self {
        let reducer: Reducer<S, A> = Arc::new(reducer);
        Self {
            reducer,
            initial,
            resting,
            script,
            loop_after,
            hold_while: None,
        }
    }

    pub fn hold_while(self, test: impl Fn(&S) -> bool + Send + Sync + 'static) -> Self {
        let hold_while: StateTest<S> = Arc::new(test);
        Self {
            hold_while: Some(hold_while),
            ..self
        }
    }

    pub fn resting_cursor(&self) -> usize {
        self.script.len()
    }

    pub fn step_at(&self, cursor: usize) -> Option<&SessionStep<S, A>> {
        self.script.get(cursor)
    }

    pub fn is_held_in(&self, state: &S) -> bool {
        let Some(test) = &self.hold_while else {
            return false;
        };
        test(state)
    }

    pub fn plan_at(&self, engine: &Engine<S>, is_autoplaying: bool) -> Plan {
        let step = self.step_at(engine.cursor);
        let Some(step) = step else {
            return plan_of(None, is_autoplaying, false, false);
        };
        let is_answered = step.is_answered_in(&engine.state);
        let is_held = self.is_held_in(&engine.state);
        plan_of(Some(step.by), is_autoplaying, is_answered, is_held)
    }

    pub fn delay_at(&self, cursor: usize, plan: Plan) -> f64 {
        let step = self.step_at(cursor);
        let step_after = step.map_or(0.0, |step| step.after);
        delay_of(plan, step_after, self.loop_after)
    }

    pub fn is_finished(&self, engine: &Engine<S>) -> bool {
        let step = self.step_at(engine.cursor);
        step.is_none()
    }

    pub fn reduce(&self, state: &S, action: &A) -> S {
        (self.reducer)(state, action)
    }
}

impl<S, A: Clone> SessionConfig<S, A> {
    pub fn firing_of(&self, cursor: usize, plan: Plan, is_autoplaying: bool) -> Firing<A> {
        let is_loop = plan == Plan::Loop;
        if is_loop {
            return Firing::Restart;
        }
        let is_skip = plan == Plan::Skip;
        let step = self.step_at(cursor);
        let Some(step) = step else {
            return Firing::Skip;
        };
        if is_skip {
            return Firing::Skip;
        }
        let action = step.action.clone();
        let Some(control) = step.press else {
            return Firing::Play(action);
        };
        if !is_autoplaying {
            return Firing::Play(action);
        }
        Firing::Press(control, action)
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Plan {
    Play,
    Skip,
    Wait,
    Loop,
    Stop,
}

impl Plan {
    pub fn is_idle(self) -> bool {
        let is_wait = self == Plan::Wait;
        let is_stop = self == Plan::Stop;
        is_wait || is_stop
    }
}

pub fn plan_of(by: Option<StepBy>, is_autoplaying: bool, is_answered: bool, is_held: bool) -> Plan {
    let Some(by) = by else {
        return plan_of_end(is_autoplaying);
    };
    match by {
        StepBy::Person => plan_of_person_step(is_autoplaying, is_answered),
        StepBy::Demo => plan_of_demo_step(is_autoplaying),
        StepBy::Agent => plan_of_agent_step(is_held),
    }
}

fn plan_of_person_step(is_autoplaying: bool, is_answered: bool) -> Plan {
    if is_answered {
        return Plan::Skip;
    }
    if is_autoplaying {
        return Plan::Play;
    }
    Plan::Wait
}

fn plan_of_demo_step(is_autoplaying: bool) -> Plan {
    if is_autoplaying {
        return Plan::Play;
    }
    Plan::Skip
}

fn plan_of_end(is_autoplaying: bool) -> Plan {
    if is_autoplaying {
        return Plan::Loop;
    }
    Plan::Stop
}

fn plan_of_agent_step(is_held: bool) -> Plan {
    if is_held {
        return Plan::Wait;
    }
    Plan::Play
}

pub fn delay_of(plan: Plan, step_after: f64, loop_after: f64) -> f64 {
    if plan == Plan::Loop {
        return loop_after;
    }
    if plan == Plan::Skip {
        return 0.0;
    }
    step_after
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Firing<A> {
    Restart,
    Skip,
    Play(A),
    Press(&'static str, A),
}

#[derive(Clone, Debug, PartialEq)]
pub struct Engine<S> {
    pub state: S,
    pub cursor: usize,
    pub round: u32,
}

impl<S> Engine<S> {
    pub fn new(initial: S) -> Self {
        Self {
            state: initial,
            cursor: 0,
            round: 0,
        }
    }

    pub fn restarted(self, initial: S) -> Self {
        let round = self.round + 1;
        Self {
            state: initial,
            cursor: 0,
            round,
        }
    }

    pub fn restarted_at_rest(self, resting: S, resting_cursor: usize) -> Self {
        let round = self.round + 1;
        Self {
            state: resting,
            cursor: resting_cursor,
            round,
        }
    }

    pub fn skipped(self) -> Self {
        let cursor = self.cursor + 1;
        Self { cursor, ..self }
    }

    pub fn played(self, state: S) -> Self {
        let cursor = self.cursor + 1;
        Self {
            state,
            cursor,
            round: self.round,
        }
    }

    pub fn acted(self, state: S) -> Self {
        Self { state, ..self }
    }

    pub fn wait_key(&self, plan: Plan) -> WaitKey {
        WaitKey {
            round: self.round,
            cursor: self.cursor,
            plan,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct WaitKey {
    pub round: u32,
    pub cursor: usize,
    pub plan: Plan,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct PendingWait {
    pub key: WaitKey,
    pub step: PendingStep,
}

impl PendingWait {
    pub fn scheduled(key: WaitKey, remaining: f64, now: f64) -> Self {
        let step = PendingStep::scheduled(remaining, now);
        Self { key, step }
    }

    pub fn cut_while_pressed(key: WaitKey) -> Self {
        let step = PendingStep::scheduled(0.0, 0.0);
        Self { key, step }
    }

    pub fn held_at(self, now: f64) -> Self {
        let step = self.step.held_at(now);
        Self { step, ..self }
    }
}

pub fn remaining_of(saved: Option<PendingWait>, key: WaitKey, delay: f64) -> f64 {
    let Some(saved) = saved else {
        return delay;
    };
    let is_same_wait = saved.key == key;
    if is_same_wait {
        return saved.step.remaining;
    }
    delay
}
