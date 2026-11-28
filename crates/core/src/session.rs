//! A scripted session played into a reducer while a block is on screen, as
//! ndekoui's `useSession`: the rules both flavours share.
//!
//! - the script and how it plays: [`SessionStep`], [`SessionConfig`];
//! - where the session stands: [`Engine`];
//! - what the next step does now: [`Plan`], [`SessionConfig::plan_at`];
//! - what happens once its wait is over: [`Firing`];
//! - how a wait holds its place off screen: [`PendingWait`].
//!
//! The agent's steps always play. The person's steps are demonstrated
//! until the first press or key inside the block, then wait for the
//! person.

use std::sync::Arc;

use crate::autoplay::PendingStep;

/// How long a pressed control shows before the click lands: a finger goes
/// down first.
pub const PRESS_LEAD_MS: f64 = 140.0;

/// What a session's state becomes once an action lands.
pub type Reducer<S, A> = Arc<dyn Fn(&S, &A) -> S + Send + Sync>;

/// A question asked of a session's state.
pub type StateTest<S> = Arc<dyn Fn(&S) -> bool + Send + Sync>;

/// Who does a step, as ndekoui's `SessionStep.by`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum StepBy {
    /// The agent: its steps always play.
    #[default]
    Agent,
    /// The demonstration: its steps play only until a person takes over.
    Demo,
    /// The person: the demonstration does it after its wait, and once the
    /// person has taken over, the session waits for them.
    Person,
}

/// A step of a session's script, as ndekoui's `SessionStep`.
pub struct SessionStep<S, A> {
    /// Milliseconds after the previous step.
    pub after: f64,
    /// What the step hands the reducer.
    pub action: A,
    /// Who does it.
    pub by: StepBy,
    /// For a person's step: true once the person has done it themselves.
    pub is_answered: Option<StateTest<S>>,
    /// The control the demonstration presses for this step.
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
    /// The agent's step: `action`, `after` milliseconds after the previous
    /// step.
    pub fn new(after: f64, action: A) -> Self {
        Self {
            after,
            action,
            by: StepBy::Agent,
            is_answered: None,
            press: None,
        }
    }

    /// The same step, done by `by`.
    pub fn by(self, by: StepBy) -> Self {
        Self { by, ..self }
    }

    /// The same step, done once `test` holds for the state: a person's step
    /// the person answered themselves.
    pub fn answered_when(self, test: impl Fn(&S) -> bool + Send + Sync + 'static) -> Self {
        let is_answered: StateTest<S> = Arc::new(test);
        Self {
            is_answered: Some(is_answered),
            ..self
        }
    }

    /// The same step, with the control the demonstration presses for it.
    pub fn press(self, control: &'static str) -> Self {
        Self {
            press: Some(control),
            ..self
        }
    }

    /// Whether the person already did this step in `state`.
    pub fn is_answered_in(&self, state: &S) -> bool {
        let Some(test) = &self.is_answered else {
            return false;
        };
        test(state)
    }
}

/// A session, as ndekoui's `SessionConfig`.
pub struct SessionConfig<S, A> {
    /// What the state becomes once an action lands.
    pub reducer: Reducer<S, A>,
    /// The state each round starts from.
    pub initial: S,
    /// What the block shows under reduced motion, where nothing plays.
    pub resting: S,
    /// The steps, in order.
    pub script: Vec<SessionStep<S, A>>,
    /// Milliseconds between the last step and the next round.
    pub loop_after: f64,
    /// While it holds, the agent's steps wait: a pause, or a person who
    /// took the controls.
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
    /// A session that plays `script` into `reducer` from `initial`, shows
    /// `resting` under reduced motion, and starts again `loop_after`
    /// milliseconds after its last step.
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

    /// The same session, whose agent's steps wait while `test` holds.
    pub fn hold_while(self, test: impl Fn(&S) -> bool + Send + Sync + 'static) -> Self {
        let hold_while: StateTest<S> = Arc::new(test);
        Self {
            hold_while: Some(hold_while),
            ..self
        }
    }

    /// Where a session that plays nothing stands: past its last step.
    pub fn resting_cursor(&self) -> usize {
        self.script.len()
    }

    /// The step at `cursor`, none once the script is over.
    pub fn step_at(&self, cursor: usize) -> Option<&SessionStep<S, A>> {
        self.script.get(cursor)
    }

    /// Whether the agent's steps wait in `state`.
    pub fn is_held_in(&self, state: &S) -> bool {
        let Some(test) = &self.hold_while else {
            return false;
        };
        test(state)
    }

    /// What the step at the engine's cursor does now.
    pub fn plan_at(&self, engine: &Engine<S>, is_autoplaying: bool) -> Plan {
        let step = self.step_at(engine.cursor);
        let Some(step) = step else {
            return plan_of(None, is_autoplaying, false, false);
        };
        let is_answered = step.is_answered_in(&engine.state);
        let is_held = self.is_held_in(&engine.state);
        plan_of(Some(step.by), is_autoplaying, is_answered, is_held)
    }

    /// How long the step at `cursor` waits under `plan`.
    pub fn delay_at(&self, cursor: usize, plan: Plan) -> f64 {
        let step = self.step_at(cursor);
        let step_after = step.map_or(0.0, |step| step.after);
        delay_of(plan, step_after, self.loop_after)
    }

    /// Whether the session played its whole script.
    pub fn is_finished(&self, engine: &Engine<S>) -> bool {
        let step = self.step_at(engine.cursor);
        step.is_none()
    }

    /// The state once `action` lands on `state`.
    pub fn reduce(&self, state: &S, action: &A) -> S {
        (self.reducer)(state, action)
    }
}

impl<S, A: Clone> SessionConfig<S, A> {
    /// What happens once the wait of the step at `cursor` is over, under
    /// `plan`.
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

/// What the next step does now.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Plan {
    /// It plays after its wait.
    Play,
    /// It passes at once, without its action.
    Skip,
    /// It waits for the person, or for the hold to end.
    Wait,
    /// The script is over: a new round starts after the loop's wait.
    Loop,
    /// The script is over for good.
    Stop,
}

impl Plan {
    /// Whether nothing is scheduled under this plan.
    pub fn is_idle(self) -> bool {
        let is_wait = self == Plan::Wait;
        let is_stop = self == Plan::Stop;
        is_wait || is_stop
    }
}

/// What a step does now: `by` is who does it, none past the last step.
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

/// How long a step waits under `plan`: the loop's wait at the end, none
/// for a step that passes.
pub fn delay_of(plan: Plan, step_after: f64, loop_after: f64) -> f64 {
    if plan == Plan::Loop {
        return loop_after;
    }
    if plan == Plan::Skip {
        return 0.0;
    }
    step_after
}

/// What happens once a step's wait is over.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Firing<A> {
    /// A new round, from the first state.
    Restart,
    /// The step passes without its action.
    Skip,
    /// The action lands now.
    Play(A),
    /// The control shows pressed, and the action lands
    /// [`PRESS_LEAD_MS`] later.
    Press(&'static str, A),
}

/// Where a session stands, as ndekoui's engine.
#[derive(Clone, Debug, PartialEq)]
pub struct Engine<S> {
    pub state: S,
    /// The next step.
    pub cursor: usize,
    /// How many rounds started before this one.
    pub round: u32,
}

impl<S> Engine<S> {
    /// A session at its first step, in `initial`.
    pub fn new(initial: S) -> Self {
        Self {
            state: initial,
            cursor: 0,
            round: 0,
        }
    }

    /// The next round, from `initial`.
    pub fn restarted(self, initial: S) -> Self {
        let round = self.round + 1;
        Self {
            state: initial,
            cursor: 0,
            round,
        }
    }

    /// The next round, already at rest in `resting` past the step at
    /// `resting_cursor`.
    pub fn restarted_at_rest(self, resting: S, resting_cursor: usize) -> Self {
        let round = self.round + 1;
        Self {
            state: resting,
            cursor: resting_cursor,
            round,
        }
    }

    /// The same session past its next step.
    pub fn skipped(self) -> Self {
        let cursor = self.cursor + 1;
        Self { cursor, ..self }
    }

    /// The same session past its next step, now in `state`.
    pub fn played(self, state: S) -> Self {
        let cursor = self.cursor + 1;
        Self {
            state,
            cursor,
            round: self.round,
        }
    }

    /// The same session in `state`, at the same step: a person acted.
    pub fn acted(self, state: S) -> Self {
        Self { state, ..self }
    }

    /// The key of the wait this engine schedules under `plan`.
    pub fn wait_key(&self, plan: Plan) -> WaitKey {
        WaitKey {
            round: self.round,
            cursor: self.cursor,
            plan,
        }
    }
}

/// Names a wait: the same round, step and plan take up the same wait.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct WaitKey {
    pub round: u32,
    pub cursor: usize,
    pub plan: Plan,
}

/// A wait that holds its place while the block is off screen.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct PendingWait {
    pub key: WaitKey,
    pub step: PendingStep,
}

impl PendingWait {
    /// The wait `key` scheduled `now`, for `remaining` milliseconds.
    pub fn scheduled(key: WaitKey, remaining: f64, now: f64) -> Self {
        let step = PendingStep::scheduled(remaining, now);
        Self { key, step }
    }

    /// A wait cut while its control showed pressed: it lands at once when
    /// it takes up again.
    pub fn cut_while_pressed(key: WaitKey) -> Self {
        let step = PendingStep::scheduled(0.0, 0.0);
        Self { key, step }
    }

    /// The same wait held `now`: what is left of it, never below zero.
    pub fn held_at(self, now: f64) -> Self {
        let step = self.step.held_at(now);
        Self { step, ..self }
    }
}

/// The wait before the step named `key`: what was left of it if it held
/// its place, else `delay`.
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
