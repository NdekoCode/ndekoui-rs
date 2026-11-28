//! A scripted session played into a reducer while a block is on screen, for
//! Dioxus, as ndekoui's `useSession`. The agent's part always plays; the
//! person's part is demonstrated until the first press or key inside the
//! block, then waits for the person. Under reduced motion nothing plays and
//! the block shows its resting state.
//!
//! ```ignore
//! let config = SessionConfig::new(reduce, INITIAL, resting(), script(), 4000.0);
//! let session = use_session(config);
//! let state = session.state();
//! rsx! {
//!     div {
//!         "data-ndekoui-autoplay": session.mark(),
//!         onmounted: move |event| session.on_mounted(event),
//!     }
//! }
//! ```

use dioxus::core::Task;
use dioxus::prelude::*;
use ndekoui_core::session::{Engine, Firing, PendingWait, WaitKey, remaining_of};
pub use ndekoui_core::session::{PRESS_LEAD_MS, SessionConfig, SessionStep, StepBy};

use crate::autoplay::{Autoplay, AutoplayOptions, use_autoplay};
use crate::motion::use_prefers_reduced_motion;
use crate::time::{now_ms, wait_ms};
use crate::visibility::use_document_visible;

/// What `use_session` gives the block: give its element `mark()` as its
/// `data-ndekoui-autoplay` attribute, and its `onmounted` event.
pub struct Session<S: 'static, A: 'static> {
    autoplay: Autoplay,
    config: CopyValue<SessionConfig<S, A>>,
    engine: Signal<Engine<S>>,
    pressed: Signal<Option<&'static str>>,
    pending: CopyValue<Option<PendingWait>>,
    /// The wait that runs now, and its key.
    running: CopyValue<Option<(WaitKey, Task)>>,
    /// Whether the running wait shows its control pressed.
    is_pressing: CopyValue<bool>,
    should_reduce_motion: ReadSignal<bool>,
}

impl<S: 'static, A: 'static> Clone for Session<S, A> {
    fn clone(&self) -> Self {
        *self
    }
}

impl<S: 'static, A: 'static> Copy for Session<S, A> {}

impl<S, A> Session<S, A>
where
    S: Clone + 'static,
    A: Clone + 'static,
{
    /// The value of the block's `data-ndekoui-autoplay` attribute, once it
    /// has mounted.
    pub fn mark(&self) -> Option<String> {
        self.autoplay.mark()
    }

    /// Give it the block's `onmounted` event.
    pub fn on_mounted(&self, event: MountedEvent) {
        self.autoplay.on_mounted(event);
    }

    /// Whether enough of the block is on screen.
    pub fn is_in_view(&self) -> bool {
        self.autoplay.is_in_view()
    }

    /// Whether the demonstration still runs.
    pub fn is_autoplaying(&self) -> bool {
        self.autoplay.is_autoplaying()
    }

    /// The session's state.
    pub fn state(&self) -> S {
        self.engine.read().state.clone()
    }

    /// The control the demonstration presses now, if any.
    pub fn pressed(&self) -> Option<&'static str> {
        (self.pressed)()
    }

    /// Whether the script is over.
    pub fn is_finished(&self) -> bool {
        let engine = self.engine.read();
        let config = self.config.read();
        config.is_finished(&engine)
    }

    /// Hands an action of the person's to the reducer, at the same step.
    pub fn act(&self, action: A) {
        let config = self.config;
        self.advance(move |current| {
            let next_state = config.read().reduce(&current.state, &action);
            current.acted(next_state)
        });
    }

    /// Starts a new round from the first state, or from the resting one
    /// under reduced motion.
    pub fn restart(&self) {
        self.cancel_running();
        let mut is_pressing = self.is_pressing;
        is_pressing.set(false);
        let mut pending = self.pending;
        pending.set(None);
        let mut pressed = self.pressed;
        pressed.set(None);
        // Under reduced motion nothing would play from the first state, so
        // a replay keeps the resting one.
        let reduces_motion = *self.should_reduce_motion.peek();
        if reduces_motion {
            let resting = self.config.read().resting.clone();
            let resting_cursor = self.config.read().resting_cursor();
            self.advance(move |current| current.restarted_at_rest(resting, resting_cursor));
            return;
        }
        let initial = self.config.read().initial.clone();
        self.advance(move |current| current.restarted(initial));
        self.autoplay.restart();
    }

    /// Ends the demonstration for good, for a takeover the hook cannot see
    /// by itself.
    pub fn take_over(&self) {
        self.autoplay.take_over();
    }

    /// Moves the engine on with `change`, unless the block is gone.
    fn advance(self, change: impl FnOnce(Engine<S>) -> Engine<S>) {
        let current = self.engine.try_peek().map(|engine| engine.clone());
        let Ok(current) = current else {
            return;
        };
        let next = change(current);
        let mut engine = self.engine;
        engine.set(next);
    }

    /// The action lands, and the session moves to its next step.
    fn play(self, action: &A) {
        let config = self.config;
        self.advance(move |current| {
            let next_state = config.read().reduce(&current.state, action);
            current.played(next_state)
        });
    }

    /// Waits for the step named `key`, then plays it.
    async fn run(self, key: WaitKey, remaining: f64, is_autoplaying: bool) {
        let wait = whole_milliseconds_of(remaining);
        wait_ms(wait).await;
        let mut pending = self.pending;
        pending.set(None);
        let firing = self
            .config
            .read()
            .firing_of(key.cursor, key.plan, is_autoplaying);
        match firing {
            Firing::Restart => {
                let initial = self.config.read().initial.clone();
                self.advance(move |current| current.restarted(initial));
            }
            Firing::Skip => self.advance(Engine::skipped),
            Firing::Play(action) => self.play(&action),
            Firing::Press(control, action) => self.press(control, action).await,
        }
    }

    /// Shows `control` pressed, then lands `action` once the finger is
    /// down.
    async fn press(self, control: &'static str, action: A) {
        let mut is_pressing = self.is_pressing;
        is_pressing.set(true);
        let mut pressed = self.pressed;
        pressed.set(Some(control));
        let lead = whole_milliseconds_of(PRESS_LEAD_MS);
        wait_ms(lead).await;
        is_pressing.set(false);
        pressed.set(None);
        self.play(&action);
    }

    /// Schedules the step named `key`, after what was left of its wait if
    /// it held its place.
    fn schedule(self, key: WaitKey, is_autoplaying: bool) {
        let delay = self.config.read().delay_at(key.cursor, key.plan);
        let saved = *self.pending.peek();
        let remaining = remaining_of(saved, key, delay);
        let now = now_ms();
        let scheduled = PendingWait::scheduled(key, remaining, now);
        let mut pending = self.pending;
        pending.set(Some(scheduled));
        let task = spawn(self.run(key, remaining, is_autoplaying));
        let mut running = self.running;
        running.set(Some((key, task)));
    }

    /// Stops the running wait, if any, and gives back its key.
    fn cancel_running(self) -> Option<WaitKey> {
        let mut running = self.running;
        let taken = running.try_write().map(|mut running| running.take());
        let Ok(Some((key, task))) = taken else {
            return None;
        };
        task.cancel();
        Some(key)
    }

    /// Stops the running wait, and keeps what is left of it. A press cut
    /// short lands at once when the session takes up again.
    fn hold(self) {
        let key = self.cancel_running();
        let Some(key) = key else {
            return;
        };
        let was_pressing = *self.is_pressing.peek();
        let mut pending = self.pending;
        if was_pressing {
            let mut is_pressing = self.is_pressing;
            is_pressing.set(false);
            let mut pressed = self.pressed;
            pressed.set(None);
            let cut = PendingWait::cut_while_pressed(key);
            pending.set(Some(cut));
            return;
        }
        let saved = *pending.peek();
        let Some(saved) = saved else {
            return;
        };
        let now = now_ms();
        let held = saved.held_at(now);
        pending.set(Some(held));
    }
}

/// A wait as the page's timer takes it, in whole milliseconds, as
/// `setTimeout` drops the fraction.
fn whole_milliseconds_of(milliseconds: f64) -> u64 {
    let whole = milliseconds.trunc();
    let positive = whole.max(0.0);
    positive as u64
}

/// Plays a scripted session into a reducer while the block is on screen, as
/// ndekoui's `useSession`: give the block's element `mark()` and its
/// `onmounted` event. The agent's steps always play; the person's steps
/// are demonstrated until the first press or key inside the block, then
/// wait for the person. It holds its place off screen and in a hidden tab,
/// then takes up where it stopped. Under reduced motion it shows `resting`
/// and plays nothing. Nothing runs on the server.
pub fn use_session<S, A>(config: SessionConfig<S, A>) -> Session<S, A>
where
    S: Clone + 'static,
    A: Clone + 'static,
{
    let autoplay = use_autoplay(Vec::new(), AutoplayOptions::new());
    let is_visible = use_document_visible();
    let should_reduce_motion = use_prefers_reduced_motion();
    let initial = config.initial.clone();
    let config = use_hook(|| CopyValue::new(config));
    let session = Session {
        autoplay,
        config,
        engine: use_signal(|| Engine::new(initial)),
        pressed: use_signal(|| None),
        pending: use_hook(|| CopyValue::new(None)),
        running: use_hook(|| CopyValue::new(None)),
        is_pressing: use_hook(|| CopyValue::new(false)),
        should_reduce_motion,
    };
    let engine = session.engine;
    let wait_key = use_memo(move || {
        let is_autoplaying = autoplay.is_autoplaying();
        let current = engine.read();
        let plan = config.read().plan_at(&current, is_autoplaying);
        current.wait_key(plan)
    });
    let is_on_screen = use_memo(move || {
        let is_in_view = autoplay.is_in_view();
        let visible = is_visible();
        is_in_view && visible
    });
    // Effects run once the page has the render, and never on the server.
    use_effect(move || {
        let reduces_motion = should_reduce_motion();
        if !reduces_motion {
            return;
        }
        let resting = config.read().resting.clone();
        let resting_cursor = config.read().resting_cursor();
        let at_rest = Engine {
            state: resting,
            cursor: resting_cursor,
            round: 0,
        };
        let mut engine = engine;
        engine.set(at_rest);
    });
    use_effect(move || {
        let on_screen = is_on_screen();
        let key = wait_key();
        let is_autoplaying = autoplay.is_autoplaying();
        session.hold();
        let is_idle = key.plan.is_idle();
        let is_off_screen = !on_screen;
        let has_nothing_to_play = is_off_screen || is_idle;
        if has_nothing_to_play {
            return;
        }
        session.schedule(key, is_autoplaying);
    });
    use_drop(move || {
        session.cancel_running();
    });
    session
}
