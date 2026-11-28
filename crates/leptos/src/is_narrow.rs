//! Whether an element is narrower than a breakpoint, for Leptos, as
//! ndekoui's `useIsNarrow`: a `ResizeObserver` reads the element's content
//! width each time it changes, against a breakpoint in rem read at the
//! root font size, as `is_narrow` in `ndekoui-core` decides.
//!
//! The layout folds with container variants in CSS. This tells the code
//! the same thing, for what CSS cannot do: mount one copy of a panel, or
//! make the page behind an open sheet inert.
//!
//! ```ignore
//! let shell = NodeRef::<Div>::new();
//! let is_narrow = use_is_narrow(shell, 48.0);
//! view! { <div node_ref=shell>{move || is_narrow.get()}</div> }
//! ```

use js_sys::Array;
use leptos::prelude::*;
use leptos::tachys::html::element::ElementType;
use leptos::wasm_bindgen::JsCast;
use leptos::wasm_bindgen::closure::Closure;
use ndekoui_core::is_narrow::is_narrow_at;
use web_sys::{Element, ResizeObserver, ResizeObserverEntry};

/// A resize observer on one element, which stops when it is dropped.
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

/// Reads the first entry of a resize, as React reads `[entry]`.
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

/// The root element's computed font size in pixels, read as `parseFloat`
/// reads `16px`.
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

/// Whether the element `node` holds is narrower than `breakpoint_rem`, as
/// ndekoui's `useIsNarrow`: false until the element first resizes, then
/// true while its content box is below the breakpoint. On the server it
/// stays false, as React's first render.
pub fn use_is_narrow<E>(node: NodeRef<E>, breakpoint_rem: f64) -> Signal<bool>
where
    E: ElementType,
    E::Output: JsCast + Clone + 'static,
{
    let is_narrow = RwSignal::new(false);
    let watch = StoredValue::new_local(None::<NarrowWatch>);
    // Effects run after mount, and never on the server.
    Effect::new(move |_| {
        let Some(loaded) = node.get() else {
            return;
        };
        let element: &Element = loaded.unchecked_ref();
        let started = NarrowWatch::start(element, breakpoint_rem, is_narrow);
        // Setting the new watch drops the last one, which stops it.
        watch.set_value(started);
    });
    on_cleanup(move || {
        let stopped = watch.try_update_value(Option::take);
        drop(stopped);
    });
    is_narrow.into()
}
