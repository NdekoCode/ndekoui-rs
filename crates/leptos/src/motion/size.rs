//! Measuring an element's border box as it changes, as ndekoui's
//! `AnimatedSize` reads its content with a `ResizeObserver`.
//!
//! ```ignore
//! let content = use_measured_size();
//! let style = move || {
//!     let size = content.size();
//!     size_style(SizeAxis::Height, size, &transition)
//! };
//! view! {
//!     <div class="overflow-hidden" style=style>
//!         <div node_ref=content.node()>{children()}</div>
//!     </div>
//! }
//! ```

use leptos::prelude::*;
use leptos::tachys::html::element::ElementType;
use leptos::tachys::html::node_ref::NodeRefContainer;
use leptos::wasm_bindgen::JsCast;
use leptos::wasm_bindgen::closure::Closure;
use ndekoui_core::motion::MeasuredSize;
use web_sys::{Element, ResizeObserver, ResizeObserverEntry, ResizeObserverSize};

/// An element measured as its size changes: hand `node()` to its
/// `node_ref`, then read `size()`.
#[derive(Clone, Copy)]
pub struct MeasuredElement {
    element: RwSignal<Option<Element>, LocalStorage>,
    size: RwSignal<Option<MeasuredSize>>,
}

impl MeasuredElement {
    /// What the element's `node_ref` takes.
    pub fn node(&self) -> MeasuredNode {
        MeasuredNode {
            element: self.element,
        }
    }

    /// The element's border box, followed as it changes. It is `None` until
    /// the element is in the page and measured, so the server render and
    /// the hydration have none.
    pub fn size(&self) -> Option<MeasuredSize> {
        self.size.get()
    }
}

/// What an element's `node_ref` takes to be measured.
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

/// Measures the element that takes `node()`, as ndekoui's
/// `useMeasuredSize` does: a `ResizeObserver` reads its border box each time
/// it changes, from its first layout on, until the component goes away.
pub fn use_measured_size() -> MeasuredElement {
    let element = RwSignal::new_local(None);
    let size = RwSignal::new(None);
    // Effects run after mount, and never on the server.
    Effect::new(move |_| {
        let Some(element) = element.get() else {
            return;
        };
        let watch = SizeWatch::start(&element, size);
        // Owned by this run of the effect, so the watch is dropped, which
        // stops it, when the effect runs again or goes away.
        StoredValue::new_local(watch);
    });
    MeasuredElement { element, size }
}

/// A resize observer on one element, which stops when it is dropped.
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

/// The border box the first entry reports, as ndekoui reads it: the inline
/// size as the width and the block size as the height.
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
