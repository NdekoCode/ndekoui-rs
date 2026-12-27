#![allow(dead_code, reason = "each item uses only some of the helpers")]

use std::cell::Cell;

use leptos::ev;
use leptos::prelude::*;
use leptos::tachys::html::element::ElementType;
use leptos::wasm_bindgen::JsCast;
use leptos::wasm_bindgen::closure::Closure;
use leptos::web_sys::{Element, HtmlElement, HtmlTextAreaElement, ResizeObserver};

fn fit_height(field: &HtmlTextAreaElement, max_height: f64) {
    let style = HtmlElement::style(field);
    let _ = style.set_property("height", "auto");
    let scroll_height = f64::from(field.scroll_height());
    let height = scroll_height.min(max_height);
    let _ = style.set_property("height", &format!("{height}px"));
}

pub fn textarea_of(host: &Element) -> Option<HtmlTextAreaElement> {
    let own = host.clone().dyn_into::<HtmlTextAreaElement>();
    if let Ok(field) = own {
        return Some(field);
    }
    let found = host.query_selector("textarea").ok().flatten()?;
    found.dyn_into::<HtmlTextAreaElement>().ok()
}

struct WidthWatch {
    observer: ResizeObserver,
    _on_resize: Closure<dyn Fn()>,
}

impl WidthWatch {
    fn start(field: HtmlTextAreaElement, max_height: f64) -> Option<Self> {
        let watched = field.clone();
        let last_width = Cell::new(field.offset_width());
        let on_resize = Closure::<dyn Fn()>::new(move || {
            let width = watched.offset_width();
            if width == last_width.get() {
                return;
            }
            last_width.set(width);
            fit_height(&watched, max_height);
        });
        let callback = on_resize.as_ref().unchecked_ref();
        let observer = ResizeObserver::new(callback).ok()?;
        observer.observe(&field);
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

pub fn use_autosize<E>(host: NodeRef<E>, value: Signal<String>, max_height: f64)
where
    E: ElementType,
    E::Output: JsCast + Clone + 'static,
{
    Effect::new(move |_| {
        let _ = value.get();
        let Some(host) = host.get() else {
            return;
        };
        let element = host.unchecked_ref::<Element>();
        let Some(field) = textarea_of(element) else {
            return;
        };
        fit_height(&field, max_height);
        let watch = WidthWatch::start(field, max_height);
        StoredValue::new_local(watch);
    });
}

pub fn is_send_key(event: &ev::KeyboardEvent) -> bool {
    let is_enter = event.key() == "Enter";
    let is_new_line = event.shift_key();
    let is_composing = event.is_composing();
    let is_plain_enter = is_enter && !is_new_line;
    is_plain_enter && !is_composing
}
