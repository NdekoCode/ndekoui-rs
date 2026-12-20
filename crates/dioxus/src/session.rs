use dioxus::core::Task;
use dioxus::prelude::*;
use ndekoui_core::session::{Engine, Firing, PendingWait, WaitKey, remaining_of};
pub use ndekoui_core::session::{PRESS_LEAD_MS, SessionConfig, SessionStep, StepBy};

use crate::autoplay::{Autoplay, AutoplayOptions, use_autoplay};
use crate::motion::use_prefers_reduced_motion;
use crate::time::{now_ms, wait_ms};
use crate::visibility::use_document_visible;

pub struct Session<S: 'static, A: 'static> {
    autoplay: Autoplay,
    config: CopyValue<SessionConfig<S, A>>,
    engine: Signal<Engine<S>>,
    pressed: Signal<Option<&'static str>>,
    pending: CopyValue<Option<PendingWait>>,
    running: CopyValue<Option<(WaitKey, Task)>>,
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
    pub fn mark(&self) -> Option<String> {
        self.autoplay.mark()
    }

    pub fn on_mounted(&self, event: MountedEvent) {
        self.autoplay.on_mounted(event);
    }

    pub fn is_in_view(&self) -> bool {
        self.autoplay.is_in_view()
    }

    pub fn is_autoplaying(&self) -> bool {
        self.autoplay.is_autoplaying()
    }

    pub fn state(&self) -> S {
        self.engine.read().state.clone()
    }

    pub fn pressed(&self) -> Option<&'static str> {
        (self.pressed)()
    }

    pub fn is_finished(&self) -> bool {
        let engine = self.engine.read();
        let config = self.config.read();
        config.is_finished(&engine)
    }

    pub fn act(&self, action: A) {
        let config = self.config;
        self.advance(move |current| {
            let next_state = config.read().reduce(&current.state, &action);
            current.acted(next_state)
        });
    }

    pub fn restart(&self) {
        self.cancel_running();
        let mut is_pressing = self.is_pressing;
        is_pressing.set(false);
        let mut pending = self.pending;
        pending.set(None);
        let mut pressed = self.pressed;
        pressed.set(None);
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

    pub fn take_over(&self) {
        self.autoplay.take_over();
    }

    fn advance(self, change: impl FnOnce(Engine<S>) -> Engine<S>) {
        let current = self.engine.try_peek().map(|engine| engine.clone());
        let Ok(current) = current else {
            return;
        };
        let next = change(current);
        let mut engine = self.engine;
        engine.set(next);
    }

    fn play(self, action: &A) {
        let config = self.config;
        self.advance(move |current| {
            let next_state = config.read().reduce(&current.state, action);
            current.played(next_state)
        });
    }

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

    fn cancel_running(self) -> Option<WaitKey> {
        let mut running = self.running;
        let taken = running.try_write().map(|mut running| running.take());
        let Ok(Some((key, task))) = taken else {
            return None;
        };
        task.cancel();
        Some(key)
    }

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

fn whole_milliseconds_of(milliseconds: f64) -> u64 {
    let whole = milliseconds.trunc();
    let positive = whole.max(0.0);
    positive as u64
}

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
