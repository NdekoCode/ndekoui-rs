use std::cell::OnceCell;

use js_sys::Array;
use leptos::prelude::*;
use leptos::tachys::html::element::ElementType;
use leptos::wasm_bindgen::closure::Closure;
use leptos::wasm_bindgen::{JsCast, JsValue};
use web_sys::{
    Document, Element, IntersectionObserver, IntersectionObserverEntry, IntersectionObserverInit,
};

thread_local! {
    static PAGE_VISIBILITY: OnceCell<ArcRwSignal<bool>> = const { OnceCell::new() };
}

pub fn use_document_visible() -> Signal<bool> {
    let known = known_visibility();
    let (is_visible, set_is_visible) = signal(known);
    Effect::new(move |_| {
        let page_visibility = page_visibility();
        let visible = page_visibility.get();
        let is_same = is_visible.get_untracked() == visible;
        if is_same {
            return;
        }
        set_is_visible.set(visible);
    });
    is_visible.into()
}

fn known_visibility() -> bool {
    PAGE_VISIBILITY.with(|cell| {
        let visibility = cell.get();
        visibility.is_none_or(|visibility| visibility.get_untracked())
    })
}

fn page_visibility() -> ArcRwSignal<bool> {
    PAGE_VISIBILITY.with(|cell| {
        let visibility = cell.get_or_init(follow_visibility);
        visibility.clone()
    })
}

fn follow_visibility() -> ArcRwSignal<bool> {
    let page = document();
    let is_shown_now = is_shown(&page);
    let visibility = ArcRwSignal::new(is_shown_now);
    let follower = visibility.clone();
    let watched = page.clone();
    let on_change = Closure::<dyn Fn()>::new(move || {
        let shown = is_shown(&watched);
        follower.set(shown);
    });
    let listener = on_change.as_ref().unchecked_ref();
    let _ = page.add_event_listener_with_callback("visibilitychange", listener);
    on_change.forget();
    visibility
}

fn is_shown(page: &Document) -> bool {
    let is_hidden = page.hidden();
    !is_hidden
}

type EntriesCallback = Closure<dyn FnMut(Array, IntersectionObserver)>;

struct SeenWatch {
    observer: IntersectionObserver,
    _on_entries: EntriesCallback,
}

impl SeenWatch {
    fn start(element: &Element, is_seen: RwSignal<bool>) -> Option<Self> {
        let on_entries =
            EntriesCallback::new(move |entries: Array, observer: IntersectionObserver| {
                let has_shown = entries.iter().any(|entry| {
                    let entry: IntersectionObserverEntry = entry.unchecked_into();
                    entry.is_intersecting()
                });
                if !has_shown {
                    return;
                }
                observer.disconnect();
                is_seen.try_set(true);
            });
        let callback = on_entries.as_ref().unchecked_ref();
        let observer = IntersectionObserver::new(callback).ok()?;
        observer.observe(element);
        let watch = Self {
            observer,
            _on_entries: on_entries,
        };
        Some(watch)
    }
}

impl Drop for SeenWatch {
    fn drop(&mut self) {
        self.observer.disconnect();
    }
}

pub fn use_seen<E>(node: NodeRef<E>) -> Signal<bool>
where
    E: ElementType,
    E::Output: JsCast + Clone + 'static,
{
    let is_seen = RwSignal::new(false);
    let watch = StoredValue::new_local(None::<SeenWatch>);
    Effect::new(move |_| {
        let Some(loaded) = node.get() else {
            return;
        };
        let has_been_seen = is_seen.get_untracked();
        if has_been_seen {
            return;
        }
        let element: &Element = loaded.unchecked_ref();
        let started = SeenWatch::start(element, is_seen);
        watch.set_value(started);
    });
    on_cleanup(move || {
        let stopped = watch.try_update_value(Option::take);
        drop(stopped);
    });
    is_seen.into()
}

type ViewCallback = Closure<dyn FnMut(Array)>;

struct ViewWatch {
    observer: IntersectionObserver,
    _on_entries: ViewCallback,
}

impl ViewWatch {
    fn start(element: &Element, amount: f64, is_in_view: RwSignal<bool>) -> Option<Self> {
        let on_entries = ViewCallback::new(move |entries: Array| {
            let last = entries.iter().last();
            let Some(last) = last else {
                return;
            };
            let entry: IntersectionObserverEntry = last.unchecked_into();
            let is_intersecting = entry.is_intersecting();
            let current = is_in_view.try_get_untracked();
            let is_same = current == Some(is_intersecting);
            if is_same {
                return;
            }
            is_in_view.try_set(is_intersecting);
        });
        let options = IntersectionObserverInit::new();
        let threshold = JsValue::from_f64(amount);
        options.set_threshold(&threshold);
        let callback = on_entries.as_ref().unchecked_ref();
        let observer = IntersectionObserver::new_with_options(callback, &options).ok()?;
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

pub fn use_in_view<E>(node: NodeRef<E>, amount: f64) -> Signal<bool>
where
    E: ElementType,
    E::Output: JsCast + Clone + 'static,
{
    let is_in_view = RwSignal::new(false);
    let watch = StoredValue::new_local(None::<ViewWatch>);
    Effect::new(move |_| {
        let Some(loaded) = node.get() else {
            return;
        };
        let element: &Element = loaded.unchecked_ref();
        let started = ViewWatch::start(element, amount, is_in_view);
        watch.set_value(started);
    });
    on_cleanup(move || {
        let stopped = watch.try_update_value(Option::take);
        drop(stopped);
    });
    is_in_view.into()
}
