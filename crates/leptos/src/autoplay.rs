use std::time::Duration;

use leptos::prelude::*;
use leptos::tachys::html::element::ElementType;
use leptos::wasm_bindgen::JsCast;
use leptos::wasm_bindgen::closure::Closure;
use ndekoui_core::autoplay::{AutoplayState, PendingStep, typing_texts};
pub use ndekoui_core::autoplay::{IN_VIEW_AMOUNT, TypingOptions};
use web_sys::{AddEventListenerOptions, Element, Event, EventListenerOptions, HtmlElement};

use crate::motion::use_prefers_reduced_motion;
use crate::time::now_ms;
use crate::visibility::{use_document_visible, use_in_view};

const FOCUS_VISIBLE: &str = ":focus-visible";

#[derive(Clone, Copy)]
pub struct AutoplayStep {
    pub after: f64,
    pub run: Callback<()>,
}

impl AutoplayStep {
    pub fn new(after: f64, run: impl Fn() + Send + Sync + 'static) -> Self {
        let run = Callback::new(move |()| run());
        Self { after, run }
    }
}

#[derive(Clone, Copy)]
pub struct AutoplayOptions {
    pub loop_after: Option<f64>,
    pub on_reset: Option<Callback<()>>,
    pub is_enabled: Signal<bool>,
}

impl AutoplayOptions {
    pub fn new() -> Self {
        Self {
            loop_after: None,
            on_reset: None,
            is_enabled: Signal::stored(true),
        }
    }

    pub fn loop_after(self, milliseconds: f64) -> Self {
        Self {
            loop_after: Some(milliseconds),
            ..self
        }
    }

    pub fn on_reset(self, reset: impl Fn() + Send + Sync + 'static) -> Self {
        let reset = Callback::new(move |()| reset());
        Self {
            on_reset: Some(reset),
            ..self
        }
    }

    pub fn enabled(self, is_enabled: impl Into<Signal<bool>>) -> Self {
        Self {
            is_enabled: is_enabled.into(),
            ..self
        }
    }
}

impl Default for AutoplayOptions {
    fn default() -> Self {
        Self::new()
    }
}

#[derive(Clone, Copy)]
pub struct AutoplayGateContext(pub Signal<bool>);

pub struct Autoplay<E: ElementType> {
    pub node_ref: NodeRef<E>,
    pub is_in_view: Signal<bool>,
    pub is_autoplaying: Signal<bool>,
    pub take_over: Callback<()>,
    pub restart: Callback<()>,
}

impl<E: ElementType> Clone for Autoplay<E> {
    fn clone(&self) -> Self {
        *self
    }
}

impl<E: ElementType> Copy for Autoplay<E> {}

#[derive(Clone, Copy)]
struct Player {
    steps: Signal<Vec<AutoplayStep>>,
    on_reset: Option<Callback<()>>,
    loop_after: Option<f64>,
    pending: StoredValue<Option<PendingStep>>,
    next_index: StoredValue<usize>,
    timer: StoredValue<Option<TimeoutHandle>>,
    round: RwSignal<u32>,
}

impl Player {
    fn schedule(self, delay: f64, run: impl FnOnce() + 'static) {
        let saved = self.pending.get_value();
        let remaining = PendingStep::wait_of(saved, delay);
        let now = now_ms();
        let scheduled = PendingStep::scheduled(remaining, now);
        self.pending.set_value(Some(scheduled));
        let pending = self.pending;
        let fire = move || {
            pending.try_set_value(None);
            run();
        };
        let seconds = remaining / 1000.0;
        let duration = Duration::from_secs_f64(seconds);
        let started = set_timeout_with_handle(fire, duration);
        let handle = started.ok();
        self.timer.set_value(handle);
    }

    fn finish(self) {
        let Some(loop_after) = self.loop_after else {
            return;
        };
        self.schedule(loop_after, move || {
            self.next_index.try_set_value(0);
            self.reset();
            self.round.try_update(|round| *round += 1);
        });
    }

    fn reset(self) {
        let Some(on_reset) = self.on_reset else {
            return;
        };
        on_reset.run(());
    }

    fn play_next(self) {
        let index = self.next_index.get_value();
        let step = self.step_at(index);
        let Some(step) = step else {
            self.finish();
            return;
        };
        self.schedule(step.after, move || {
            let current = self.step_at(index);
            if let Some(current) = current {
                current.run.run(());
            }
            self.next_index.try_set_value(index + 1);
            self.play_next();
        });
    }

    fn step_at(self, index: usize) -> Option<AutoplayStep> {
        let steps = self
            .steps
            .try_with_untracked(|steps| steps.get(index).copied());
        steps.flatten()
    }

    fn hold(self) {
        let handle = self.timer.try_update_value(Option::take);
        if let Some(handle) = handle.flatten() {
            handle.clear();
        }
        let saved = self.pending.try_get_value();
        let Some(saved) = saved.flatten() else {
            return;
        };
        let now = now_ms();
        let held = saved.held_at(now);
        self.pending.try_set_value(Some(held));
    }
}

type EventCallback = Closure<dyn Fn(Event)>;

struct TakeOverWatch {
    element: Element,
    on_press: EventCallback,
    on_focus: EventCallback,
}

const PRESS_EVENTS: [&str; 2] = ["pointerdown", "keydown"];
const FOCUS_IN: &str = "focusin";

impl TakeOverWatch {
    fn start(element: Element, is_taken_over: RwSignal<bool>) -> Self {
        let on_press = EventCallback::new(move |event: Event| {
            let is_from_person = event.is_trusted();
            if is_from_person {
                is_taken_over.try_set(true);
            }
        });
        let on_focus = EventCallback::new(move |event: Event| {
            let is_from_person = event.is_trusted();
            let is_keyboard_focus = is_keyboard_focus(&event);
            let is_person_at_keyboard = is_from_person && is_keyboard_focus;
            if is_person_at_keyboard {
                is_taken_over.try_set(true);
            }
        });
        let capture = AddEventListenerOptions::new();
        capture.set_capture(true);
        let press_listener = on_press.as_ref().unchecked_ref();
        for name in PRESS_EVENTS {
            let _ = element.add_event_listener_with_callback_and_add_event_listener_options(
                name,
                press_listener,
                &capture,
            );
        }
        let focus_listener = on_focus.as_ref().unchecked_ref();
        let _ = element.add_event_listener_with_callback(FOCUS_IN, focus_listener);
        Self {
            element,
            on_press,
            on_focus,
        }
    }
}

impl Drop for TakeOverWatch {
    fn drop(&mut self) {
        let capture = EventListenerOptions::new();
        capture.set_capture(true);
        let press_listener = self.on_press.as_ref().unchecked_ref();
        for name in PRESS_EVENTS {
            let _ = self
                .element
                .remove_event_listener_with_callback_and_event_listener_options(
                    name,
                    press_listener,
                    &capture,
                );
        }
        let focus_listener = self.on_focus.as_ref().unchecked_ref();
        let _ = self
            .element
            .remove_event_listener_with_callback(FOCUS_IN, focus_listener);
    }
}

fn is_keyboard_focus(event: &Event) -> bool {
    let target = event.target();
    let Some(target) = target else {
        return false;
    };
    let element = target.dyn_ref::<HtmlElement>();
    let Some(element) = element else {
        return false;
    };
    let matched = element.matches(FOCUS_VISIBLE);
    matched.unwrap_or(false)
}

pub fn use_autoplay<E>(
    steps: impl Into<Signal<Vec<AutoplayStep>>>,
    options: AutoplayOptions,
) -> Autoplay<E>
where
    E: ElementType,
    E::Output: JsCast + Clone + 'static,
{
    let steps = steps.into();
    let node_ref = NodeRef::<E>::new();
    let is_in_view = use_in_view(node_ref, IN_VIEW_AMOUNT);
    let is_visible = use_document_visible();
    let should_reduce_motion = use_prefers_reduced_motion();
    let gate = use_context::<AutoplayGateContext>();
    let is_gate_open = match gate {
        Some(AutoplayGateContext(is_open)) => is_open,
        None => Signal::stored(true),
    };
    let is_taken_over = RwSignal::new(false);
    let is_enabled = options.is_enabled;
    let state = move || AutoplayState {
        is_enabled: is_enabled.get(),
        is_taken_over: is_taken_over.get(),
        should_reduce_motion: should_reduce_motion.get(),
        is_in_view: is_in_view.get(),
        is_visible: is_visible.get(),
        is_gate_open: is_gate_open.get(),
    };
    let is_autoplaying = Signal::derive(move || {
        let current = state();
        current.is_autoplaying()
    });
    let should_play = Memo::new(move |_| {
        let current = state();
        current.should_play()
    });
    let player = Player {
        steps,
        on_reset: options.on_reset,
        loop_after: options.loop_after,
        pending: StoredValue::new(None),
        next_index: StoredValue::new(0),
        timer: StoredValue::new(None),
        round: RwSignal::new(0),
    };
    Effect::new(move |_| {
        let is_playing = should_play.get();
        player.round.track();
        if !is_playing {
            return;
        }
        player.play_next();
        on_cleanup(move || player.hold());
    });
    let take_over_watch = StoredValue::new_local(None::<TakeOverWatch>);
    Effect::new(move |_| {
        let Some(loaded) = node_ref.get() else {
            return;
        };
        let element: &Element = loaded.unchecked_ref();
        let watched = element.clone();
        let started = TakeOverWatch::start(watched, is_taken_over);
        take_over_watch.set_value(Some(started));
    });
    on_cleanup(move || {
        let stopped = take_over_watch.try_update_value(Option::take);
        drop(stopped);
    });
    let take_over = Callback::new(move |()| {
        is_taken_over.set(true);
    });
    let restart = Callback::new(move |()| {
        player.pending.set_value(None);
        player.next_index.set_value(0);
        player.reset();
        is_taken_over.set(false);
        player.round.update(|round| *round += 1);
    });
    Autoplay {
        node_ref,
        is_in_view,
        is_autoplaying,
        take_over,
        restart,
    }
}

pub fn typing_steps(
    text: &str,
    write: impl Into<Callback<String>>,
    options: TypingOptions,
) -> Vec<AutoplayStep> {
    let write = write.into();
    let typed_steps = typing_texts(text, options);
    let mut steps = Vec::new();
    for typed_step in typed_steps {
        let typed = typed_step.typed;
        let step = AutoplayStep::new(typed_step.after, move || write.run(typed.clone()));
        steps.push(step);
    }
    steps
}
