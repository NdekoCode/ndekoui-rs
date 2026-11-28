use ndekoui_core::autoplay::PendingStep;
use ndekoui_core::session::{
    Engine, Firing, PendingWait, Plan, SessionConfig, SessionStep, StepBy, WaitKey, delay_of,
    plan_of, remaining_of,
};

/// A counter the script adds to, and a flag the person sets.
#[derive(Clone, Debug, PartialEq)]
struct Count {
    total: u32,
    is_paused: bool,
    has_sent: bool,
}

#[derive(Clone, Debug, PartialEq)]
enum Action {
    Add(u32),
    Send,
}

fn reduce(state: &Count, action: &Action) -> Count {
    let mut next = state.clone();
    match action {
        Action::Add(amount) => next.total += amount,
        Action::Send => next.has_sent = true,
    }
    next
}

fn has_sent(state: &Count) -> bool {
    state.has_sent
}

fn is_paused(state: &Count) -> bool {
    state.is_paused
}

fn start() -> Count {
    Count {
        total: 0,
        is_paused: false,
        has_sent: false,
    }
}

fn session() -> SessionConfig<Count, Action> {
    let script = vec![
        SessionStep::new(300.0, Action::Add(1)),
        SessionStep::new(500.0, Action::Send)
            .by(StepBy::Person)
            .answered_when(has_sent)
            .press("send"),
        SessionStep::new(200.0, Action::Add(2)).by(StepBy::Demo),
    ];
    let resting = Count {
        total: 3,
        is_paused: false,
        has_sent: true,
    };
    SessionConfig::new(reduce, start(), resting, script, 4000.0).hold_while(is_paused)
}

#[test]
fn the_agent_plays_unless_held() {
    assert_eq!(plan_of(Some(StepBy::Agent), true, false, false), Plan::Play);
    assert_eq!(
        plan_of(Some(StepBy::Agent), false, false, false),
        Plan::Play
    );
    assert_eq!(plan_of(Some(StepBy::Agent), true, false, true), Plan::Wait);
}

#[test]
fn a_demo_step_passes_once_the_person_took_over() {
    assert_eq!(plan_of(Some(StepBy::Demo), true, false, false), Plan::Play);
    assert_eq!(plan_of(Some(StepBy::Demo), false, false, false), Plan::Skip);
}

#[test]
fn a_person_step_waits_for_the_person() {
    assert_eq!(
        plan_of(Some(StepBy::Person), true, false, false),
        Plan::Play
    );
    assert_eq!(
        plan_of(Some(StepBy::Person), false, false, false),
        Plan::Wait
    );
    assert_eq!(
        plan_of(Some(StepBy::Person), false, true, false),
        Plan::Skip
    );
    assert_eq!(plan_of(Some(StepBy::Person), true, true, true), Plan::Skip);
}

#[test]
fn the_end_loops_only_while_the_demonstration_runs() {
    assert_eq!(plan_of(None, true, false, false), Plan::Loop);
    assert_eq!(plan_of(None, false, false, false), Plan::Stop);
    assert!(Plan::Stop.is_idle());
    assert!(Plan::Wait.is_idle());
    assert!(!Plan::Skip.is_idle());
}

#[test]
fn the_wait_follows_the_plan() {
    assert_eq!(delay_of(Plan::Play, 300.0, 4000.0), 300.0);
    assert_eq!(delay_of(Plan::Skip, 300.0, 4000.0), 0.0);
    assert_eq!(delay_of(Plan::Loop, 300.0, 4000.0), 4000.0);
}

#[test]
fn the_plan_reads_the_state() {
    let session = session();
    let engine = Engine::new(start());
    assert_eq!(session.plan_at(&engine, true), Plan::Play);
    let paused = Count {
        is_paused: true,
        ..start()
    };
    let held = Engine::new(paused);
    assert_eq!(session.plan_at(&held, true), Plan::Wait);
    let answered = Count {
        has_sent: true,
        ..start()
    };
    let at_person = Engine::new(answered).skipped();
    assert_eq!(session.plan_at(&at_person, false), Plan::Skip);
    let at_end = Engine::new(start()).skipped().skipped().skipped();
    assert!(session.is_finished(&at_end));
    assert_eq!(session.plan_at(&at_end, true), Plan::Loop);
    assert_eq!(session.delay_at(3, Plan::Loop), 4000.0);
    assert_eq!(session.delay_at(1, Plan::Play), 500.0);
}

#[test]
fn a_pressed_control_shows_only_in_the_demonstration() {
    let session = session();
    assert_eq!(
        session.firing_of(1, Plan::Play, true),
        Firing::Press("send", Action::Send)
    );
    assert_eq!(
        session.firing_of(1, Plan::Play, false),
        Firing::Play(Action::Send)
    );
    assert_eq!(
        session.firing_of(0, Plan::Play, true),
        Firing::Play(Action::Add(1))
    );
    assert_eq!(session.firing_of(2, Plan::Skip, false), Firing::Skip);
    assert_eq!(session.firing_of(3, Plan::Loop, true), Firing::Restart);
}

#[test]
fn the_engine_moves_through_the_rounds() {
    let session = session();
    let engine = Engine::new(start());
    let added = session.reduce(&engine.state, &Action::Add(1));
    let played = engine.played(added);
    assert_eq!(played.cursor, 1);
    assert_eq!(played.state.total, 1);
    let acted = played.clone().acted(start());
    assert_eq!(acted.cursor, 1);
    let restarted = played.restarted(start());
    assert_eq!(restarted.round, 1);
    assert_eq!(restarted.cursor, 0);
    let resting_cursor = session.resting_cursor();
    let at_rest = restarted.restarted_at_rest(session.resting.clone(), resting_cursor);
    assert_eq!(at_rest.round, 2);
    assert_eq!(at_rest.cursor, 3);
    assert!(session.is_finished(&at_rest));
}

#[test]
fn a_held_wait_takes_up_where_it_stopped() {
    let key = WaitKey {
        round: 0,
        cursor: 1,
        plan: Plan::Play,
    };
    let other = WaitKey { cursor: 2, ..key };
    let scheduled = PendingWait::scheduled(key, 500.0, 1000.0);
    let held = scheduled.held_at(1200.0);
    assert_eq!(held.step, PendingStep::scheduled(300.0, 1000.0));
    assert_eq!(remaining_of(Some(held), key, 500.0), 300.0);
    assert_eq!(remaining_of(Some(held), other, 200.0), 200.0);
    assert_eq!(remaining_of(None, key, 500.0), 500.0);
    let late = scheduled.held_at(2000.0);
    assert_eq!(late.step.remaining, 0.0);
    let cut = PendingWait::cut_while_pressed(key);
    assert_eq!(remaining_of(Some(cut), key, 500.0), 0.0);
}
