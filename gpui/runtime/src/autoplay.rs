use std::cell::RefCell;
use std::rc::Rc;

use gpui::prelude::*;
use gpui::{App, Bounds, IntoElement, MouseDownEvent, Pixels, Window, canvas, px};
use ndekoui_core::autoplay::{AutoplayState, PendingStep, typing_texts};
pub use ndekoui_core::autoplay::{IN_VIEW_AMOUNT, TypingOptions};

use crate::motion::use_prefers_reduced_motion;
use crate::state::owner::Owner;
use crate::state::{
    CopyValue, Memo, ReadSignal, Signal, Task, spawn, try_use_context, use_drop, use_effect,
    use_hook, use_memo, use_reactive_effect, use_signal,
};
use crate::time::{now_ms, wait_ms};
use crate::visibility::use_document_visible;

pub type Action = Rc<RefCell<dyn FnMut()>>;

#[derive(Clone)]
pub struct AutoplayStep {
    pub after: f64,
    pub run: Action,
}

impl AutoplayStep {
    pub fn new(after: f64, run: impl FnMut() + 'static) -> Self {
        let run: Action = Rc::new(RefCell::new(run));
        Self { after, run }
    }
}

#[derive(Clone)]
pub struct AutoplayOptions {
    pub loop_after: Option<f64>,
    pub on_reset: Option<Action>,
    pub is_enabled: bool,
}

impl AutoplayOptions {
    pub fn new() -> Self {
        Self {
            loop_after: None,
            on_reset: None,
            is_enabled: true,
        }
    }

    pub fn loop_after(self, milliseconds: f64) -> Self {
        Self {
            loop_after: Some(milliseconds),
            ..self
        }
    }

    pub fn on_reset(self, reset: impl FnMut() + 'static) -> Self {
        let reset: Action = Rc::new(RefCell::new(reset));
        Self {
            on_reset: Some(reset),
            ..self
        }
    }

    pub fn enabled(self, is_enabled: bool) -> Self {
        Self { is_enabled, ..self }
    }
}

impl Default for AutoplayOptions {
    fn default() -> Self {
        Self::new()
    }
}

#[derive(Clone, Copy)]
pub struct AutoplayGateContext(pub ReadSignal<bool>);

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Autoplay {
    in_view: Signal<bool>,
    taken_over: Signal<bool>,
    autoplaying: Memo<bool>,
    player: Player,
}

impl Autoplay {
    /// Goes in the piece, as one of its children: it tells when the piece is in view, and when a
    /// person presses it.
    pub fn probe(&self) -> impl IntoElement + use<> {
        let autoplay = *self;
        let watch = move |bounds: Bounds<Pixels>, window: &mut Window, _: &mut App| {
            let is_in_view = is_in_view(bounds, window);
            set_if_changed(autoplay.in_view, is_in_view);
        };
        let listen = move |bounds: Bounds<Pixels>, (), window: &mut Window, _: &mut App| {
            window.on_mouse_event(move |event: &MouseDownEvent, phase, _, _| {
                let is_inside = bounds.contains(&event.position);
                let is_press = phase.capture() && is_inside;
                if is_press {
                    set_if_changed(autoplay.taken_over, true);
                }
            });
        };
        canvas(watch, listen).absolute().inset(px(0.0))
    }

    pub fn is_in_view(&self) -> bool {
        (self.in_view)()
    }

    pub fn is_autoplaying(&self) -> bool {
        (self.autoplaying)()
    }

    pub fn take_over(&self) {
        self.taken_over.set(true);
    }

    pub fn restart(&self) {
        let player = self.player;
        player.pending.set(None);
        player.next_index.set(0);
        player.reset();
        self.taken_over.set(false);
        player.start_round();
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
struct Player {
    steps: CopyValue<Vec<AutoplayStep>>,
    on_reset: CopyValue<Option<Action>>,
    loop_after: CopyValue<Option<f64>>,
    pending: CopyValue<Option<PendingStep>>,
    next_index: CopyValue<usize>,
    task: CopyValue<Option<Task>>,
    round: Signal<u32>,
}

impl Player {
    async fn wait(self, delay: f64) {
        let saved = *self.pending.peek();
        let remaining = PendingStep::wait_of(saved, delay);
        let now = now_ms();
        let scheduled = PendingStep::scheduled(remaining, now);
        self.pending.set(Some(scheduled));
        let milliseconds = whole_milliseconds_of(remaining);
        wait_ms(milliseconds).await;
        self.pending.set(None);
    }

    async fn play(self) {
        loop {
            let index = *self.next_index.peek();
            let step = self.step_at(index);
            let Some(step) = step else {
                self.finish().await;
                return;
            };
            self.wait(step.after).await;
            let current = self.step_at(index);
            if let Some(current) = current {
                call(&current.run);
            }
            self.next_index.set(index + 1);
        }
    }

    async fn finish(self) {
        let loop_after = *self.loop_after.peek();
        let Some(loop_after) = loop_after else {
            return;
        };
        self.wait(loop_after).await;
        self.next_index.set(0);
        self.reset();
        self.start_round();
    }

    fn start_round(self) {
        self.round.with_mut(|round| *round += 1);
    }

    fn reset(self) {
        let on_reset = self.on_reset.peek().clone();
        let Some(on_reset) = on_reset else {
            return;
        };
        call(&on_reset);
    }

    fn step_at(self, index: usize) -> Option<AutoplayStep> {
        let steps = self.steps.peek();
        steps.get(index).cloned()
    }

    fn start(self) {
        self.hold();
        let task = spawn(self.play());
        self.task.set(Some(task));
    }

    fn hold(self) {
        let taken = self.task.try_write().map(|mut task| task.take());
        let Ok(Some(task)) = taken else {
            return;
        };
        task.cancel();
        let saved = self.pending.try_peek().map(|saved| *saved);
        let Ok(Some(saved)) = saved else {
            return;
        };
        let now = now_ms();
        let held = saved.held_at(now);
        self.pending.set(Some(held));
    }
}

fn whole_milliseconds_of(milliseconds: f64) -> u64 {
    let whole = milliseconds.trunc();
    let positive = whole.max(0.0);
    positive as u64
}

/// Plays the steps one after the other while the piece is in view. A press or a key inside the
/// component stops the show for good.
#[track_caller]
pub fn use_autoplay(
    window: &mut Window,
    cx: &mut App,
    steps: Vec<AutoplayStep>,
    options: AutoplayOptions,
) -> Autoplay {
    let in_view = use_signal(window, cx, || false);
    let taken_over = use_signal(window, cx, || false);
    let is_visible = use_document_visible(window, cx);
    let should_reduce_motion = use_reduced_motion(window, cx);
    let gate = try_use_context::<AutoplayGateContext>(window, cx);
    let enabled = use_signal(window, cx, || options.is_enabled);
    use_reactive_effect(window, cx, options.is_enabled, move |is_enabled| {
        set_if_changed(enabled, is_enabled);
    });
    let player = Player {
        steps: use_hook(window, cx, || CopyValue::new(Vec::new())),
        on_reset: use_hook(window, cx, || CopyValue::new(None)),
        loop_after: use_hook(window, cx, || CopyValue::new(None)),
        pending: use_hook(window, cx, || CopyValue::new(None)),
        next_index: use_hook(window, cx, || CopyValue::new(0)),
        task: use_hook(window, cx, || CopyValue::new(None)),
        round: use_signal(window, cx, || 0),
    };
    player.steps.set(steps);
    player.on_reset.set(options.on_reset);
    player.loop_after.set(options.loop_after);
    let state = move || {
        let is_gate_open = match gate {
            Some(AutoplayGateContext(is_open)) => is_open.get(),
            None => true,
        };
        AutoplayState {
            is_enabled: enabled.get(),
            is_taken_over: taken_over.get(),
            should_reduce_motion: should_reduce_motion.get(),
            is_in_view: in_view.get(),
            is_visible: is_visible.get(),
            is_gate_open,
        }
    };
    let autoplaying = use_memo(window, cx, move || {
        let current = state();
        current.is_autoplaying()
    });
    let should_play = use_memo(window, cx, move || {
        let current = state();
        current.should_play()
    });
    let autoplay = Autoplay {
        in_view,
        taken_over,
        autoplaying,
        player,
    };
    use_hook(window, cx, || {
        if let Some(owner) = Owner::current() {
            owner.on_key(Rc::new(move || set_if_changed(taken_over, true)));
        }
    });
    use_effect(window, cx, move || {
        let is_playing = should_play.get();
        let _current_round = player.round.get();
        if is_playing {
            player.start();
            return;
        }
        player.hold();
    });
    use_drop(window, cx, move || player.hold());
    autoplay
}

/// The setting of the application, as a signal that memos and effects can follow.
#[track_caller]
pub(crate) fn use_reduced_motion(window: &mut Window, cx: &mut App) -> ReadSignal<bool> {
    let is_reduced_now = use_prefers_reduced_motion(cx);
    let is_reduced = use_signal(window, cx, || is_reduced_now);
    set_if_changed(is_reduced, is_reduced_now);
    is_reduced
}

fn is_in_view(bounds: Bounds<Pixels>, window: &Window) -> bool {
    let mask = window.content_mask();
    let shown = bounds.intersect(&mask.bounds);
    let area = area_of(bounds);
    let shown_area = area_of(shown);
    let needed_area = area * IN_VIEW_AMOUNT;
    let has_shown_area = shown_area > 0.0;
    has_shown_area && shown_area >= needed_area
}

fn area_of(bounds: Bounds<Pixels>) -> f64 {
    let width = f64::from(bounds.size.width).max(0.0);
    let height = f64::from(bounds.size.height).max(0.0);
    width * height
}

pub fn typing_steps(
    text: &str,
    write: impl FnMut(String) + 'static,
    options: TypingOptions,
) -> Vec<AutoplayStep> {
    let write: Rc<RefCell<dyn FnMut(String)>> = Rc::new(RefCell::new(write));
    let typed_steps = typing_texts(text, options);
    let mut steps = Vec::new();
    for typed_step in typed_steps {
        let typed = typed_step.typed;
        let writer = Rc::clone(&write);
        let step = AutoplayStep::new(typed_step.after, move || {
            let mut write = writer.borrow_mut();
            write(typed.clone());
        });
        steps.push(step);
    }
    steps
}

fn call(action: &Action) {
    let borrowed = action.try_borrow_mut();
    let Ok(mut run) = borrowed else {
        return;
    };
    run();
}

fn set_if_changed(signal: Signal<bool>, value: bool) {
    let current = signal.try_peek().map(|current| *current);
    let is_same = current == Ok(value);
    if is_same {
        return;
    }
    let _ = signal.try_write().map(|mut current| *current = value);
}
