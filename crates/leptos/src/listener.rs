use leptos::wasm_bindgen::JsCast;
use leptos::wasm_bindgen::closure::Closure;
use web_sys::{AddEventListenerOptions, Event, EventListenerOptions, EventTarget};

#[derive(Clone, Copy, Default)]
pub(crate) struct Phase {
    pub(crate) capture: bool,
    pub(crate) passive: bool,
}

pub(crate) const BUBBLE: Phase = Phase {
    capture: false,
    passive: false,
};

pub(crate) const CAPTURE: Phase = Phase {
    capture: true,
    passive: false,
};

pub(crate) const PASSIVE_CAPTURE: Phase = Phase {
    capture: true,
    passive: true,
};

pub(crate) struct Listener {
    target: EventTarget,
    kind: &'static str,
    capture: bool,
    callback: Closure<dyn FnMut(Event)>,
}

impl Listener {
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

pub(crate) fn listen_once(target: &EventTarget, kind: &str, handler: impl FnOnce(Event) + 'static) {
    let callback = Closure::once_into_js(handler);
    let options = AddEventListenerOptions::new();
    options.set_once(true);
    let function = callback.unchecked_ref();
    let _ = target
        .add_event_listener_with_callback_and_add_event_listener_options(kind, function, &options);
}
