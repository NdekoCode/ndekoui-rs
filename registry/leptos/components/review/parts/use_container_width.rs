//! The width of an element as it resizes, as the review group's
//! `useContainerWidth`. A piece in a narrow column of a wide window
//! switches layout by the room it has, which the viewport cannot tell.

use leptos::prelude::*;
use leptos::tachys::html::element::ElementType;
use leptos::wasm_bindgen::JsCast;
use leptos::wasm_bindgen::closure::Closure;
use web_sys::{Element, ResizeObserver};

/// Reads the width again each time the element changes size. Dropping it
/// stops watching.
struct WidthWatch {
    observer: ResizeObserver,
    _on_resize: Closure<dyn Fn()>,
}

impl WidthWatch {
    fn start(element: Element, width: RwSignal<f64>) -> Option<Self> {
        let measured = element.clone();
        let on_resize = Closure::<dyn Fn()>::new(move || {
            let next = width_of(&measured);
            width.try_set(next);
        });
        let callback = on_resize.as_ref().unchecked_ref();
        let observer = ResizeObserver::new(callback).ok()?;
        observer.observe(&element);
        let watch = Self {
            observer,
            _on_resize: on_resize,
        };
        Some(watch)
    }
}

impl Drop for WidthWatch {
    fn drop(&mut self) {
        self.observer.disconnect();
    }
}

/// The width of the element's box. The elements this group measures have
/// no padding or border, so it is their content box, as React reads it.
fn width_of(element: &Element) -> f64 {
    let rect = element.get_bounding_client_rect();
    rect.width()
}

/// The width of the element `node` holds: `fallback` until it is measured,
/// as on the server, then its width each time it resizes.
pub fn use_container_width<E>(node: NodeRef<E>, fallback: f64) -> Signal<f64>
where
    E: ElementType,
    E::Output: JsCast + Clone + 'static,
{
    let width = RwSignal::new(fallback);
    let watch = StoredValue::new_local(None::<WidthWatch>);
    // Effects run after mount, and never on the server.
    Effect::new(move |_| {
        let Some(loaded) = node.get() else {
            return;
        };
        let element: Element = loaded.unchecked_into();
        let started = WidthWatch::start(element, width);
        // Setting the new watch drops the last one, which stops it.
        watch.set_value(started);
    });
    on_cleanup(move || {
        let stopped = watch.try_update_value(Option::take);
        drop(stopped);
    });
    width.into()
}
