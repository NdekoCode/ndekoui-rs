//! Whether an element is in view, in the page or in a scrolling area, as
//! motion's `useInView`, and the move between two looks it drives.
//!
//! ```ignore
//! let node = ElementNode::new();
//! let is_in_view = use_in_view_within(node, InViewOptions { once: true, ..Default::default() });
//! let style = use_reveal(reveal, is_in_view);
//! view! { <div node_ref=node style=style>{children()}</div> }
//! ```

use js_sys::Array;
use leptos::html::Div;
use leptos::prelude::*;
use leptos::wasm_bindgen::closure::Closure;
use leptos::wasm_bindgen::{JsCast, JsValue};
use ndekoui_core::motion::{Reveal, RevealPhase};
use web_sys::{
    Element, IntersectionObserver, IntersectionObserverEntry, IntersectionObserverInit,
};

use super::scroll::ElementNode;

/// When an element counts as in view, as motion's `useInView` takes it.
#[derive(Clone, Copy, Default)]
pub struct InViewOptions {
    /// The area that shows the element: the window when there is none.
    pub root: Option<NodeRef<Div>>,
    /// Grows or shrinks that area, as `"0px 0px -200px 0px"`.
    pub margin: Option<&'static str>,
    /// The share of the element that must show, from 0 (any part of it) to 1.
    pub amount: f64,
    /// Stays in view for good once it has been.
    pub once: bool,
}

type EntriesCallback = Closure<dyn FnMut(Array, IntersectionObserver)>;

/// Watches an element until it is dropped.
struct ViewWatch {
    observer: IntersectionObserver,
    _on_entries: EntriesCallback,
}

impl ViewWatch {
    fn start(
        element: &Element,
        root: Option<&Element>,
        options: InViewOptions,
        is_in_view: RwSignal<bool>,
    ) -> Option<Self> {
        let on_entries =
            EntriesCallback::new(move |entries: Array, observer: IntersectionObserver| {
                for entry in entries.iter() {
                    let entry: IntersectionObserverEntry = entry.unchecked_into();
                    let is_intersecting = entry.is_intersecting();
                    let current = is_in_view.try_get_untracked();
                    let is_same = current == Some(is_intersecting);
                    if is_same {
                        continue;
                    }
                    is_in_view.try_set(is_intersecting);
                    if options.once {
                        observer.disconnect();
                        return;
                    }
                }
            });
        let settings = IntersectionObserverInit::new();
        settings.set_threshold(&JsValue::from_f64(options.amount));
        settings.set_root(root);
        if let Some(margin) = options.margin {
            settings.set_root_margin(margin);
        }
        let callback = on_entries.as_ref().unchecked_ref();
        let observer = IntersectionObserver::new_with_options(callback, &settings).ok()?;
        observer.observe(element);
        let watch = Self {
            observer,
            _on_entries: on_entries,
        };
        Some(watch)
    }
}

impl Drop for ViewWatch {
    fn drop(&mut self) {
        self.observer.disconnect();
    }
}

/// Whether the element `node` holds is in view, as `options` says: `false`
/// until it first shows, as on the server.
pub fn use_in_view_within(node: ElementNode, options: InViewOptions) -> Signal<bool> {
    let is_in_view = RwSignal::new(false);
    // Effects run after mount, and never on the server.
    Effect::new(move |_| {
        let Some(element) = node.get() else {
            return;
        };
        let mut root: Option<Element> = None;
        if let Some(area) = options.root {
            // An area that is not in the page yet runs the effect again.
            let Some(loaded) = area.get() else {
                return;
            };
            root = Some(loaded.into());
        }
        let watch = ViewWatch::start(&element, root.as_ref(), options, is_in_view);
        // Owned by this run of the effect, so the watch is dropped, which
        // stops it, when the effect runs again or goes away.
        StoredValue::new_local(watch);
    });
    is_in_view.into()
}

/// The inline style of an element that moves between the two looks of
/// `reveal` as `is_visible` changes. It starts hidden, without moving.
pub fn use_reveal(reveal: Signal<Reveal>, is_visible: Signal<bool>) -> Signal<String> {
    let phase = Memo::new(move |previous: Option<&RevealPhase>| {
        let last = previous.copied().unwrap_or_default();
        last.next(is_visible.get())
    });
    Signal::derive(move || {
        let reveal = reveal.get();
        reveal.style(phase.get())
    })
}
