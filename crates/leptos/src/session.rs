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

pub struct Session<E: ElementType, S: Send + Sync + 'static, A: 'static> {
    pub node_ref: NodeRef<E>,
    pub is_in_view: Signal<bool>,
    pub is_autoplaying: Signal<bool>,
    pub state: Signal<S>,
    pub act: Callback<A>,
    pub pressed: Signal<Option<&'static str>>,
    pub is_finished: Signal<bool>,
    pub restart: Callback<()>,
    pub take_over: Callback<()>,
}

impl<E: ElementType, S: Send + Sync + 'static, A: 'static> Clone for Session<E, S, A> {
    fn clone(&self) -> Self {
        *self
    }
}

impl<E: ElementType, S: Send + Sync + 'static, A: 'static> Copy for Session<E, S, A> {}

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
    fn advance(self, change: impl FnOnce(Engine<S>) -> Engine<S>) {
        let current = self.engine.try_get_untracked();
        let Some(current) = current else {
            return;
        };
        let next = change(current);
        self.engine.try_set(next);
    }

    fn play(self, action: &A) {
        let config = self.config;
        self.advance(move |current| {
            let next_state = config.with_value(|config| config.reduce(&current.state, action));
            current.played(next_state)
        });
    }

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

fn milliseconds_of(milliseconds: f64) -> Duration {
    let seconds = milliseconds / 1000.0;
    Duration::from_secs_f64(seconds)
}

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
