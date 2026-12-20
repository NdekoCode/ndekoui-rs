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

const LOAD: &str = "load";

#[derive(Clone, Copy)]
struct AvatarContext {
    status: RwSignal<ImageLoadingStatus>,
}

#[derive(Clone, Default, PartialEq)]
struct ImageSource {
    src: Option<String>,
    src_set: Option<String>,
    sizes: Option<String>,
    cross_origin: Option<String>,
    referrer_policy: Option<String>,
}

struct PendingImage {
    image: HtmlImageElement,
    _on_end: Closure<dyn FnMut(Event)>,
}

impl PendingImage {
    fn forget(self) {
        self.image.set_onload(None);
        self.image.set_onerror(None);
    }
}

#[component]
pub fn AvatarRoot(
    #[prop(into, optional)] class: MaybeProp<String>,
    #[prop(optional)] children: Option<Children>,
) -> impl IntoView {
    let status = RwSignal::new(ImageLoadingStatus::Idle);
    let context = AvatarContext { status };
    view! {
        <span class=move || class.get()>
            <Provider value=context>{children.map(|children| children())}</Provider>
        </span>
    }
}

#[component]
pub fn AvatarImage(
    #[prop(into, optional)] src: MaybeProp<String>,
    #[prop(into, optional)] src_set: MaybeProp<String>,
    #[prop(into, optional)] sizes: MaybeProp<String>,
    #[prop(into, optional)] cross_origin: MaybeProp<String>,
    #[prop(into, optional)] referrer_policy: MaybeProp<String>,
    #[prop(into, optional)] on_loading_status_change: Option<Callback<ImageLoadingStatus>>,
    #[prop(into, optional)] class: MaybeProp<String>,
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

#[component]
pub fn AvatarFallback(
    #[prop(into, optional)] delay: Signal<u32>,
    #[prop(into, optional)] class: MaybeProp<String>,
    #[prop(optional)] children: Option<ChildrenFn>,
) -> impl IntoView {
    let root = expect_context::<AvatarContext>();
    let first_delay = delay.get_untracked();
    let starts_past = starts_past_delay(first_delay);
    let has_delay_passed = RwSignal::new(starts_past);
    let timer = StoredValue::new(None);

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

fn given(value: &Option<String>) -> Option<&str> {
    let text = value.as_deref()?;
    let is_empty = text.is_empty();
    if is_empty {
        return None;
    }
    Some(text)
}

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
