use js_sys::Array;
use leptos::html::Div;
use leptos::prelude::*;
use ndekoui_leptos::cn;
use wasm_bindgen::JsCast;
use wasm_bindgen::closure::Closure;
use web_sys::{Element, IntersectionObserver, IntersectionObserverEntry, IntersectionObserverInit};

const ENTER_MARGIN: &str = "0px 0px -12% 0px";

type EntriesCallback = Closure<dyn FnMut(Array, IntersectionObserver)>;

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

pub fn provide_reveal_watch() {
    let observer = RevealObserver::new();
    provide_context(RevealWatch(StoredValue::new_local(observer)));
}

fn watch_block(watch: RevealWatch, block: &Element) {
    watch.0.with_value(|observer| {
        let Some(observer) = observer else {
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
    #[prop(optional)] delay: usize,
    #[prop(optional)] is_large: bool,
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
