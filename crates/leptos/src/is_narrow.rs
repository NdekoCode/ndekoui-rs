use js_sys::Array;
use leptos::prelude::*;
use leptos::tachys::html::element::ElementType;
use leptos::wasm_bindgen::JsCast;
use leptos::wasm_bindgen::closure::Closure;
use ndekoui_core::is_narrow::is_narrow_at;
use web_sys::{Element, ResizeObserver, ResizeObserverEntry};

struct NarrowWatch {
    observer: ResizeObserver,
    _on_resize: Closure<dyn FnMut(Array)>,
}

impl NarrowWatch {
    fn start(element: &Element, breakpoint_rem: f64, is_narrow: RwSignal<bool>) -> Option<Self> {
        let on_resize = Closure::<dyn FnMut(Array)>::new(move |entries: Array| {
            read(&entries, breakpoint_rem, is_narrow);
        });
        let callback = on_resize.as_ref().unchecked_ref();
        let observer = ResizeObserver::new(callback).ok()?;
        observer.observe(element);
        let watch = Self {
            observer,
            _on_resize: on_resize,
        };
        Some(watch)
    }
}

impl Drop for NarrowWatch {
    fn drop(&mut self) {
        self.observer.disconnect();
    }
}

fn read(entries: &Array, breakpoint_rem: f64, is_narrow: RwSignal<bool>) {
    let first = entries.get(0);
    let Ok(entry) = first.dyn_into::<ResizeObserverEntry>() else {
        return;
    };
    let width = entry.content_rect().width();
    let root_font_size = root_font_size();
    let is_below = is_narrow_at(width, breakpoint_rem, root_font_size);
    let current = is_narrow.try_get_untracked();
    let is_same = current == Some(is_below);
    if is_same {
        return;
    }
    let _ = is_narrow.try_set(is_below);
}

fn root_font_size() -> f64 {
    let root = document().document_element();
    let Some(root) = root else {
        return f64::NAN;
    };
    let computed = window().get_computed_style(&root);
    let Ok(Some(style)) = computed else {
        return f64::NAN;
    };
    let read = style.get_property_value("font-size");
    let font_size = read.unwrap_or_default();
    let number = font_size.trim_end_matches("px");
    let parsed = number.parse::<f64>();
    parsed.unwrap_or(f64::NAN)
}

pub fn use_is_narrow<E>(node: NodeRef<E>, breakpoint_rem: f64) -> Signal<bool>
where
    E: ElementType,
    E::Output: JsCast + Clone + 'static,
{
    let is_narrow = RwSignal::new(false);
    let watch = StoredValue::new_local(None::<NarrowWatch>);
    Effect::new(move |_| {
        let Some(loaded) = node.get() else {
            return;
        };
        let element: &Element = loaded.unchecked_ref();
        let started = NarrowWatch::start(element, breakpoint_rem, is_narrow);
        watch.set_value(started);
    });
    on_cleanup(move || {
        let stopped = watch.try_update_value(Option::take);
        drop(stopped);
    });
    is_narrow.into()
}
