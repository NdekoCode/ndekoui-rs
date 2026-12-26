use leptos::prelude::*;
use leptos::tachys::html::element::ElementType;
use leptos::wasm_bindgen::JsCast;
use leptos::wasm_bindgen::closure::Closure;
use leptos::web_sys::js_sys::Array;
use leptos::web_sys::{Element, ResizeObserver, ResizeObserverEntry};

struct WidthWatch {
    observer: ResizeObserver,
    _on_resize: Closure<dyn Fn(Array)>,
}

impl WidthWatch {
    fn start(element: Element, width: RwSignal<f64>) -> Option<Self> {
        let on_resize = Closure::<dyn Fn(Array)>::new(move |entries: Array| {
            let first = entries.get(0);
            let Some(entry) = first.dyn_ref::<ResizeObserverEntry>() else {
                return;
            };
            let next = width_of(entry);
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

fn width_of(entry: &ResizeObserverEntry) -> f64 {
    let rect = entry.content_rect();
    rect.width()
}

pub fn use_container_width<E>(node: NodeRef<E>, fallback: f64) -> Signal<f64>
where
    E: ElementType,
    E::Output: JsCast + Clone + 'static,
{
    let width = RwSignal::new(fallback);
    let watch = StoredValue::new_local(None::<WidthWatch>);
    Effect::new(move |_| {
        let Some(loaded) = node.get() else {
            return;
        };
        let element: Element = loaded.unchecked_into();
        let started = WidthWatch::start(element, width);
        watch.set_value(started);
    });
    on_cleanup(move || {
        let stopped = watch.try_update_value(Option::take);
        drop(stopped);
    });
    width.into()
}
