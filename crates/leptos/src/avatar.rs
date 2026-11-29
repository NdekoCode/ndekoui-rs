//! The headless avatar: Base UI's `Avatar`, for Leptos. A root, the image
//! it draws once the picture has loaded, and the fallback it shows until
//! then.
//!
//! ```ignore
//! use ndekoui_leptos::avatar::{AvatarFallback, AvatarImage, AvatarRoot};
//!
//! view! {
//!     <AvatarRoot>
//!         <AvatarImage src="/lena.jpg" attr:alt="Lena Fischer" />
//!         <AvatarFallback delay=600>"LF"</AvatarFallback>
//!     </AvatarRoot>
//! }
//! ```

use std::time::Duration;

use js_sys::Function;
use leptos::context::Provider;
use leptos::prelude::*;
use leptos::wasm_bindgen::JsCast;
use leptos::wasm_bindgen::closure::Closure;
use ndekoui_core::avatar::{
    finished_status_of, is_fallback_shown, loading_status_of, starts_past_delay,
};
use web_sys::{Event, HtmlImageElement};

use crate::motion::use_transition_status;

pub use ndekoui_core::avatar::ImageLoadingStatus;

/// The name of the event an image fires once it has loaded.
const LOAD: &str = "load";

/// What the parts of one avatar share: the status of its image.
#[derive(Clone, Copy)]
struct AvatarContext {
    status: RwSignal<ImageLoadingStatus>,
}

/// What the browser needs to load a picture, as Base UI hands it to
/// `new Image()`.
#[derive(Clone, Default, PartialEq)]
struct ImageSource {
    src: Option<String>,
    src_set: Option<String>,
    sizes: Option<String>,
    cross_origin: Option<String>,
    referrer_policy: Option<String>,
}

/// A picture the browser loads off the page, with the handler of its end.
struct PendingImage {
    image: HtmlImageElement,
    _on_end: Closure<dyn FnMut(Event)>,
}

impl PendingImage {
    /// Stops listening: the end of this load no longer counts.
    fn forget(self) {
        self.image.set_onload(None);
        self.image.set_onerror(None);
    }
}

/// Base UI's `Avatar.Root`: a `<span>` that holds the image and the
/// fallback. Other attributes reach it through `attr:`.
#[component]
pub fn AvatarRoot(
    /// The classes of the element.
    #[prop(into, optional)]
    class: MaybeProp<String>,
    /// The image and the fallback.
    #[prop(optional)]
    children: Option<Children>,
) -> impl IntoView {
    let status = RwSignal::new(ImageLoadingStatus::Idle);
    let context = AvatarContext { status };
    view! {
        <span class=move || class.get()>
            <Provider value=context>{children.map(|children| children())}</Provider>
        </span>
    }
}

/// Base UI's `Avatar.Image`: an `<img>` drawn once its picture has loaded,
/// which enters with `data-starting-style` and leaves with
/// `data-ending-style`. The picture loads off the page first, with the
/// same source, so the image never shows half drawn. Other attributes, such
/// as `alt`, reach the `<img>` through `attr:`.
#[component]
pub fn AvatarImage(
    /// The address of the picture.
    #[prop(into, optional)]
    src: MaybeProp<String>,
    /// The picture at several widths or densities, as `srcset` lists them.
    #[prop(into, optional)]
    src_set: MaybeProp<String>,
    /// The width the picture takes for each viewport, as `sizes` gives it.
    #[prop(into, optional)]
    sizes: MaybeProp<String>,
    /// The CORS mode of the picture's request, as `crossorigin` gives it.
    #[prop(into, optional)]
    cross_origin: MaybeProp<String>,
    /// What the picture's request tells of the page, as `referrerpolicy`
    /// gives it.
    #[prop(into, optional)]
    referrer_policy: MaybeProp<String>,
    /// Runs with each new status of the loading, from `Loading` on.
    #[prop(into, optional)]
    on_loading_status_change: Option<Callback<ImageLoadingStatus>>,
    /// The classes of the element.
    #[prop(into, optional)]
    class: MaybeProp<String>,
) -> impl IntoView {
    let root = expect_context::<AvatarContext>();
    let status = RwSignal::new(ImageLoadingStatus::Idle);
    let pending = StoredValue::new_local(None);
    let source = Memo::new(move |_| ImageSource {
        src: src.get(),
        src_set: src_set.get(),
        sizes: sizes.get(),
        cross_origin: cross_origin.get(),
        referrer_policy: referrer_policy.get(),
    });

    // Effects run after mount, and never on the server.
    Effect::new(move |_| {
        let current = source.get();
        forget_pending(pending);
        let started = start_loading(&current, status);
        let _ = pending.try_set_value(started);
    });
    Effect::new(move |_| {
        let current = status.get();
        report(current, root, on_loading_status_change);
    });
    on_cleanup(move || {
        forget_pending(pending);
        let _ = root.status.try_set(ImageLoadingStatus::Idle);
    });

    let is_loaded = Signal::derive(move || {
        let current = status.get();
        current.is_loaded()
    });
    let transition = use_transition_status(is_loaded);

    view! {
        <Show when=move || transition.is_mounted()>
            <img
                node_ref=transition.node()
                class=move || class.get()
                data-starting-style=move || transition.starting_style()
                data-ending-style=move || transition.ending_style()
                crossorigin=move || cross_origin.get()
                referrerpolicy=move || referrer_policy.get()
                sizes=move || sizes.get()
                srcset=move || src_set.get()
                src=move || src.get()
            />
        </Show>
    }
}

/// Base UI's `Avatar.Fallback`: a `<span>` shown while the image has not
/// loaded, once its delay has passed. Other attributes reach it through
/// `attr:`.
#[component]
pub fn AvatarFallback(
    /// How long the fallback waits before it shows, in milliseconds, so a
    /// picture that loads quickly never flashes it.
    #[prop(into, optional)]
    delay: Signal<u32>,
    /// The classes of the element.
    #[prop(into, optional)]
    class: MaybeProp<String>,
    /// What stands in for the picture, such as initials or an icon.
    #[prop(optional)]
    children: Option<ChildrenFn>,
) -> impl IntoView {
    let root = expect_context::<AvatarContext>();
    let first_delay = delay.get_untracked();
    let starts_past = starts_past_delay(first_delay);
    let has_delay_passed = RwSignal::new(starts_past);
    let timer = StoredValue::new(None);

    // Effects run after mount, and never on the server.
    Effect::new(move |_| {
        let current = delay.get();
        clear_timer(timer);
        let started = wait_out(current, has_delay_passed);
        let _ = timer.try_set_value(started);
    });
    on_cleanup(move || clear_timer(timer));

    let is_shown = move || {
        let status = root.status.get();
        let current = delay.get();
        let has_passed = has_delay_passed.get();
        is_fallback_shown(status, current, has_passed)
    };

    view! {
        <Show when=is_shown>
            <span class=move || class.get()>
                {
                    let content = children.clone();
                    content.map(|children| children())
                }
            </span>
        </Show>
    }
}

/// Starts loading the picture off the page, as Base UI does with
/// `new Image()`, and moves `status` with it: an error at once without a
/// source, loaded at once for a picture the browser already has, loading
/// otherwise until the browser has finished.
fn start_loading(
    source: &ImageSource,
    status: RwSignal<ImageLoadingStatus>,
) -> Option<PendingImage> {
    let src = source.src.as_deref();
    let src_set = source.src_set.as_deref();
    let first = loading_status_of(src, src_set);
    status.set(first);
    let is_loading = first == ImageLoadingStatus::Loading;
    if !is_loading {
        return None;
    }
    let Ok(image) = HtmlImageElement::new() else {
        status.set(ImageLoadingStatus::Error);
        return None;
    };
    let on_end = Closure::<dyn FnMut(Event)>::new(move |event: Event| {
        let name = event.type_();
        let next = status_after(&name);
        let _ = status.try_set(next);
    });
    let handler: &Function = on_end.as_ref().unchecked_ref();
    image.set_onload(Some(handler));
    image.set_onerror(Some(handler));
    point_at(&image, source);
    let is_complete = image.complete();
    if is_complete {
        let width = image.natural_width();
        let finished = finished_status_of(width);
        status.set(finished);
    }
    let pending = PendingImage {
        image,
        _on_end: on_end,
    };
    Some(pending)
}

/// Hands the source to the image, in Base UI's order: `src` comes last, as
/// the browser starts fetching as soon as it has it.
fn point_at(image: &HtmlImageElement, source: &ImageSource) {
    if let Some(policy) = given(&source.referrer_policy) {
        image.set_referrer_policy(policy);
    }
    let cross_origin = source.cross_origin.as_deref();
    image.set_cross_origin(cross_origin);
    if let Some(sizes) = given(&source.sizes) {
        image.set_sizes(sizes);
    }
    if let Some(src_set) = given(&source.src_set) {
        image.set_srcset(src_set);
    }
    if let Some(src) = given(&source.src) {
        image.set_src(src);
    }
}

/// A value that is set and not empty, as JavaScript's `if (value)` reads it.
fn given(value: &Option<String>) -> Option<&str> {
    let text = value.as_deref()?;
    let is_empty = text.is_empty();
    if is_empty {
        return None;
    }
    Some(text)
}

/// The status of a picture whose load fired `name`.
fn status_after(name: &str) -> ImageLoadingStatus {
    let has_loaded = name == LOAD;
    if has_loaded {
        return ImageLoadingStatus::Loaded;
    }
    ImageLoadingStatus::Error
}

fn forget_pending(pending: StoredValue<Option<PendingImage>, LocalStorage>) {
    let taken = pending.try_update_value(Option::take);
    let Some(Some(image)) = taken else {
        return;
    };
    image.forget();
}

/// Tells the root and the caller of a new status, from `Loading` on, as
/// Base UI's image reports it.
fn report(
    status: ImageLoadingStatus,
    root: AvatarContext,
    on_change: Option<Callback<ImageLoadingStatus>>,
) {
    let is_reported = status.is_reported();
    if !is_reported {
        return;
    }
    if let Some(callback) = on_change {
        callback.run(status);
    }
    root.status.set(status);
}

/// Waits out a delay, then marks it passed. No delay passes at once, and
/// stays passed even if a delay comes later, as with Base UI.
fn wait_out(delay: u32, has_delay_passed: RwSignal<bool>) -> Option<TimeoutHandle> {
    let has_delay = delay > 0;
    if !has_delay {
        has_delay_passed.set(true);
        return None;
    }
    let milliseconds = u64::from(delay);
    let duration = Duration::from_millis(milliseconds);
    let started = set_timeout_with_handle(
        move || {
            let _ = has_delay_passed.try_set(true);
        },
        duration,
    );
    started.ok()
}

fn clear_timer(timer: StoredValue<Option<TimeoutHandle>>) {
    let taken = timer.try_update_value(Option::take);
    let Some(Some(handle)) = taken else {
        return;
    };
    handle.clear();
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::owner_probe::{OwnerProbe, start_owner};

    /// The loading status of the avatar `probe` sees.
    fn status_seen(probe: OwnerProbe) -> Option<RwSignal<ImageLoadingStatus>> {
        let seen = probe.read::<AvatarContext>();
        seen.map(|avatar| avatar.status)
    }

    #[test]
    fn sibling_roots_keep_their_own_context() {
        let _owner = start_owner();
        let first = OwnerProbe::new();
        let second = OwnerProbe::new();
        let after = OwnerProbe::new();
        let _view = view! {

                <AvatarRoot>{first.keep()}</AvatarRoot>
                <AvatarRoot>{second.keep()}</AvatarRoot>
                {after.keep()}

        };
        let first_seen = status_seen(first);
        let second_seen = status_seen(second);
        assert!(first_seen.is_some());
        assert!(second_seen.is_some());
        assert_ne!(first_seen, second_seen);
        assert_eq!(status_seen(after), None);
    }
}
