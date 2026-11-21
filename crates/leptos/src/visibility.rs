//! Whether the page shows, as `document.visibilityState` reads it, so the
//! parts that play on their own can hold while nobody sees them.

use std::cell::OnceCell;

use leptos::prelude::*;
use leptos::wasm_bindgen::JsCast;
use leptos::wasm_bindgen::closure::Closure;
use web_sys::Document;

thread_local! {
    /// Whether the page shows, as the page last told it, once a component
    /// has mounted. One listener follows it for the whole page.
    static PAGE_VISIBILITY: OnceCell<ArcRwSignal<bool>> = const { OnceCell::new() };
}

/// `useDocumentVisible`: whether the page shows. It is `true` while the
/// page is first drawn, as on the server, then follows the page as its tab
/// hides and shows again.
pub fn use_document_visible() -> Signal<bool> {
    let known = known_visibility();
    let (is_visible, set_is_visible) = signal(known);
    // Effects run after mount, and never on the server.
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

/// Whether the page shows, when a component has already read it; `true`
/// before.
fn known_visibility() -> bool {
    PAGE_VISIBILITY.with(|cell| {
        let visibility = cell.get();
        visibility.is_none_or(|visibility| visibility.get_untracked())
    })
}

/// Whether the page shows, read and followed from the first call on.
fn page_visibility() -> ArcRwSignal<bool> {
    PAGE_VISIBILITY.with(|cell| {
        let visibility = cell.get_or_init(follow_visibility);
        visibility.clone()
    })
}

/// Reads whether the page shows, then follows it for as long as the page
/// lives.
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

/// `visibilityState === 'visible'`: a page that is not hidden.
fn is_shown(page: &Document) -> bool {
    let is_hidden = page.hidden();
    !is_hidden
}
