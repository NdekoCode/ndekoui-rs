use std::cell::RefCell;
use std::rc::Rc;

use js_sys::Array;
use leptos::prelude::*;
use leptos::tachys::html::element::ElementType;
use leptos::wasm_bindgen::JsCast;
use leptos::wasm_bindgen::closure::Closure;
use ndekoui_core::kept_height::{KeptHeight, min_height_of};
use web_sys::{HtmlElement, ResizeObserver};

const MIN_HEIGHT: &str = "min-height";

struct KeptWatch {
    element: HtmlElement,
    observer: ResizeObserver,
    _on_resize: Closure<dyn FnMut(Array)>,
}

impl KeptWatch {
    fn start(element: HtmlElement) -> Option<Self> {
        let width = f64::from(element.offset_width());
        let kept = Rc::new(RefCell::new(KeptHeight::new(width)));
        let observed = element.clone();
        let on_resize = Closure::<dyn FnMut(Array)>::new(move |_entries: Array| {
            keep(&observed, &kept);
        });
        let callback = on_resize.as_ref().unchecked_ref();
        let observer = ResizeObserver::new(callback).ok()?;
        observer.observe(&element);
        let watch = Self {
            element,
            observer,
            _on_resize: on_resize,
        };
        Some(watch)
    }
}

impl Drop for KeptWatch {
    fn drop(&mut self) {
        self.observer.disconnect();
        let style = self.element.style();
        let _ = style.remove_property(MIN_HEIGHT);
    }
}

fn keep(element: &HtmlElement, kept: &RefCell<KeptHeight>) {
    let mut kept = kept.borrow_mut();
    let style = element.style();
    let width = f64::from(element.offset_width());
    let has_new_width = kept.read_width(width);
    if has_new_width {
        let _ = style.remove_property(MIN_HEIGHT);
    }
    let height = f64::from(element.offset_height());
    let taller = kept.read_height(height);
    let Some(taller) = taller else {
        return;
    };
    let min_height = min_height_of(taller);
    let _ = style.set_property(MIN_HEIGHT, &min_height);
}

pub fn use_kept_height<E>(node: NodeRef<E>)
where
    E: ElementType,
    E::Output: JsCast + Clone + 'static,
{
    let watch = StoredValue::new_local(None::<KeptWatch>);
    Effect::new(move |_| {
        let Some(loaded) = node.get() else {
            return;
        };
        let element: &HtmlElement = loaded.unchecked_ref();
        let observed = element.clone();
        let started = KeptWatch::start(observed);
        watch.set_value(started);
    });
    on_cleanup(move || {
        let stopped = watch.try_update_value(Option::take);
        drop(stopped);
    });
}
