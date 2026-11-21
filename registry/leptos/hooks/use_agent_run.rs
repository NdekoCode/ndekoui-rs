//! The hooks an agent run's views share, as ndekoui's `use-agent-run`: the
//! run a store holds, the page's time on clocks every view shares, whether
//! the page shows, and a scripted run played the way a backend streams one.

#![allow(dead_code, reason = "a project uses only some of the hooks")]

use std::cell::{Cell, RefCell};
use std::collections::HashMap;
use std::rc::Rc;
use std::sync::Arc;
use std::time::Duration;

use leptos::prelude::*;
use ndekoui_leptos::time::now_ms;
pub use ndekoui_leptos::visibility::use_document_visible;

use crate::components::lib::agent_run::{RunEvent, RunSnapshot, RunStore, create_run_store};

/// `useRunSnapshot`: the run `store` holds, kept up as its events come.
pub fn use_run_snapshot(store: RunStore) -> Signal<RunSnapshot> {
    let snapshot = RwSignal::new(store.snapshot());
    let source = store.clone();
    let unsubscribe = store.subscribe(move || {
        let current = source.snapshot();
        snapshot.try_set(current);
    });
    on_cleanup(unsubscribe);
    snapshot.into()
}

type ClockListener = Rc<dyn Fn(f64)>;

/// A clock every caller with the same interval shares: it reads the page's
/// time each interval while anyone listens, so they all tick together.
struct Clock {
    now: f64,
    listeners: Vec<(u64, ClockListener)>,
    timer: Option<IntervalHandle>,
}

thread_local! {
    static CLOCKS: RefCell<HashMap<u64, Clock>> = RefCell::new(HashMap::new());
    static NEXT_LISTENER: Cell<u64> = const { Cell::new(0) };
}

fn new_clock() -> Clock {
    Clock {
        now: now_ms(),
        listeners: Vec::new(),
        timer: None,
    }
}

/// The time the clock of `interval_ms` read last, made now when it is new.
fn clock_now_of(interval_ms: u64) -> f64 {
    CLOCKS.with(|clocks| {
        let mut clocks = clocks.borrow_mut();
        let clock = clocks.entry(interval_ms).or_insert_with(new_clock);
        clock.now
    })
}

/// Reads the page's time on the clock of `interval_ms`, then tells each of
/// its listeners.
fn tick(interval_ms: u64) {
    let time = now_ms();
    let listeners = CLOCKS.with(|clocks| {
        let mut clocks = clocks.borrow_mut();
        let Some(clock) = clocks.get_mut(&interval_ms) else {
            return Vec::new();
        };
        clock.now = time;
        clock.listeners.clone()
    });
    for (_, listener) in listeners {
        listener(time);
    }
}

fn next_listener_number() -> u64 {
    NEXT_LISTENER.with(|next| {
        let number = next.get();
        next.set(number + 1);
        number
    })
}

/// Listens to the clock of `interval_ms`, which starts ticking with its
/// first listener. It returns the listener's number.
fn subscribe_to_clock(interval_ms: u64, listener: ClockListener) -> u64 {
    let number = next_listener_number();
    CLOCKS.with(|clocks| {
        let mut clocks = clocks.borrow_mut();
        let clock = clocks.entry(interval_ms).or_insert_with(new_clock);
        clock.listeners.push((number, listener));
        let is_first_listener = clock.timer.is_none();
        if !is_first_listener {
            return;
        }
        clock.now = now_ms();
        let every = Duration::from_millis(interval_ms);
        let timer = set_interval_with_handle(move || tick(interval_ms), every);
        clock.timer = timer.ok();
    });
    number
}

/// Stops listening, and stops the clock once nobody listens.
fn unsubscribe_from_clock(interval_ms: u64, number: u64) {
    CLOCKS.with(|clocks| {
        let mut clocks = clocks.borrow_mut();
        let Some(clock) = clocks.get_mut(&interval_ms) else {
            return;
        };
        clock.listeners.retain(|(other, _)| *other != number);
        let has_listeners = !clock.listeners.is_empty();
        if has_listeners {
            return;
        }
        let Some(timer) = clock.timer.take() else {
            return;
        };
        timer.clear();
    });
}

/// `ClockGateContext`: off screen, every clock under a closed gate holds
/// still, so nothing redraws where nobody looks. Without a gate, clocks
/// tick.
#[derive(Clone, Copy)]
pub struct ClockGateContext(pub Signal<bool>);

fn is_gate_open(gate: Option<ClockGateContext>) -> bool {
    let Some(ClockGateContext(is_open)) = gate else {
        return true;
    };
    is_open.get()
}

/// Keeps `now` on the clock of `interval_ms` until the running effect
/// cleans up.
fn follow_clock(interval_ms: u64, now: RwSignal<f64>) {
    let listener: ClockListener = Rc::new(move |time| {
        now.try_set(time);
    });
    let number = subscribe_to_clock(interval_ms, listener);
    on_cleanup(move || unsubscribe_from_clock(interval_ms, number));
}

/// `useNow`: the page's time, read again every `interval_ms` while
/// `is_active` and the nearest gate are open; it holds still otherwise. It
/// is 0 while the page is first drawn, as on the server.
pub fn use_now(interval_ms: u64, is_active: impl Into<Signal<bool>>) -> Signal<f64> {
    let is_active = is_active.into();
    let gate = use_context::<ClockGateContext>();
    let is_ticking = Memo::new(move |_| {
        let is_running = is_active.get();
        let is_open = is_gate_open(gate);
        is_running && is_open
    });
    let now = RwSignal::new(0.0);
    // Effects run after mount, and never on the server.
    Effect::new(move |_| {
        let should_tick = is_ticking.get();
        if should_tick {
            follow_clock(interval_ms, now);
        }
        // Read after following: the clock's first listener sets its time.
        let clock_now = clock_now_of(interval_ms);
        now.set(clock_now);
    });
    now.into()
}

/// One step of a scripted run: an event, played `after` milliseconds after
/// the step before it.
#[derive(Clone, Debug, PartialEq)]
pub struct RunScriptStep {
    /// Milliseconds after the previous step.
    pub after: u64,
    pub event: RunEvent,
}

/// How `use_run_script` plays its script.
#[derive(Clone)]
pub struct RunScriptOptions {
    /// The run the script starts from, and starts again from.
    pub initial: RunSnapshot,
    /// False while the view is off screen: the script holds its place and
    /// picks up from there.
    pub is_active: Signal<bool>,
    /// Starts again from `initial` this long after the last step. Without
    /// it, the run stays at its end.
    pub loop_after: Option<u64>,
}

impl RunScriptOptions {
    /// A script that starts from `initial`, plays while it can and stays at
    /// its end.
    pub fn new(initial: RunSnapshot) -> Self {
        Self {
            initial,
            is_active: Signal::stored(true),
            loop_after: None,
        }
    }
}

/// What `use_run_script` gives: the store it plays into, the run as it
/// stands, a way to start over, and whether a script that does not loop
/// has played its last step.
#[derive(Clone)]
pub struct RunScript {
    pub store: RunStore,
    pub snapshot: Signal<RunSnapshot>,
    pub restart: Callback<()>,
    pub is_finished: Signal<bool>,
}

/// The wait under way: what is left of it, from when it was scheduled.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Pending {
    remaining: f64,
    scheduled_at: f64,
}

/// `Math.max(0, value)`.
fn at_least_zero(value: f64) -> f64 {
    let is_positive = value > 0.0;
    if is_positive {
        return value;
    }
    0.0
}

/// The wait in whole milliseconds, as a timer takes it.
fn wait_of(remaining: f64) -> Duration {
    let whole = remaining.floor();
    let milliseconds = whole as u64;
    Duration::from_millis(milliseconds)
}

/// Plays a script into a store, one step after another.
#[derive(Clone)]
struct Player {
    store: RunStore,
    script: Arc<Vec<RunScriptStep>>,
    initial: Arc<RunSnapshot>,
    loop_after: Option<u64>,
    next_index: StoredValue<usize>,
    pending: StoredValue<Option<Pending>>,
    timer: StoredValue<Option<TimeoutHandle>>,
    round: RwSignal<u64>,
    is_finished: RwSignal<bool>,
}

impl Player {
    fn play_next(self) {
        let index = self.next_index.get_value();
        let step = self.script.get(index).cloned();
        let Some(step) = step else {
            self.finish();
            return;
        };
        let player = self.clone();
        let delay = step.after as f64;
        self.schedule(delay, move || {
            player.store.dispatch(step.event);
            player.next_index.update_value(|index| *index += 1);
            player.play_next();
        });
    }

    fn finish(self) {
        let Some(loop_after) = self.loop_after else {
            self.is_finished.set(true);
            return;
        };
        let player = self.clone();
        let delay = loop_after as f64;
        self.schedule(delay, move || {
            let initial = RunSnapshot::clone(&player.initial);
            player.store.dispatch(RunEvent::Reset(initial));
            player.next_index.set_value(0);
            player.round.update(|round| *round += 1);
        });
    }

    /// Runs `run` after `delay`, or after what is left of a wait that was
    /// held.
    fn schedule(&self, delay: f64, run: impl FnOnce() + 'static) {
        let saved = self.pending.get_value();
        let remaining = saved.map_or(delay, |saved| saved.remaining);
        let pending = Pending {
            remaining,
            scheduled_at: now_ms(),
        };
        self.pending.set_value(Some(pending));
        let pending_wait = self.pending;
        let fire = move || {
            pending_wait.set_value(None);
            run();
        };
        let timer = set_timeout_with_handle(fire, wait_of(remaining));
        self.timer.set_value(timer.ok());
    }

    /// Stops the wait under way and keeps what is left of it.
    fn hold(&self) {
        let timer = self.timer.try_update_value(Option::take).flatten();
        if let Some(timer) = timer {
            timer.clear();
        }
        let Some(Some(saved)) = self.pending.try_get_value() else {
            return;
        };
        let spent = now_ms() - saved.scheduled_at;
        let left = saved.remaining - spent;
        let held = Pending {
            remaining: at_least_zero(left),
            scheduled_at: saved.scheduled_at,
        };
        self.pending.try_set_value(Some(held));
    }
}

/// `useRunScript`: plays a scripted run into a store, the way a backend
/// would stream it, for previews and demos. It holds while inactive or while
/// the tab is hidden, and loops when asked to.
pub fn use_run_script(script: Vec<RunScriptStep>, options: RunScriptOptions) -> RunScript {
    let RunScriptOptions {
        initial,
        is_active,
        loop_after,
    } = options;
    let store = create_run_store(initial.clone());
    let round = RwSignal::new(0_u64);
    let is_finished = RwSignal::new(false);
    let is_visible = use_document_visible();
    let should_play = Memo::new(move |_| {
        let is_running = is_active.get();
        let is_shown = is_visible.get();
        is_running && is_shown
    });
    let player = Player {
        store: store.clone(),
        script: Arc::new(script),
        initial: Arc::new(initial),
        loop_after,
        next_index: StoredValue::new(0),
        pending: StoredValue::new(None),
        timer: StoredValue::new(None),
        round,
        is_finished,
    };
    let effect_player = player.clone();
    // Effects run after mount, and never on the server.
    Effect::new(move |_| {
        round.track();
        let is_playing = should_play.get();
        if !is_playing {
            return;
        }
        let held = effect_player.clone();
        on_cleanup(move || held.hold());
        effect_player.clone().play_next();
    });
    let restart_player = player;
    let restart = Callback::new(move |()| {
        restart_player.pending.set_value(None);
        restart_player.next_index.set_value(0);
        let initial = RunSnapshot::clone(&restart_player.initial);
        restart_player.store.dispatch(RunEvent::Reset(initial));
        is_finished.set(false);
        round.update(|round| *round += 1);
    });
    let snapshot = use_run_snapshot(store.clone());
    RunScript {
        store,
        snapshot,
        restart,
        is_finished: is_finished.into(),
    }
}
