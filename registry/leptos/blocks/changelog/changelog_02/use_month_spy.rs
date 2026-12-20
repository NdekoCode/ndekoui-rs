use std::collections::HashSet;

use leptos::html::Div;
use leptos::prelude::*;
use leptos::wasm_bindgen::closure::Closure;
use leptos::wasm_bindgen::{JsCast, JsValue};
use leptos::web_sys::js_sys::Array;
use leptos::web_sys::{
    Element, IntersectionObserver, IntersectionObserverEntry, IntersectionObserverInit, NodeList,
};

const BOTTOM_TOLERANCE_PX: i32 = 2;

/// A month counts as the one being read while it crosses the top 30% of the frame.
const READING_BAND: &str = "0px 0px -70% 0px";

const MONTH_ATTRIBUTE: &str = "data-month";

const MONTH_SELECTOR: &str = "[data-month]";

/// What the observer calls with the entries it reports.
type EntriesCallback = Closure<dyn FnMut(Array, IntersectionObserver)>;

fn is_at_bottom(frame: &Element) -> bool {
    let reach = frame.scroll_top() + frame.client_height();
    let bottom = frame.scroll_height() - BOTTOM_TOLERANCE_PX;
    reach >= bottom
}

fn month_of(section: &Element) -> String {
    let month = section.get_attribute(MONTH_ATTRIBUTE);
    month.unwrap_or_default()
}

fn elements_of(list: &NodeList) -> Vec<Element> {
    let mut elements = Vec::new();
    for index in 0..list.length() {
        let node = list.item(index);
        let element = node.and_then(|node| node.dyn_into::<Element>().ok());
        if let Some(element) = element {
            elements.push(element);
        }
    }
    elements
}

/// The first section of the page inside the band becomes the active month.
fn settle(sections: &[Element], in_band: &HashSet<String>, active_id: RwSignal<Option<String>>) {
    let first = sections.iter().find(|section| {
        let id = month_of(section);
        in_band.contains(&id)
    });
    let Some(first) = first else {
        return;
    };
    let month = month_of(first);
    if month.is_empty() {
        return;
    }
    active_id.try_set(Some(month));
}

/// Follows the months of the frame and the frame's scroll. Dropping it stops both.
struct MonthWatch {
    observer: IntersectionObserver,
    frame: Element,
    _on_entries: EntriesCallback,
    on_scroll: Closure<dyn FnMut()>,
}

impl MonthWatch {
    fn start(frame: &Element, active_id: RwSignal<Option<String>>) -> Option<Self> {
        let found = frame.query_selector_all(MONTH_SELECTOR).ok()?;
        let sections = elements_of(&found);
        let watched = sections.clone();
        let mut in_band: HashSet<String> = HashSet::new();
        let on_entries =
            EntriesCallback::new(move |entries: Array, _observer: IntersectionObserver| {
                for entry in entries.iter() {
                    let entry: IntersectionObserverEntry = entry.unchecked_into();
                    let id = month_of(&entry.target());
                    if entry.is_intersecting() {
                        in_band.insert(id);
                    } else {
                        in_band.remove(&id);
                    }
                }
                settle(&watched, &in_band, active_id);
            });
        let options = IntersectionObserverInit::new();
        options.set_root(Some(frame));
        options.set_root_margin(READING_BAND);
        options.set_threshold(&JsValue::from_f64(0.0));
        let callback = on_entries.as_ref().unchecked_ref();
        let observer = IntersectionObserver::new_with_options(callback, &options).ok()?;
        for section in &sections {
            observer.observe(section);
        }
        let scrolled = frame.clone();
        let last = sections.last();
        let last_month = last.map(month_of);
        // At the very end of the list the last month is read, even when it is too short to
        // reach the band.
        let on_scroll = Closure::<dyn FnMut()>::new(move || {
            let Some(month) = last_month.clone() else {
                return;
            };
            if month.is_empty() {
                return;
            }
            if !is_at_bottom(&scrolled) {
                return;
            }
            active_id.try_set(Some(month));
        });
        let listener = on_scroll.as_ref().unchecked_ref();
        let _ = frame.add_event_listener_with_callback("scroll", listener);
        let watch = Self {
            observer,
            frame: frame.clone(),
            _on_entries: on_entries,
            on_scroll,
        };
        Some(watch)
    }
}

impl Drop for MonthWatch {
    fn drop(&mut self) {
        self.observer.disconnect();
        let listener = self.on_scroll.as_ref().unchecked_ref();
        let _ = self
            .frame
            .remove_event_listener_with_callback("scroll", listener);
    }
}

/// The month under the top of the frame, followed as it scrolls. `months_key` changes when the
/// months on show do, so the sections are watched again.
pub fn use_month_spy(frame_ref: NodeRef<Div>, months_key: Memo<String>) -> Signal<Option<String>> {
    let active_id = RwSignal::new(None::<String>);
    // Effects run after mount, and never on the server. The sections are read once the page has
    // drawn the months on show.
    Effect::new(move |_| {
        months_key.track();
        let Some(frame) = frame_ref.get() else {
            return;
        };
        let watch = StoredValue::new_local(None::<MonthWatch>);
        let start = move || {
            let started = MonthWatch::start(&frame, active_id);
            watch.try_set_value(started);
        };
        let handle = request_animation_frame_with_handle(start).ok();
        // Runs before the effect runs again, and when the block goes away: the watch is
        // dropped, which stops it.
        on_cleanup(move || {
            if let Some(handle) = handle {
                handle.cancel();
            }
            watch.try_set_value(None);
        });
    });
    active_id.into()
}
