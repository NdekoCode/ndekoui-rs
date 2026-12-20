//! The hover and the keyboard focus of the link or button an element sits
//! in, for a text that moves with its control. Text outside a link or a
//! button never reacts to the pointer: plain text that moves on hover reads
//! as something to click.

use leptos::prelude::*;
use leptos::tachys::html::element::ElementType;
use leptos::wasm_bindgen::JsCast;
use leptos::wasm_bindgen::closure::Closure;
use ndekoui_core::motion::INTERACTIVE_ANCESTOR;
use web_sys::{Element, Event, PointerEvent};

const TOUCH: &str = "touch";
const FOCUS_VISIBLE: &str = ":focus-visible";

type Handler = Closure<dyn Fn(Event)>;

/// What happens to the control around an element.
#[derive(Clone, Copy)]
pub struct AncestorActivity {
    /// A mouse or a pen rests on it. A finger does not hover.
    pub is_hovered: Signal<bool>,
    /// It holds the focus the keyboard gave.
    pub is_focused: Signal<bool>,
}

/// The listeners on the control. Dropping them stops listening.
struct ActivityWatch {
    control: Element,
    handlers: Vec<(&'static str, Handler)>,
}

impl ActivityWatch {
    /// Listens on the control around `element`, if it sits in one.
    fn start(
        element: &Element,
        is_hovered: RwSignal<bool>,
        is_focused: RwSignal<bool>,
    ) -> Option<Self> {
        let found = element.closest(INTERACTIVE_ANCESTOR);
        let control = found.ok().flatten()?;
        let on_enter = Handler::new(move |event: Event| {
            if !is_touch(&event) {
                is_hovered.try_set(true);
            }
        });
        let on_leave = Handler::new(move |_: Event| {
            is_hovered.try_set(false);
        });
        let on_focus = Handler::new(move |event: Event| {
            let is_from_keyboard = is_keyboard_focus(&event);
            is_focused.try_set(is_from_keyboard);
        });
        let on_blur = Handler::new(move |_: Event| {
            is_focused.try_set(false);
        });
        let handlers = vec![
            ("pointerenter", on_enter),
            ("pointerleave", on_leave),
            ("focusin", on_focus),
            ("focusout", on_blur),
        ];
        for (name, handler) in &handlers {
            let listener = handler.as_ref().unchecked_ref();
            let _ = control.add_event_listener_with_callback(name, listener);
        }
        Some(Self { control, handlers })
    }
}

impl Drop for ActivityWatch {
    fn drop(&mut self) {
        for (name, handler) in &self.handlers {
            let listener = handler.as_ref().unchecked_ref();
            let _ = self
                .control
                .remove_event_listener_with_callback(name, listener);
        }
    }
}

fn is_touch(event: &Event) -> bool {
    let pointer = event.dyn_ref::<PointerEvent>();
    pointer.is_some_and(|pointer| pointer.pointer_type() == TOUCH)
}

fn is_keyboard_focus(event: &Event) -> bool {
    let target = event.target();
    let element = target.and_then(|target| target.dyn_into::<Element>().ok());
    let Some(element) = element else {
        return false;
    };
    let matched = element.matches(FOCUS_VISIBLE);
    matched.unwrap_or(false)
}

/// Follows the control around the element `node` holds, while
/// `is_listening`.
pub fn use_ancestor_activity<E>(node: NodeRef<E>, is_listening: Signal<bool>) -> AncestorActivity
where
    E: ElementType,
    E::Output: JsCast + Clone + 'static,
{
    let is_hovered = RwSignal::new(false);
    let is_focused = RwSignal::new(false);
    let watch = StoredValue::new_local(None::<ActivityWatch>);
    // Effects run after mount, and never on the server.
    Effect::new(move |_| {
        let is_wanted = is_listening.get();
        let loaded = node.get();
        // Dropping the last watch stops it.
        watch.set_value(None);
        if !is_wanted {
            return;
        }
        let Some(loaded) = loaded else {
            return;
        };
        let element: &Element = loaded.unchecked_ref();
        let started = ActivityWatch::start(element, is_hovered, is_focused);
        watch.set_value(started);
    });
    on_cleanup(move || {
        let stopped = watch.try_update_value(Option::take);
        drop(stopped);
    });
    AncestorActivity {
        is_hovered: is_hovered.into(),
        is_focused: is_focused.into(),
    }
}
