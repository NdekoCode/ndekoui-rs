//! Page listeners the modal parts add and remove themselves: one that lives
//! until it is dropped, and one that runs once.

use leptos::wasm_bindgen::JsCast;
use leptos::wasm_bindgen::closure::Closure;
use web_sys::{AddEventListenerOptions, Event, EventListenerOptions, EventTarget};

/// When a listener runs, and whether it may cancel the event.
#[derive(Clone, Copy, Default)]
pub(crate) struct Phase {
    /// Before the event reaches its target.
    pub(crate) capture: bool,
    /// Without the right to cancel it, as a touch listener should be.
    pub(crate) passive: bool,
}

/// The phase of a listener that runs as the event bubbles.
pub(crate) const BUBBLE: Phase = Phase {
    capture: false,
    passive: false,
};

/// The phase of a listener that runs before the event reaches its target.
pub(crate) const CAPTURE: Phase = Phase {
    capture: true,
    passive: false,
};

/// The same, without the right to cancel it.
pub(crate) const PASSIVE_CAPTURE: Phase = Phase {
    capture: true,
    passive: true,
};

/// A listener removed when dropped.
pub(crate) struct Listener {
    target: EventTarget,
    kind: &'static str,
    capture: bool,
    callback: Closure<dyn FnMut(Event)>,
}

impl Listener {
    /// Listens to `kind` events on `target` until dropped.
    pub(crate) fn new(
        target: &EventTarget,
        kind: &'static str,
        phase: Phase,
        handler: impl FnMut(Event) + 'static,
    ) -> Self {
        let callback = Closure::<dyn FnMut(Event)>::new(handler);
        let options = AddEventListenerOptions::new();
        options.set_capture(phase.capture);
        options.set_passive(phase.passive);
        let function = callback.as_ref().unchecked_ref();
        let _ = target.add_event_listener_with_callback_and_add_event_listener_options(
            kind, function, &options,
        );
        let target = target.clone();
        let capture = phase.capture;
        Self {
            target,
            kind,
            capture,
            callback,
        }
    }
}

impl Drop for Listener {
    fn drop(&mut self) {
        let options = EventListenerOptions::new();
        options.set_capture(self.capture);
        let function = self.callback.as_ref().unchecked_ref();
        let _ = self
            .target
            .remove_event_listener_with_callback_and_event_listener_options(
                self.kind, function, &options,
            );
    }
}

/// Runs `handler` once, when the next event of `kind` reaches `target` as
/// it bubbles: added while the event goes down to its target, it runs for
/// that same event.
pub(crate) fn listen_once(target: &EventTarget, kind: &str, handler: impl FnOnce(Event) + 'static) {
    let callback = Closure::once_into_js(handler);
    let options = AddEventListenerOptions::new();
    options.set_once(true);
    let function = callback.unchecked_ref();
    let _ = target
        .add_event_listener_with_callback_and_add_event_listener_options(kind, function, &options);
}
