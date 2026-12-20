use js_sys::Array;
use leptos::html::Div;
use leptos::prelude::*;
use leptos::wasm_bindgen::closure::Closure;
use leptos::wasm_bindgen::{JsCast, JsValue};
use ndekoui_core::motion::{Reveal, RevealPhase};
use web_sys::{Element, IntersectionObserver, IntersectionObserverEntry, IntersectionObserverInit};

use super::scroll::ElementNode;

#[derive(Clone, Copy, Default)]
pub struct InViewOptions {
    pub root: Option<NodeRef<Div>>,
    pub margin: Option<&'static str>,
    pub amount: f64,
    pub once: bool,
}

type EntriesCallback = Closure<dyn FnMut(Array, IntersectionObserver)>;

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

pub fn use_in_view_within(node: ElementNode, options: InViewOptions) -> Signal<bool> {
    let is_in_view = RwSignal::new(false);
    Effect::new(move |_| {
        let Some(element) = node.get() else {
            return;
        };
        let mut root: Option<Element> = None;
        if let Some(area) = options.root {
            let Some(loaded) = area.get() else {
                return;
            };
            root = Some(loaded.into());
        }
        let watch = ViewWatch::start(&element, root.as_ref(), options, is_in_view);
        StoredValue::new_local(watch);
    });
    is_in_view.into()
}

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
