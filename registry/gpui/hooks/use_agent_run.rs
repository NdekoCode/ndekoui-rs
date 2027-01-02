#![allow(dead_code, reason = "a project uses only some of the hooks")]

use std::cell::{Cell, RefCell};
use std::collections::HashMap;
use std::rc::Rc;

use ndekoui_gpui::prelude::*;
use ndekoui_gpui::time::{now_ms, wait_ms};
pub use ndekoui_gpui::visibility::use_document_visible;

use crate::components::lib::agent_run::{RunEvent, RunSnapshot, RunStore, create_run_store};

thread_local! {
    /// A store wants listeners that any thread could call, and a signal stays on this one: the
    /// listener keeps a number, and the signal waits here.
    static TURNS: RefCell<HashMap<u64, Signal<u64>>> = RefCell::new(HashMap::new());
    static NEXT_TURN: Cell<u64> = const { Cell::new(0) };
}

fn draw_again(number: u64) {
    let turn = TURNS.with_borrow(|turns| turns.get(&number).copied());
    let Some(turn) = turn else {
        return;
    };
    if let Ok(mut turn) = turn.try_write() {
        *turn += 1;
    }
}

struct StoreSubscription {
    number: u64,
    unsubscribe: Option<Box<dyn FnOnce()>>,
}

impl StoreSubscription {
    fn start(store: &RunStore) -> Self {
        let number = NEXT_TURN.get();
        NEXT_TURN.set(number + 1);
        let turn = Signal::new(0);
        TURNS.with_borrow_mut(|turns| turns.insert(number, turn));
        let unsubscribe = store.subscribe(move || draw_again(number));
        Self {
            number,
            unsubscribe: Some(Box::new(unsubscribe)),
        }
    }
}

impl Drop for StoreSubscription {
    fn drop(&mut self) {
        TURNS.with_borrow_mut(|turns| turns.remove(&self.number));
        if let Some(unsubscribe) = self.unsubscribe.take() {
            unsubscribe();
        }
    }
}

#[track_caller]
pub fn use_run_snapshot(window: &mut Window, cx: &mut App, store: RunStore) -> RunSnapshot {
    let (followed, _subscription) = use_hook(window, cx, || {
        let subscription = StoreSubscription::start(&store);
        (store, Rc::new(subscription))
    });
    followed.snapshot()
}

#[derive(Clone, Copy)]
pub struct ClockGateContext(pub ReadSignal<bool>);

fn is_gate_open(gate: Option<ClockGateContext>) -> bool {
    let Some(ClockGateContext(is_open)) = gate else {
        return true;
    };
    is_open.get()
}

/// Beats on the multiples of the interval, so that every clock of a page changes together.
async fn run_clock(interval_ms: u64, now: Signal<f64>) {
    let interval_ms = interval_ms.max(1);
    let interval = interval_ms as f64;
    loop {
        let since_beat = now_ms() % interval;
        let left = interval - since_beat;
        wait_ms(left.ceil() as u64).await;
        now.set(now_ms());
    }
}

#[track_caller]
pub fn use_now(
    window: &mut Window,
    cx: &mut App,
    interval_ms: u64,
    is_active: bool,
) -> ReadSignal<f64> {
    let gate = try_use_context::<ClockGateContext>(window, cx);
    let is_ticking = is_active && is_gate_open(gate);
    let now = use_signal(window, cx, || 0.0);
    let clock = use_hook(window, cx, || Rc::new(Cell::new(None::<Task>)));
    let deps = (interval_ms, is_ticking);
    use_reactive_effect(window, cx, deps, move |(interval_ms, is_ticking)| {
        if let Some(task) = clock.take() {
            task.cancel();
        }
        now.set(now_ms());
        if is_ticking {
            let task = spawn(run_clock(interval_ms, now));
            clock.set(Some(task));
        }
    });
    now
}

#[derive(Clone, Debug, PartialEq)]
pub struct RunScriptStep {
    pub after: u64,
    pub event: RunEvent,
}

#[derive(Clone, Debug, PartialEq)]
pub struct RunScriptOptions {
    pub initial: RunSnapshot,
    pub is_active: bool,
    pub loop_after: Option<u64>,
}

impl RunScriptOptions {
    pub fn new(initial: RunSnapshot) -> Self {
        Self {
            initial,
            is_active: true,
            loop_after: None,
        }
    }
}

#[derive(Clone)]
pub struct RunScript {
    pub store: RunStore,
    pub snapshot: RunSnapshot,
    pub restart: Callback<()>,
    pub is_finished: bool,
}

#[derive(Clone, Copy, Debug, PartialEq)]
struct Pending {
    remaining: f64,
    scheduled_at: f64,
}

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
            player.next_index.set(current + 1);
            player.play_next();
        });
    }

    fn finish(self: &Rc<Self>) {
        let Some(loop_after) = self.loop_after else {
            self.is_finished.set(true);
            return;
        };
        let player = Rc::clone(self);
        let delay = loop_after as f64;
        self.schedule(delay, move || {
            let initial = player.initial.clone();
            player.store.dispatch(RunEvent::Reset(initial));
            player.next_index.set(0);
            player.round.with_mut(|round| *round += 1);
        });
    }

    fn schedule(self: &Rc<Self>, delay: f64, run: impl FnOnce() + 'static) {
        let saved = self.pending.get();
        let remaining = saved.map_or(delay, |saved| saved.remaining);
        let pending = Pending {
            remaining,
            scheduled_at: now_ms(),
        };
        self.pending.set(Some(pending));
        let player = Rc::clone(self);
        let wait = remaining.floor() as u64;
        let waiting = async move {
            wait_ms(wait).await;
            player.timer.set(None);
            player.pending.set(None);
            run();
        };
        let timer = spawn(waiting);
        self.timer.set(Some(timer));
    }

    fn hold(&self) {
        let Some(timer) = self.timer.take() else {
            return;
        };
        timer.cancel();
        let Some(saved) = self.pending.get() else {
            return;
        };
        let spent = now_ms() - saved.scheduled_at;
        let left = saved.remaining - spent;
        let held = Pending {
            remaining: left.max(0.0),
            scheduled_at: saved.scheduled_at,
        };
        self.pending.set(Some(held));
    }

    fn restart(&self) {
        if let Some(timer) = self.timer.take() {
            timer.cancel();
        }
        self.pending.set(None);
        self.next_index.set(0);
        let initial = self.initial.clone();
        self.store.dispatch(RunEvent::Reset(initial));
    }
}

#[track_caller]
pub fn use_run_script(
    window: &mut Window,
    cx: &mut App,
    script: Vec<RunScriptStep>,
    options: RunScriptOptions,
) -> RunScript {
    let RunScriptOptions {
        initial,
        is_active,
        loop_after,
    } = options;
    let round = use_signal(window, cx, || 0_u64);
    let is_finished = use_signal(window, cx, || false);
    let is_visible = use_document_visible(window, cx);
    let player = use_hook(window, cx, || {
        Rc::new(Player {
            store: create_run_store(initial.clone()),
            script,
            initial,
            loop_after,
            next_index: Cell::new(0),
            pending: Cell::new(None),
            timer: Cell::new(None),
            round,
            is_finished,
        })
    });
    let should_play = is_active && is_visible.get();
    let deps = (should_play, round.get());
    let effect_player = Rc::clone(&player);
    use_reactive_effect(window, cx, deps, move |(should_play, _round)| {
        effect_player.hold();
        if should_play {
            effect_player.play_next();
        }
    });
    let restart_player = Rc::clone(&player);
    let restart = use_callback(window, cx, move |()| {
        restart_player.restart();
        is_finished.set(false);
        round.with_mut(|round| *round += 1);
    });
    let store = player.store.clone();
    let snapshot = use_run_snapshot(window, cx, store.clone());
    RunScript {
        store,
        snapshot,
        restart,
        is_finished: is_finished.get(),
    }
}
