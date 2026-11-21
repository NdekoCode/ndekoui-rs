//! The hooks an agent run's views share, as ndekoui's `use-agent-run`: the
//! run a store holds, the page's time on clocks every view shares, whether
//! the page shows, and a scripted run played the way a backend streams one.
//! The page keeps the time, so the clocks and the script work on the web,
//! the desktop and mobile alike.

#![allow(dead_code, reason = "a project uses only some of the hooks")]

use std::cell::{Cell, RefCell};
use std::collections::HashMap;
use std::rc::Rc;

use dioxus::core::{Runtime, Task, schedule_update, spawn_forever};
use dioxus::prelude::*;
use ndekoui_dioxus::time::{Ticker, now_ms, wait_ms};
pub use ndekoui_dioxus::visibility::use_document_visible;

use crate::components::lib::agent_run::{RunEvent, RunSnapshot, RunStore, create_run_store};

/// Stops following a store when the component that follows it goes away.
struct StoreSubscription {
    unsubscribe: Option<Box<dyn FnOnce()>>,
}

impl Drop for StoreSubscription {
    fn drop(&mut self) {
        let unsubscribe = self.unsubscribe.take();
        if let Some(unsubscribe) = unsubscribe {
            unsubscribe();
        }
    }
}

/// Draws the calling component again after each event of `store`.
fn follow_store(store: &RunStore) -> Rc<StoreSubscription> {
    let update = schedule_update();
    let unsubscribe = store.subscribe(move || update());
    let subscription = StoreSubscription {
        unsubscribe: Some(Box::new(unsubscribe)),
    };
    Rc::new(subscription)
}

/// `useRunSnapshot`: the run `store` holds. The calling component draws
/// again after each of its events. It follows the store of its first render.
pub fn use_run_snapshot(store: RunStore) -> RunSnapshot {
    let (followed, _subscription) = use_hook(move || {
        let subscription = follow_store(&store);
        (store, subscription)
    });
    followed.snapshot()
}

type ClockListener = Rc<dyn Fn(f64)>;

/// A clock every caller with the same interval shares: it reads the page's
/// time each interval while anyone listens, so they all tick together.
struct Clock {
    now: f64,
    listeners: Vec<(u64, ClockListener)>,
    task: Option<Task>,
}

thread_local! {
    static CLOCKS: RefCell<HashMap<u64, Clock>> = RefCell::new(HashMap::new());
    static NEXT_LISTENER: Cell<u64> = const { Cell::new(0) };
}

fn new_clock() -> Clock {
    Clock {
        now: now_ms(),
        listeners: Vec::new(),
        task: None,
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

/// Ticks the clock of `interval_ms` each interval, until its task stops.
async fn run_clock(interval_ms: u64) {
    let mut ticker = Ticker::every_ms(interval_ms);
    while ticker.next().await {
        tick(interval_ms);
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
        let is_first_listener = clock.task.is_none();
        if !is_first_listener {
            return;
        }
        clock.now = now_ms();
        // Every caller shares the clock, so its task belongs to none of them.
        let task = spawn_forever(run_clock(interval_ms));
        clock.task = Some(task);
    });
    number
}

/// Stops listening, and stops the clock once nobody listens.
fn unsubscribe_from_clock(interval_ms: u64, number: u64) {
    let idle_task = CLOCKS.with(|clocks| {
        let mut clocks = clocks.borrow_mut();
        let clock = clocks.get_mut(&interval_ms)?;
        clock.listeners.retain(|(other, _)| *other != number);
        let has_listeners = !clock.listeners.is_empty();
        if has_listeners {
            return None;
        }
        clock.task.take()
    });
    let Some(task) = idle_task else {
        return;
    };
    stop_clock(task);
}

/// Stops a clock's task, which clears the page's timer. When the app closes,
/// its runtime drops every task itself.
fn stop_clock(task: Task) {
    let runtime = Runtime::try_current();
    let is_app_running = runtime.is_some();
    if !is_app_running {
        return;
    }
    task.cancel();
}

/// `ClockGateContext`: off screen, every clock under a closed gate holds
/// still, so nothing draws again where nobody looks. Without a gate, clocks
/// tick.
#[derive(Clone, Copy)]
pub struct ClockGateContext(pub ReadSignal<bool>);

fn is_gate_open(gate: Option<ClockGateContext>) -> bool {
    let Some(ClockGateContext(is_open)) = gate else {
        return true;
    };
    is_open()
}

/// Keeps a component's time on the clock of its interval, until dropped.
struct ClockSubscription {
    interval_ms: u64,
    number: u64,
}

impl ClockSubscription {
    fn start(interval_ms: u64, now: Signal<f64>) -> Self {
        let listener: ClockListener = Rc::new(move |time| {
            let mut now = now;
            let written = now.try_write();
            let Ok(mut value) = written else {
                return;
            };
            *value = time;
        });
        let number = subscribe_to_clock(interval_ms, listener);
        Self {
            interval_ms,
            number,
        }
    }
}

impl Drop for ClockSubscription {
    fn drop(&mut self) {
        unsubscribe_from_clock(self.interval_ms, self.number);
    }
}

/// `useNow`: the page's time, read again every `interval_ms` while
/// `is_active` and the nearest gate are open; it holds still otherwise. It
/// is 0 while the page is first drawn, as on the server.
pub fn use_now(interval_ms: u64, is_active: bool) -> ReadSignal<f64> {
    let gate = try_use_context::<ClockGateContext>();
    let is_open = is_gate_open(gate);
    let is_ticking = is_active && is_open;
    let mut now = use_signal(|| 0.0);
    let followed = use_hook(|| Rc::new(RefCell::new(None::<ClockSubscription>)));
    // Effects run after mount, and never on the server.
    use_effect(use_reactive!(|interval_ms, is_ticking| {
        let mut subscription = followed.borrow_mut();
        // Dropping the clock followed so far stops following it.
        subscription.take();
        if is_ticking {
            let started = ClockSubscription::start(interval_ms, now);
            *subscription = Some(started);
        }
        drop(subscription);
        // Read after following: the clock's first listener sets its time.
        let clock_now = clock_now_of(interval_ms);
        now.set(clock_now);
    }));
    use_hook(|| ReadSignal::new(now))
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
#[derive(Clone, Debug, PartialEq)]
pub struct RunScriptOptions {
    /// The run the script starts from, and starts again from.
    pub initial: RunSnapshot,
    /// False while the view is off screen: the script holds its place and
    /// picks up from there.
    pub is_active: bool,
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
            is_active: true,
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
    pub snapshot: RunSnapshot,
    pub restart: Callback<()>,
    pub is_finished: bool,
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
fn wait_of(remaining: f64) -> u64 {
    let whole = remaining.floor();
    whole as u64
}

/// Plays a script into a store, one step after another. Its waits belong
/// to the component, so they stop when it goes away.
struct Player {
    store: RunStore,
    script: Vec<RunScriptStep>,
    initial: RunSnapshot,
    loop_after: Option<u64>,
    next_index: Cell<usize>,
    pending: Cell<Option<Pending>>,
    timer: Cell<Option<Task>>,
    round: Signal<u64>,
    is_finished: Signal<bool>,
}

impl Player {
    fn play_next(self: &Rc<Self>) {
        let index = self.next_index.get();
        let step = self.script.get(index).cloned();
        let Some(step) = step else {
            self.finish();
            return;
        };
        let player = Rc::clone(self);
        let delay = step.after as f64;
        self.schedule(delay, move || {
            player.store.dispatch(step.event);
            let current = player.next_index.get();
            let next = current + 1;
            player.next_index.set(next);
            player.play_next();
        });
    }

    fn finish(self: &Rc<Self>) {
        let Some(loop_after) = self.loop_after else {
            let mut is_finished = self.is_finished;
            is_finished.set(true);
            return;
        };
        let player = Rc::clone(self);
        let delay = loop_after as f64;
        self.schedule(delay, move || {
            let initial = player.initial.clone();
            player.store.dispatch(RunEvent::Reset(initial));
            player.next_index.set(0);
            let mut round = player.round;
            round += 1;
        });
    }

    /// Runs `run` after `delay`, or after what is left of a wait that was
    /// held.
    fn schedule(self: &Rc<Self>, delay: f64, run: impl FnOnce() + 'static) {
        let saved = self.pending.get();
        let remaining = saved.map_or(delay, |saved| saved.remaining);
        let pending = Pending {
            remaining,
            scheduled_at: now_ms(),
        };
        self.pending.set(Some(pending));
        let player = Rc::clone(self);
        let wait = wait_of(remaining);
        let waiting = async move {
            wait_ms(wait).await;
            player.timer.set(None);
            player.pending.set(None);
            run();
        };
        let timer = spawn(waiting);
        self.timer.set(Some(timer));
    }

    /// Stops the wait under way and keeps what is left of it, as React
    /// cleans up the effect that played it.
    fn hold(&self) {
        let timer = self.timer.take();
        let Some(timer) = timer else {
            return;
        };
        timer.cancel();
        let saved = self.pending.get();
        let Some(saved) = saved else {
            return;
        };
        let spent = now_ms() - saved.scheduled_at;
        let left = saved.remaining - spent;
        let held = Pending {
            remaining: at_least_zero(left),
            scheduled_at: saved.scheduled_at,
        };
        self.pending.set(Some(held));
    }

    /// Drops the wait under way and starts the run over from `initial`.
    fn restart(&self) {
        let timer = self.timer.take();
        if let Some(timer) = timer {
            timer.cancel();
        }
        self.pending.set(None);
        self.next_index.set(0);
        let initial = self.initial.clone();
        self.store.dispatch(RunEvent::Reset(initial));
    }
}

/// `useRunScript`: plays a scripted run into a store, the way a backend
/// would stream it, for previews and demos. It holds while inactive or while
/// the tab is hidden, and loops when asked to. The script and the run it
/// starts from are the ones of the first render.
pub fn use_run_script(script: Vec<RunScriptStep>, options: RunScriptOptions) -> RunScript {
    let RunScriptOptions {
        initial,
        is_active,
        loop_after,
    } = options;
    let mut round = use_signal(|| 0_u64);
    let mut is_finished = use_signal(|| false);
    let is_visible = use_document_visible();
    let player = use_hook(move || {
        let store = create_run_store(initial.clone());
        let player = Player {
            store,
            script,
            initial,
            loop_after,
            next_index: Cell::new(0),
            pending: Cell::new(None),
            timer: Cell::new(None),
            round,
            is_finished,
        };
        Rc::new(player)
    });
    let is_shown = is_visible();
    let should_play = is_active && is_shown;
    let effect_player = Rc::clone(&player);
    // Effects run after mount, and never on the server.
    use_effect(use_reactive!(|should_play| {
        // Each new round plays the script again.
        let _round = round();
        effect_player.hold();
        if !should_play {
            return;
        }
        effect_player.play_next();
    }));
    let restart_player = Rc::clone(&player);
    let restart = use_callback(move |()| {
        restart_player.restart();
        is_finished.set(false);
        round += 1;
    });
    let store = player.store.clone();
    let snapshot = use_run_snapshot(store.clone());
    RunScript {
        store,
        snapshot,
        restart,
        is_finished: is_finished(),
    }
}
