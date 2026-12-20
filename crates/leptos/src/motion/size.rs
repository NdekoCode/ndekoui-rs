use leptos::prelude::*;
use leptos::tachys::html::element::ElementType;
use leptos::tachys::html::node_ref::NodeRefContainer;
use leptos::wasm_bindgen::JsCast;
use leptos::wasm_bindgen::closure::Closure;
use ndekoui_core::motion::MeasuredSize;
use web_sys::{Element, ResizeObserver, ResizeObserverEntry, ResizeObserverSize};

#[derive(Clone, Copy)]
pub struct MeasuredElement {
    element: RwSignal<Option<Element>, LocalStorage>,
    size: RwSignal<Option<MeasuredSize>>,
}

impl MeasuredElement {
    pub fn node(&self) -> MeasuredNode {
        MeasuredNode {
            element: self.element,
        }
    }

    pub fn size(&self) -> Option<MeasuredSize> {
        self.size.get()
    }
}

#[derive(Clone, Copy)]
pub struct MeasuredNode {
    element: RwSignal<Option<Element>, LocalStorage>,
}

impl<E: ElementType> NodeRefContainer<E> for MeasuredNode {
    fn load(self, element: &Element) {
        let loaded = element.clone();
        self.element.set(Some(loaded));
    }
}

pub fn use_measured_size() -> MeasuredElement {
    let element = RwSignal::new_local(None);
    let size = RwSignal::new(None);
    Effect::new(move |_| {
        let Some(element) = element.get() else {
            return;
        };
        let watch = SizeWatch::start(&element, size);
        StoredValue::new_local(watch);
    });
    MeasuredElement { element, size }
}

struct SizeWatch {
    observer: ResizeObserver,
    _on_resize: Closure<dyn FnMut(js_sys::Array)>,
}

impl SizeWatch {
    fn start(element: &Element, size: RwSignal<Option<MeasuredSize>>) -> Option<Self> {
        let on_resize = Closure::<dyn FnMut(js_sys::Array)>::new(move |entries| {
            let measured = border_box_of(&entries);
            if measured.is_some() {
                let _ = size.try_set(measured);
            }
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

impl Drop for SizeWatch {
    fn drop(&mut self) {
        self.observer.disconnect();
    }
}

fn border_box_of(entries: &js_sys::Array) -> Option<MeasuredSize> {
    let first_entry = entries.get(0);
    let entry = first_entry.dyn_into::<ResizeObserverEntry>().ok()?;
    let boxes = entry.border_box_size();
    let first_box = boxes.get(0);
    let border_box = first_box.dyn_into::<ResizeObserverSize>().ok()?;
    let measured = MeasuredSize {
        width: border_box.inline_size(),
        height: border_box.block_size(),
    };
    Some(measured)
}
