//! A piece's own demonstration, for Leptos, as ndekoui's `useAutoplay`:
//! each step calls a handler a person would trigger, while the piece is on
//! screen. The first click or key inside the piece ends it for good, and so
//! does the keyboard bringing focus into it, so the script never fights the
//! person or moves what they just reached. It holds its place off screen
//! and in a hidden tab, and it does not play under reduced motion. Steps
//! must not move focus or open a layer outside the piece.
//!
//! ```ignore
//! let steps = typing_steps("Plan a trip", write, TypingOptions::default());
//! let Autoplay { node_ref, is_autoplaying, .. } =
//!     use_autoplay::<Div>(steps, AutoplayOptions::new().loop_after(3000.0));
//! view! { <div node_ref=node_ref>...</div> }
//! ```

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

/// The selector of a focus the keyboard brought.
const FOCUS_VISIBLE: &str = ":focus-visible";

/// A step of a demonstration, as ndekoui's `AutoplayStep`.
#[derive(Clone, Copy)]
pub struct AutoplayStep {
    /// Milliseconds after the previous step.
    pub after: f64,
    /// What a person would trigger.
    pub run: Callback<()>,
}

impl AutoplayStep {
    /// A step that calls `run` `after` milliseconds after the previous one.
    pub fn new(after: f64, run: impl Fn() + Send + Sync + 'static) -> Self {
        let run = Callback::new(move |()| run());
        Self { after, run }
    }
}

/// How a demonstration plays, as ndekoui's `AutoplayOptions`.
#[derive(Clone, Copy)]
pub struct AutoplayOptions {
    /// Starts again this long after the last step. Without it the
    /// demonstration plays once.
    pub loop_after: Option<f64>,
    /// Puts the piece back in its first state before a new round.
    pub on_reset: Option<Callback<()>>,
    /// Whether the demonstration may play.
    pub is_enabled: Signal<bool>,
}

impl AutoplayOptions {
    /// Plays once, enabled, with nothing to reset.
    pub fn new() -> Self {
        Self {
            loop_after: None,
            on_reset: None,
            is_enabled: Signal::stored(true),
        }
    }

    /// Starts again `milliseconds` after the last step.
    pub fn loop_after(self, milliseconds: f64) -> Self {
        Self {
            loop_after: Some(milliseconds),
            ..self
        }
    }

    /// Calls `reset` before a new round.
    pub fn on_reset(self, reset: impl Fn() + Send + Sync + 'static) -> Self {
        let reset = Callback::new(move |()| reset());
        Self {
            on_reset: Some(reset),
            ..self
        }
    }

    /// Plays only while `is_enabled` is true.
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

/// `AutoplayGateContext`: a page that shows several pieces at once can let
/// them play in turn. Under a closed gate a piece holds its place, as it
/// does off screen, and takes up again where it stopped once the gate
/// opens. Without it, the gate is open.
#[derive(Clone, Copy)]
pub struct AutoplayGateContext(pub Signal<bool>);

/// What `use_autoplay` gives the piece.
pub struct Autoplay<E: ElementType> {
    /// The piece's element: the demonstration plays while it is on screen,
    /// and a person takes it over inside it.
    pub node_ref: NodeRef<E>,
    /// Whether enough of the piece is on screen.
    pub is_in_view: Signal<bool>,
    /// Whether the demonstration still runs: not taken over, enabled, and
    /// without reduced motion.
    pub is_autoplaying: Signal<bool>,
    /// Ends the demonstration for good, as a person's press does.
    pub take_over: Callback<()>,
    /// Puts the piece back in its first state and plays again.
    pub restart: Callback<()>,
}

impl<E: ElementType> Clone for Autoplay<E> {
    fn clone(&self) -> Self {
        *self
    }
}

impl<E: ElementType> Copy for Autoplay<E> {}

/// Plays the steps, one timer at a time.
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
    /// Runs `run` after `delay`, or after what was left of a step that
    /// held its place.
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

    /// After the last step: a new round once `loop_after` has passed.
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

    /// The step at `index`, read as it is now.
    fn step_at(self, index: usize) -> Option<AutoplayStep> {
        let steps = self
            .steps
            .try_with_untracked(|steps| steps.get(index).copied());
        steps.flatten()
    }

    /// Stops the timer, and keeps what is left of the step's wait.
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

/// What a listener of the take-over watch calls.
type EventCallback = Closure<dyn Fn(Event)>;

/// Listens inside the piece for a person's press, key or keyboard focus.
/// Dropping it stops listening.
struct TakeOverWatch {
    element: Element,
    on_press: EventCallback,
    on_focus: EventCallback,
}

/// The events that end a demonstration when a person sends them, caught
/// before the piece's own handlers.
const PRESS_EVENTS: [&str; 2] = ["pointerdown", "keydown"];
/// The event of a focus coming into the piece.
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

/// Whether the focus `event` brings is one the keyboard brought, on an
/// HTML element.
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

/// Plays a piece's own demonstration while it is on screen, as ndekoui's
/// `useAutoplay`: hand `node_ref` to the piece's element. Each step calls,
/// after its wait, a handler a person would trigger; `steps` is read as it
/// is when each step plays. The first press or key inside the piece ends
/// the demonstration for good, and so does the keyboard bringing focus
/// into it. It holds its place off screen, in a hidden tab and under a
/// closed [`AutoplayGateContext`], then takes up where it stopped. It does
/// not play under reduced motion. Nothing runs on the server.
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
    // Effects run after mount, and never on the server.
    Effect::new(move |_| {
        let is_playing = should_play.get();
        player.round.track();
        if !is_playing {
            return;
        }
        player.play_next();
        // Runs before the effect runs again, and when the piece goes away.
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
        // Setting the new watch drops the last one, which stops it.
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

/// One step per character of `text`, so a field fills the way a person
/// types into it, as ndekoui's `typingSteps`: each step hands `write` the
/// text typed so far.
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
