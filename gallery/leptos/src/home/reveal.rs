//! Sharpens and rises a block into place the first time it scrolls into
//! view, as `app/_home/reveal.tsx` does (`reveal` in `style/main.css`). One
//! observer watches every block of the page: it writes `data-inview` on the
//! element itself, which Leptos never writes again.

use js_sys::Array;
use leptos::html::Div;
use leptos::prelude::*;
use ndekoui_leptos::cn;
use wasm_bindgen::JsCast;
use wasm_bindgen::closure::Closure;
use web_sys::{Element, IntersectionObserver, IntersectionObserverEntry, IntersectionObserverInit};

/// The block counts as entered once it is a little inside the screen, not
/// at its very edge.
const ENTER_MARGIN: &str = "0px 0px -12% 0px";

type EntriesCallback = Closure<dyn FnMut(Array, IntersectionObserver)>;

/// The page's observer, which stops watching when it is dropped.
struct RevealObserver {
    observer: IntersectionObserver,
    _on_entries: EntriesCallback,
}

impl RevealObserver {
    fn new() -> Option<Self> {
        let on_entries = EntriesCallback::new(show_entered);
        let callback = on_entries.as_ref().unchecked_ref();
        let options = IntersectionObserverInit::new();
        options.set_root_margin(ENTER_MARGIN);
        let observer = IntersectionObserver::new_with_options(callback, &options).ok()?;
        Some(Self {
            observer,
            _on_entries: on_entries,
        })
    }
}

impl Drop for RevealObserver {
    fn drop(&mut self) {
        self.observer.disconnect();
    }
}

fn show_entered(entries: Array, observer: IntersectionObserver) {
    for entry in entries.iter() {
        let entry: IntersectionObserverEntry = entry.unchecked_into();
        if !entry.is_intersecting() {
            continue;
        }
        let block = entry.target();
        show(&block);
        observer.unobserve(&block);
    }
}

fn show(block: &Element) {
    let _ = block.set_attribute("data-inview", "true");
}

#[derive(Clone, Copy)]
struct RevealWatch(StoredValue<Option<RevealObserver>, LocalStorage>);

/// Gives the page's blocks the observer they share.
pub fn provide_reveal_watch() {
    let observer = RevealObserver::new();
    provide_context(RevealWatch(StoredValue::new_local(observer)));
}

fn watch_block(watch: RevealWatch, block: &Element) {
    watch.0.with_value(|observer| {
        let Some(observer) = observer else {
            // Nothing would ever mark the block as entered, so it shows.
            show(block);
            return;
        };
        observer.observer.observe(block);
    });
}

fn reveal_class_of(is_large: bool) -> &'static str {
    if is_large {
        return "reveal-plain";
    }
    "reveal"
}

#[component]
pub fn Reveal(
    /// Milliseconds after the block enters the screen, for a short stagger
    /// between neighbours.
    #[prop(optional)]
    delay: usize,
    /// Large blocks skip the blur and only fade and rise.
    #[prop(optional)]
    is_large: bool,
    #[prop(optional)] class: &'static str,
    children: Children,
) -> impl IntoView {
    let block = NodeRef::<Div>::new();
    let watch = expect_context::<RevealWatch>();
    Effect::new(move |_| {
        let Some(element) = block.get() else {
            return;
        };
        watch_block(watch, &element);
    });
    let delay_style = format!("--reveal-delay:{delay}ms");
    let classes = cn(&[reveal_class_of(is_large), class]);
    view! {
        <div node_ref=block data-inview="false" style=delay_style class=classes>
            {children()}
        </div>
    }
}
