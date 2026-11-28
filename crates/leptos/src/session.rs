//! A scripted session played into a reducer while a block is on screen, for
//! Leptos, as ndekoui's `useSession`. The agent's part always plays; the
//! person's part is demonstrated until the first press or key inside the
//! block, then waits for the person. Under reduced motion nothing plays and
//! the block shows its resting state.
//!
//! ```ignore
//! let config = SessionConfig::new(reduce, INITIAL, resting(), script(), 4000.0);
//! let Session { node_ref, state, act, pressed, .. } = use_session::<Div, _, _>(config);
//! view! { <div node_ref=node_ref>...</div> }
//! ```

use std::time::Duration;

use leptos::prelude::*;
use leptos::tachys::html::element::ElementType;
use leptos::wasm_bindgen::JsCast;
use ndekoui_core::session::{Engine, Firing, PendingWait, WaitKey, remaining_of};
pub use ndekoui_core::session::{PRESS_LEAD_MS, SessionConfig, SessionStep, StepBy};

use crate::autoplay::{AutoplayOptions, AutoplayStep, use_autoplay};
use crate::motion::use_prefers_reduced_motion;
use crate::time::now_ms;
use crate::visibility::use_document_visible;

/// What `use_session` gives the block.
pub struct Session<E: ElementType, S: Send + Sync + 'static, A: 'static> {
    /// The block's element: the session plays while it is on screen, and a
    /// person takes the demonstration over inside it.
    pub node_ref: NodeRef<E>,
    /// Whether enough of the block is on screen.
    pub is_in_view: Signal<bool>,
    /// Whether the demonstration still runs.
    pub is_autoplaying: Signal<bool>,
    /// The session's state.
    pub state: Signal<S>,
    /// Hands an action of the person's to the reducer, at the same step.
    pub act: Callback<A>,
    /// The control the demonstration presses now, if any.
    pub pressed: Signal<Option<&'static str>>,
    /// Whether the script is over.
    pub is_finished: Signal<bool>,
    /// Starts a new round from the first state, or from the resting one
    /// under reduced motion.
    pub restart: Callback<()>,
    /// Ends the demonstration for good, for a takeover the hook cannot see
    /// by itself.
    pub take_over: Callback<()>,
}

impl<E: ElementType, S: Send + Sync + 'static, A: 'static> Clone for Session<E, S, A> {
    fn clone(&self) -> Self {
        *self
    }
}

impl<E: ElementType, S: Send + Sync + 'static, A: 'static> Copy for Session<E, S, A> {}

/// Where the session stands, and what moves it.
struct Player<S: 'static, A: 'static> {
    config: StoredValue<SessionConfig<S, A>>,
    engine: RwSignal<Engine<S>>,
    pressed: RwSignal<Option<&'static str>>,
    pending: StoredValue<Option<PendingWait>>,
    press_timer: StoredValue<Option<TimeoutHandle>>,
}

impl<S: 'static, A: 'static> Clone for Player<S, A> {
    fn clone(&self) -> Self {
        *self
    }
}

impl<S: 'static, A: 'static> Copy for Player<S, A> {}

impl<S, A> Player<S, A>
where
    S: Clone + Send + Sync + 'static,
    A: Clone + Send + Sync + 'static,
{
    /// Moves the engine on with `change`, unless the block is gone.
    fn advance(self, change: impl FnOnce(Engine<S>) -> Engine<S>) {
        let current = self.engine.try_get_untracked();
        let Some(current) = current else {
            return;
        };
        let next = change(current);
        self.engine.try_set(next);
    }

    /// The action lands, and the session moves to its next step.
    fn play(self, action: &A) {
        let config = self.config;
        self.advance(move |current| {
            let next_state = config.with_value(|config| config.reduce(&current.state, action));
            current.played(next_state)
        });
    }

    /// The step's wait is over.
    fn fire(self, key: WaitKey, is_autoplaying: bool) {
        self.pending.try_set_value(None);
        let firing = self
            .config
            .try_with_value(|config| config.firing_of(key.cursor, key.plan, is_autoplaying));
        let Some(firing) = firing else {
            return;
        };
        match firing {
            Firing::Restart => {
                let initial = self.config.with_value(|config| config.initial.clone());
                self.advance(move |current| current.restarted(initial));
            }
            Firing::Skip => self.advance(Engine::skipped),
            Firing::Play(action) => self.play(&action),
            Firing::Press(control, action) => self.press(control, action),
        }
    }

    /// Shows `control` pressed, then lands `action` once the finger is
    /// down.
    fn press(self, control: &'static str, action: A) {
        self.pressed.try_set(Some(control));
        let land = move || {
            self.press_timer.try_set_value(None);
            self.pressed.try_set(None);
            self.play(&action);
        };
        let lead = milliseconds_of(PRESS_LEAD_MS);
        let started = set_timeout_with_handle(land, lead);
        let handle = started.ok();
        self.press_timer.try_set_value(handle);
    }

    /// Stops the wait of `key`, and keeps what is left of it. A press cut
    /// short lands at once when the session takes up again.
    fn hold(self, key: WaitKey, timer: Option<TimeoutHandle>) {
        if let Some(timer) = timer {
            timer.clear();
        }
        let pressing = self.press_timer.try_update_value(Option::take);
        if let Some(Some(press_timer)) = pressing {
            press_timer.clear();
            self.pressed.try_set(None);
            let cut = PendingWait::cut_while_pressed(key);
            self.pending.try_set_value(Some(cut));
            return;
        }
        let saved = self.pending.try_get_value();
        let Some(Some(saved)) = saved else {
            return;
        };
        let now = now_ms();
        let held = saved.held_at(now);
        self.pending.try_set_value(Some(held));
    }
}

/// A wait as a timer takes it.
fn milliseconds_of(milliseconds: f64) -> Duration {
    let seconds = milliseconds / 1000.0;
    Duration::from_secs_f64(seconds)
}

/// Plays a scripted session into a reducer while the block is on screen, as
/// ndekoui's `useSession`: hand `node_ref` to the block's element. The
/// agent's steps always play; the person's steps are demonstrated until the
/// first press or key inside the block, then wait for the person. It holds
/// its place off screen and in a hidden tab, then takes up where it
/// stopped. Under reduced motion it shows `resting` and plays nothing.
/// Nothing runs on the server.
pub fn use_session<E, S, A>(config: SessionConfig<S, A>) -> Session<E, S, A>
where
    E: ElementType,
    E::Output: JsCast + Clone + 'static,
    S: Clone + Send + Sync + 'static,
    A: Clone + Send + Sync + 'static,
{
    let autoplay = use_autoplay::<E>(Vec::<AutoplayStep>::new(), AutoplayOptions::new());
    let is_visible = use_document_visible();
    let should_reduce_motion = use_prefers_reduced_motion();
    let initial = config.initial.clone();
    let player = Player {
        config: StoredValue::new(config),
        engine: RwSignal::new(Engine::new(initial)),
        pressed: RwSignal::new(None),
        pending: StoredValue::new(None),
        press_timer: StoredValue::new(None),
    };
    let is_autoplaying = autoplay.is_autoplaying;
    let is_in_view = autoplay.is_in_view;
    let config = player.config;
    let engine = player.engine;
    let wait_key = Memo::new(move |_| {
        let autoplaying = is_autoplaying.get();
        engine.with(|current| {
            let plan = config.with_value(|config| config.plan_at(current, autoplaying));
            current.wait_key(plan)
        })
    });
    let is_on_screen = Memo::new(move |_| {
        let in_view = is_in_view.get();
        let visible = is_visible.get();
        in_view && visible
    });
    // Effects run after mount, and never on the server.
    Effect::new(move |_| {
        let reduces_motion = should_reduce_motion.get();
        if !reduces_motion {
            return;
        }
        let rest = move || {
            let resting = config.with_value(|config| config.resting.clone());
            let resting_cursor = config.with_value(|config| config.resting_cursor());
            let at_rest = Engine {
                state: resting,
                cursor: resting_cursor,
                round: 0,
            };
            engine.try_set(at_rest);
        };
        let started = set_timeout_with_handle(rest, Duration::ZERO);
        let handle = started.ok();
        on_cleanup(move || {
            if let Some(handle) = handle {
                handle.clear();
            }
        });
    });
    Effect::new(move |_| {
        let on_screen = is_on_screen.get();
        let key = wait_key.get();
        let autoplaying = is_autoplaying.get();
        let is_idle = key.plan.is_idle();
        let is_off_screen = !on_screen;
        let has_nothing_to_play = is_off_screen || is_idle;
        if has_nothing_to_play {
            return;
        }
        let delay = config.with_value(|config| config.delay_at(key.cursor, key.plan));
        let saved = player.pending.get_value();
        let remaining = remaining_of(saved, key, delay);
        let now = now_ms();
        let scheduled = PendingWait::scheduled(key, remaining, now);
        player.pending.set_value(Some(scheduled));
        let fire = move || player.fire(key, autoplaying);
        let wait = milliseconds_of(remaining);
        let started = set_timeout_with_handle(fire, wait);
        let timer = started.ok();
        // Runs before the effect runs again, and when the block goes away.
        on_cleanup(move || player.hold(key, timer));
    });
    let act = Callback::new(move |action: A| {
        player.advance(move |current| {
            let next_state = config.with_value(|config| config.reduce(&current.state, &action));
            current.acted(next_state)
        });
    });
    let restart_autoplay = autoplay.restart;
    let restart = Callback::new(move |()| {
        player.pending.set_value(None);
        player.pressed.set(None);
        // Under reduced motion nothing would play from the first state, so
        // a replay keeps the resting one.
        let reduces_motion = should_reduce_motion.get_untracked();
        if reduces_motion {
            let resting = config.with_value(|config| config.resting.clone());
            let resting_cursor = config.with_value(|config| config.resting_cursor());
            player.advance(move |current| current.restarted_at_rest(resting, resting_cursor));
            return;
        }
        let initial = config.with_value(|config| config.initial.clone());
        player.advance(move |current| current.restarted(initial));
        restart_autoplay.run(());
    });
    let state = Signal::derive(move || engine.with(|current| current.state.clone()));
    let is_finished = Signal::derive(move || {
        engine.with(|current| config.with_value(|config| config.is_finished(current)))
    });
    Session {
        node_ref: autoplay.node_ref,
        is_in_view,
        is_autoplaying,
        state,
        act,
        pressed: player.pressed.into(),
        is_finished,
        restart,
        take_over: autoplay.take_over,
    }
}
